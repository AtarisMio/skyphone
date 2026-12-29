// Used on one recording thread. The webview, microphone and screen capture
// services are never involved in this encoder.
#import <AVFoundation/AVFoundation.h>
#import <CoreGraphics/CoreGraphics.h>
#include <sys/stat.h>

@interface SPMovieWriter : NSObject {
    AVAssetWriter *_writer;
    AVAssetWriterInput *_input;
    CVPixelBufferPoolRef _pool;
    CVPixelBufferRef _pending;
    int64_t _timestamp;
}
@end

@implementation SPMovieWriter

- (instancetype)initWithURL:(NSURL *)url {
    if ((self = [super init])) {
        _writer = [[AVAssetWriter alloc] initWithURL:url fileType:AVFileTypeMPEG4 error:nil];
        if (!_writer) return nil;
        _writer.movieTimeScale = 1000;
    }
    return self;
}

- (void)dealloc {
    CVPixelBufferRelease(_pending);
    CVPixelBufferPoolRelease(_pool);
    if (_writer.status == AVAssetWriterStatusWriting) {
        // cancelWriting can block waiting for a failed encoder or disk.
        AVAssetWriter *unfinished = _writer;
        dispatch_async(dispatch_get_global_queue(QOS_CLASS_UTILITY, 0), ^{
            [unfinished cancelWriting];
        });
    }
}

// H.264 needs even dimensions. Keep the first frame's canvas for the entire
// movie, including any subsequent portrait/landscape transitions.
- (BOOL)start:(CGImageRef)first {
    size_t w = (CGImageGetWidth(first) + 1) & ~(size_t)1;
    size_t h = (CGImageGetHeight(first) + 1) & ~(size_t)1;
    NSDictionary *settings = @{
        AVVideoCodecKey: AVVideoCodecTypeH264,
        AVVideoWidthKey: @(w),
        AVVideoHeightKey: @(h),
        AVVideoCompressionPropertiesKey: @{
            AVVideoAllowFrameReorderingKey: @NO,
            AVVideoAverageBitRateKey: @(MAX(1000000, w * h * 6)),
        },
    };
    if (![_writer canApplyOutputSettings:settings forMediaType:AVMediaTypeVideo]) return NO;
    _input = [AVAssetWriterInput assetWriterInputWithMediaType:AVMediaTypeVideo outputSettings:settings];
    _input.mediaTimeScale = 1000;
    _input.expectsMediaDataInRealTime = YES;
    if (![_writer canAddInput:_input]) return NO;
    [_writer addInput:_input];

    NSDictionary *attrs = @{
        (__bridge NSString *)kCVPixelBufferPixelFormatTypeKey: @(kCVPixelFormatType_32BGRA),
        (__bridge NSString *)kCVPixelBufferWidthKey: @(w),
        (__bridge NSString *)kCVPixelBufferHeightKey: @(h),
        (__bridge NSString *)kCVPixelBufferIOSurfacePropertiesKey: @{},
    };
    if (CVPixelBufferPoolCreate(NULL, NULL, (__bridge CFDictionaryRef)attrs, &_pool)
        != kCVReturnSuccess || ![_writer startWriting]) return NO;
    [_writer startSessionAtSourceTime:kCMTimeZero];
    return YES;
}

- (BOOL)draw:(CGImageRef)image {
    if (CVPixelBufferPoolCreatePixelBuffer(NULL, _pool, &_pending) != kCVReturnSuccess
        || CVPixelBufferLockBaseAddress(_pending, 0) != kCVReturnSuccess) return NO;
    size_t w = CVPixelBufferGetWidth(_pending), h = CVPixelBufferGetHeight(_pending);
    CGColorSpaceRef rgb = CGColorSpaceCreateDeviceRGB();
    CGContextRef ctx = CGBitmapContextCreate(CVPixelBufferGetBaseAddress(_pending), w, h, 8,
        CVPixelBufferGetBytesPerRow(_pending), rgb, kCGBitmapByteOrder32Little | kCGImageAlphaPremultipliedFirst);
    CGColorSpaceRelease(rgb);
    if (ctx) {
        CGFloat iw = CGImageGetWidth(image), ih = CGImageGetHeight(image);
        CGFloat scale = MIN(w / iw, h / ih);
        CGRect dest = CGRectMake((w - iw * scale) / 2, (h - ih * scale) / 2, iw * scale, ih * scale);
        CGContextSetRGBFillColor(ctx, 0, 0, 0, 1);
        CGContextFillRect(ctx, CGRectMake(0, 0, w, h));
        CGContextDrawImage(ctx, dest, image);
        CGContextRelease(ctx);
    }
    return CVPixelBufferUnlockBaseAddress(_pending, 0) == kCVReturnSuccess && ctx != NULL;
}

