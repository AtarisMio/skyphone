// Synthetic NV12 input for native_encoder.sh. No capture device or permissions.
#import "encoder.h"
#include <err.h>

int main(void) {
    @autoreleasepool {
        SPEncoder *encoder = [[SPEncoder alloc] initWithMaxEdge:1056 fps:15 bitrate:2000000];
        for (int i = 0; i < 40; ++i) {
            // Scale a portrait iPhone, rotate, then pass through an aligned frame.
            size_t width = i < 36 ? 1206 : (i < 38 ? 2622 : 1056);
            size_t height = i < 36 ? 2622 : (i < 38 ? 1206 : 480);
            NSDictionary *attrs = @{(__bridge NSString *)kCVPixelBufferIOSurfacePropertiesKey: @{}};
            CVPixelBufferRef frame = NULL;
            CVReturn rc = CVPixelBufferCreate(NULL, width, height, kCVPixelFormatType_420YpCbCr8BiPlanarVideoRange,
                                             (__bridge CFDictionaryRef)attrs, &frame);
            if (rc != kCVReturnSuccess) {
                errx(EXIT_FAILURE, "CVPixelBufferCreate: %d", rc);
            }
            CVPixelBufferLockBaseAddress(frame, 0);
            memset(CVPixelBufferGetBaseAddressOfPlane(frame, 0), 64 + i,
                   CVPixelBufferGetBytesPerRowOfPlane(frame, 0) * height);
            memset(CVPixelBufferGetBaseAddressOfPlane(frame, 1), 128,
                   CVPixelBufferGetBytesPerRowOfPlane(frame, 1) * height / 2);
            CVPixelBufferUnlockBaseAddress(frame, 0);
            [encoder encodePixelBuffer:frame timestamp:CMTimeMake(i, 15) forceKeyframe:i == 3];
            CVPixelBufferRelease(frame);
        }
    } // Releasing the encoder drains all pending frames.
    return 0;
}
