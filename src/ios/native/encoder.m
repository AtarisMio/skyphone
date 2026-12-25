#import "encoder.h"

#import <VideoToolbox/VideoToolbox.h>
#include <arpa/inet.h>
#include <err.h>
#include <errno.h>
#include <unistd.h>

static void check(OSStatus status, const char *operation) {
    if (status != noErr) {
        errx(EXIT_FAILURE, "%s failed (OSStatus %d)", operation, (int)status);
    }
}

// Match geometry::compute_stream_size, including its asymmetric 16-pixel alignment.
static CMVideoDimensions streamSize(size_t width, size_t height, uint32_t maxEdge) {
    double scale = MIN(1.0, (double)MAX(16u, maxEdge) / MAX(width, height));
    int32_t w = (int32_t)round(width * scale);
    int32_t h = (int32_t)round(height * scale);
    if (w >= h) {
        w += 8;
    } else {
        h += 8;
    }
    return (CMVideoDimensions){MAX(16, w & ~15), MAX(16, h & ~15)};
}

static void writeAll(const void *data, size_t length) {
    const uint8_t *ptr = data;
    while (length) {
        ssize_t n = write(STDOUT_FILENO, ptr, length);
        if (n < 0 && errno == EINTR) {
            continue;
        }
        if (n <= 0) {
            err(EXIT_FAILURE, "writing H.264 frame to stdout");
        }
        ptr += n;
        length -= n;
    }
}

// VT returns length-prefixed NAL units. Include parameter sets with every IDR
// so both the preview decoder and remote peer can start at any keyframe.
static void emitFrame(CMSampleBufferRef sample) {
    static const uint8_t startCode[] = {0, 0, 0, 1};
    CMFormatDescriptionRef format = CMSampleBufferGetFormatDescription(sample);
    CMVideoDimensions size = CMVideoFormatDescriptionGetDimensions(format);
    int prefix;
    size_t count;
    check(CMVideoFormatDescriptionGetH264ParameterSetAtIndex(format, 0, NULL, NULL, &count, &prefix),
          "reading H.264 format");
    if (prefix < 1 || prefix > 4) {
        errx(EXIT_FAILURE, "invalid H.264 NAL length prefix size %d", prefix);
    }

    CMBlockBufferRef block = CMSampleBufferGetDataBuffer(sample);
    size_t total = CMBlockBufferGetDataLength(block);
    NSMutableData *frame = [NSMutableData dataWithCapacity:total];
    BOOL idr = NO;
    for (size_t pos = 0; pos < total;) {
        uint32_t length = 0;
        check(CMBlockBufferCopyDataBytes(block, pos, prefix, &length), "reading H.264 NAL length");
        length = ntohl(length) >> (8 * (4 - prefix));
        pos += prefix;
        if (!length || length > total - pos) {
            errx(EXIT_FAILURE, "invalid H.264 NAL length %u", length);
        }
        [frame appendBytes:startCode length:sizeof(startCode)];
        size_t offset = frame.length;
        [frame increaseLengthBy:length];
        uint8_t *nal = (uint8_t *)frame.mutableBytes + offset;
        check(CMBlockBufferCopyDataBytes(block, pos, length, nal), "reading H.264 NAL data");
        idr |= (nal[0] & 0x1f) == 5;
        pos += length;
    }

    NSMutableData *config = nil;
    if (idr) {
        config = [NSMutableData data];
        for (size_t i = 0; i < count; ++i) {
            const uint8_t *bytes;
            size_t length;
            check(CMVideoFormatDescriptionGetH264ParameterSetAtIndex(format, i, &bytes, &length, NULL, NULL),
                  "reading H.264 parameter set");
            [config appendBytes:startCode length:sizeof(startCode)];
            [config appendBytes:bytes length:length];
        }
    }
    const uint32_t header[] = {htonl(size.width), htonl(size.height), htonl(idr),
                               htonl((uint32_t)(config.length + frame.length))};
    writeAll(header, sizeof(header));
    writeAll(config.bytes, config.length);
    writeAll(frame.bytes, frame.length);
}

static void encoded(__unused void *context, __unused void *source, OSStatus status, VTEncodeInfoFlags flags,
                    CMSampleBufferRef sample) {
    check(status, "VideoToolbox encoding");
    if (flags & kVTEncodeInfo_FrameDropped) {
        return;
    }
    @autoreleasepool {
        emitFrame(sample);
    }
}

@implementation SPEncoder {
    uint32_t _maxEdge, _fps, _bitrate;
    CMVideoDimensions _size;
    VTCompressionSessionRef _session;
    VTPixelTransferSessionRef _transfer;
}

