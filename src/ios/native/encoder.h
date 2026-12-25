#import <CoreMedia/CoreMedia.h>
#import <Foundation/Foundation.h>

@interface SPEncoder : NSObject

- (instancetype)initWithMaxEdge:(uint32_t)maxEdge fps:(uint32_t)fps bitrate:(uint32_t)bitrate;

// Submit frames on a single serial queue, in presentation order.
- (void)encodePixelBuffer:(CVPixelBufferRef)pixelBuffer
                timestamp:(CMTime)timestamp
            forceKeyframe:(BOOL)forceKeyframe;

@end