// Keep one pending image until its duration is known. This gives the final
// sample a real duration even if the entire recording has just one frame.
- (BOOL)flushThrough:(int64_t)end {
    NSTimeInterval deadline = NSProcessInfo.processInfo.systemUptime + 1;
    while (!_input.readyForMoreMediaData) {
        if (_writer.status != AVAssetWriterStatusWriting
            || NSProcessInfo.processInfo.systemUptime >= deadline) return NO;
        [NSThread sleepForTimeInterval:0.002];
    }
    CMVideoFormatDescriptionRef format = NULL;
    if (CMVideoFormatDescriptionCreateForImageBuffer(NULL, _pending, &format) != noErr) return NO;
    CMSampleTimingInfo timing = {
        .duration = CMTimeMake(end - _timestamp, 1000),
        .presentationTimeStamp = CMTimeMake(_timestamp, 1000),
        .decodeTimeStamp = kCMTimeInvalid,
    };
    CMSampleBufferRef sample = NULL;
    OSStatus status = CMSampleBufferCreateReadyWithImageBuffer(NULL, _pending, format, &timing, &sample);
    CFRelease(format);
    if (status != noErr) return NO;
    BOOL ok = [_input appendSampleBuffer:sample];
    CFRelease(sample);
    CVPixelBufferRelease(_pending);
    _pending = NULL;
    _timestamp = end;
    return ok;
}

- (BOOL)append:(CGImageRef)image at:(int64_t)ms {
    if (!_input) {
        if (![self start:image]) return NO;
    } else if (!_pending || ![self flushThrough:MAX(ms, _timestamp + 1)]) {
        return NO;
    }
    return [self draw:image];
}

- (BOOL)finish:(int64_t)ms {
    if (!_pending || ![self flushThrough:MAX(ms, _timestamp + 1)]) return NO;
    [_input markAsFinished];
    dispatch_semaphore_t done = dispatch_semaphore_create(0);
    [_writer finishWritingWithCompletionHandler:^{ dispatch_semaphore_signal(done); }];
    if (dispatch_semaphore_wait(done, dispatch_time(DISPATCH_TIME_NOW, 5 * NSEC_PER_SEC))) return NO;
    // AVAssetWriter uses the system umask. Keep exports owner-only even
    // if a recording is later moved out of its private directory.
    return _writer.status == AVAssetWriterStatusCompleted &&
        lchmod(_writer.outputURL.fileSystemRepresentation, S_IRUSR | S_IWUSR) == 0;
}

@end

void *skyphone_movie_new(const char *path) {
    @autoreleasepool {
        NSURL *url = [NSURL fileURLWithFileSystemRepresentation:path isDirectory:NO relativeToURL:nil];
        return (__bridge_retained void *)[[SPMovieWriter alloc] initWithURL:url];
    }
}

bool skyphone_movie_append(void *handle, const uint8_t *jpeg, size_t length, int64_t ms) {
    @autoreleasepool {
        CGDataProviderRef provider = CGDataProviderCreateWithData(NULL, jpeg, length, NULL);
        if (!provider) return false;
        CGImageRef image = CGImageCreateWithJPEGDataProvider(provider, NULL, true, kCGRenderingIntentDefault);
        CGDataProviderRelease(provider);
        if (!image) return false;
        BOOL ok = [(__bridge SPMovieWriter *)handle append:image at:ms];
        CGImageRelease(image);
        return ok;
    }
}

bool skyphone_movie_finish(void *handle, int64_t ms) {
    @autoreleasepool {
        return [(__bridge SPMovieWriter *)handle finish:ms];
    }
}

void skyphone_movie_release(void *handle) {
    @autoreleasepool {
        CFBridgingRelease(handle);
    }
}
