#import <AppKit/AppKit.h>
#import <Vision/Vision.h>

typedef void (*SPTarget)(void *, uint16_t, uint16_t, const char *);

// Vision starts at the bottom left. The preview and Qwen start at the top left.
static void emitTarget(SPTarget emit, void *context, CGRect box, NSString *label) {
    if (!label.length || label.length > 48) return;
    box = CGRectIntersection(box, CGRectMake(0, 0, 1, 1));
    const char *utf8 = label.UTF8String;
    if (CGRectIsEmpty(box) || !utf8) return;
    emit(context, lround(CGRectGetMidX(box) * 1000), lround((1 - CGRectGetMidY(box)) * 1000), utf8);
}

static NSString *colorName(const uint8_t *rgb) {
    NSColor *color = [NSColor colorWithSRGBRed:rgb[0] / 255.0 green:rgb[1] / 255.0
                                          blue:rgb[2] / 255.0 alpha:1];
    if (color.saturationComponent < 0.4 || color.brightnessComponent < 0.3) return nil;
    CGFloat hue = color.hueComponent * 360;
    if (hue < 15 || hue >= 345) return @"red";
    if (hue < 45) return @"orange";
    if (hue < 70) return @"yellow";
    if (hue < 165) return @"green";
    if (hue < 195) return @"cyan";
    if (hue < 255) return @"blue";
    if (hue < 295) return @"purple";
    return @"pink";
}

// Require a consistent fill around the center, which can itself be an icon or text.
static NSString *buttonColor(CGContextRef bitmap, CGRect box) {
    const uint8_t *pixels = CGBitmapContextGetData(bitmap);
    size_t w = CGBitmapContextGetWidth(bitmap), h = CGBitmapContextGetHeight(bitmap);
    NSCountedSet *colors = [NSCountedSet set];
    for (int i = 1; i <= 3; i++) {
        for (int j = 1; j <= 3; j++) {
            size_t x = (box.origin.x + box.size.width * i / 4) * w;
            size_t y = (1 - box.origin.y - box.size.height * j / 4) * h;
            if (x >= w || y >= h) continue;
            NSString *color = colorName(pixels + (y * w + x) * 4);
            if (!color) continue;
            [colors addObject:color];
            if ([colors countForObject:color] >= 6) return color;
        }
    }
    return nil;
}

static bool detect(CGImageRef image, SPTarget emit, void *context) {
    VNRecognizeTextRequest *text = [VNRecognizeTextRequest new];
    text.recognitionLanguages = @[@"zh-Hans", @"en-US", @"zh-Hant"];
    text.usesLanguageCorrection = NO;
    VNDetectRectanglesRequest *buttons = [VNDetectRectanglesRequest new];
    buttons.maximumObservations = 32;
    buttons.minimumAspectRatio = 0.1;
    buttons.minimumSize = 0.045;
    buttons.quadratureTolerance = 8;
    VNImageRequestHandler *handler = [[VNImageRequestHandler alloc] initWithCGImage:image options:@{}];
    if (![handler performRequests:@[text, buttons] error:nil]) return false;
    for (VNRecognizedTextObservation *line in text.results) {
        VNRecognizedText *best = [line topCandidates:1].firstObject;
        if (best.confidence >= 0.4) emitTarget(emit, context, line.boundingBox, best.string);
    }
    if (!buttons.results.count) return true;
    size_t w = CGImageGetWidth(image), h = CGImageGetHeight(image);
    CGColorSpaceRef space = CGColorSpaceCreateWithName(kCGColorSpaceSRGB);
    CGContextRef bitmap = CGBitmapContextCreate(NULL, w, h, 8, w * 4, space,
                                                kCGBitmapByteOrder32Big | kCGImageAlphaNoneSkipLast);
    CGColorSpaceRelease(space);
    if (!bitmap) return false;
    CGContextDrawImage(bitmap, CGRectMake(0, 0, w, h), image);
    for (VNRectangleObservation *rect in buttons.results) {
        CGRect box = CGRectIntersection(rect.boundingBox, CGRectMake(0, 0, 1, 1));
        if (CGRectIsEmpty(box) || box.size.width * box.size.height > 0.5) continue;
        emitTarget(emit, context, box, buttonColor(bitmap, box));
    }
    CGContextRelease(bitmap);
    return true;
}

bool skyphone_detect_targets(const uint8_t *jpeg, size_t length, SPTarget emit, void *context) {
    @autoreleasepool {
        CGDataProviderRef provider = CGDataProviderCreateWithData(NULL, jpeg, length, NULL);
        if (!provider) return false;
        CGImageRef image = CGImageCreateWithJPEGDataProvider(provider, NULL, true, kCGRenderingIntentDefault);
        CGDataProviderRelease(provider);
        if (!image) return false;
        bool ok = detect(image, emit, context);
        CGImageRelease(image);
        return ok;
    }
}