- (instancetype)initWithMaxEdge:(uint32_t)maxEdge fps:(uint32_t)fps bitrate:(uint32_t)bitrate {
    if ((self = [super init])) {
        _maxEdge = maxEdge;
        _fps = fps;
        _bitrate = bitrate;
        check(VTPixelTransferSessionCreate(NULL, &_transfer), "creating pixel transfer session");
    }
    return self;
}

- (void)closeSession {
    if (_session) {
        check(VTCompressionSessionCompleteFrames(_session, kCMTimeInvalid), "draining H.264 encoder");
        VTCompressionSessionInvalidate(_session);
        CFRelease(_session);
        _session = NULL;
    }
}

- (void)dealloc {
    [self closeSession];
    VTPixelTransferSessionInvalidate(_transfer);
    CFRelease(_transfer);
}

- (void)startSession:(CMVideoDimensions)size {
    [self closeSession];
    _size = size;
    NSMutableDictionary *spec = [NSMutableDictionary dictionary];
    spec[(__bridge NSString *)kVTVideoEncoderSpecification_RequireHardwareAcceleratedVideoEncoder] = @YES;
    CFStringRef profile = kVTProfileLevel_H264_Baseline_AutoLevel;
    if (@available(macOS 12.0, *)) {
        profile = kVTProfileLevel_H264_ConstrainedBaseline_AutoLevel;
        spec[(__bridge NSString *)kVTVideoEncoderSpecification_EnableLowLatencyRateControl] = @YES;
    }
    NSDictionary *attributes = @{
        (__bridge NSString *)kCVPixelBufferPixelFormatTypeKey: @(kCVPixelFormatType_420YpCbCr8BiPlanarVideoRange),
        (__bridge NSString *)kCVPixelBufferIOSurfacePropertiesKey: @{},
    };
    check(VTCompressionSessionCreate(NULL, size.width, size.height, kCMVideoCodecType_H264,
                                     (__bridge CFDictionaryRef)spec, (__bridge CFDictionaryRef)attributes,
                                     NULL, encoded, NULL, &_session),
          "creating hardware H.264 encoder");
    NSDictionary *settings = @{
        (__bridge NSString *)kVTCompressionPropertyKey_RealTime: @YES,
        (__bridge NSString *)kVTCompressionPropertyKey_AllowFrameReordering: @NO,
        (__bridge NSString *)kVTCompressionPropertyKey_ProfileLevel: (__bridge NSString *)profile,
        (__bridge NSString *)kVTCompressionPropertyKey_ExpectedFrameRate: @(_fps),
        (__bridge NSString *)kVTCompressionPropertyKey_AverageBitRate: @(_bitrate),
        (__bridge NSString *)kVTCompressionPropertyKey_MaxKeyFrameInterval: @(2 * _fps),
        (__bridge NSString *)kVTCompressionPropertyKey_MaxKeyFrameIntervalDuration: @2,
    };
    check(VTSessionSetProperties(_session, (__bridge CFDictionaryRef)settings), "configuring H.264 encoder");
    check(VTCompressionSessionPrepareToEncodeFrames(_session), "preparing H.264 encoder");
}

- (void)encodePixelBuffer:(CVPixelBufferRef)pixelBuffer
                timestamp:(CMTime)timestamp
            forceKeyframe:(BOOL)forceKeyframe {
    size_t width = CVPixelBufferGetWidth(pixelBuffer);
    size_t height = CVPixelBufferGetHeight(pixelBuffer);
    CMVideoDimensions size = streamSize(width, height, _maxEdge);
    if (size.width != _size.width || size.height != _size.height) {
        [self startSession:size];
        forceKeyframe = YES;
    }
    CVPixelBufferRef scaled = NULL;
    if (width != (size_t)size.width || height != (size_t)size.height) {
        CVPixelBufferPoolRef pool = VTCompressionSessionGetPixelBufferPool(_session);
        check(CVPixelBufferPoolCreatePixelBuffer(NULL, pool, &scaled), "allocating scaled frame");
        check(VTPixelTransferSessionTransferImage(_transfer, pixelBuffer, scaled), "scaling input frame");
    }
    NSDictionary *options = forceKeyframe ? @{(__bridge NSString *)kVTEncodeFrameOptionKey_ForceKeyFrame: @YES} : nil;
    OSStatus status = VTCompressionSessionEncodeFrame(_session, scaled ?: pixelBuffer, timestamp,
                                                     kCMTimeInvalid, (__bridge CFDictionaryRef)options,
                                                     NULL, NULL);
    CVPixelBufferRelease(scaled);
    check(status, "submitting H.264 frame");
}

@end
