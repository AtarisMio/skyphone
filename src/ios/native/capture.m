#import "encoder.h"

#import <AVFoundation/AVFoundation.h>
#import <CoreMediaIO/CMIOHardware.h>
#import <IOKit/IOKitLib.h>
#include <errno.h>
#include <time.h>
#include <unistd.h>

static NSString *normalizedID(NSString *value) {
    return [value.uppercaseString stringByReplacingOccurrencesOfString:@"-" withString:@""];
}

// On newer macOS releases the muxed source has an opaque UUID. The USB serial
// still identifies the phone. Walk the USB plane, including unpublished devices.
static NSString *checkOnlyPhone(NSString *udid) {
    io_iterator_t entries;
    if (IORegistryCreateIterator(MACH_PORT_NULL, "IOUSB", kIORegistryIterateRecursively, &entries) != KERN_SUCCESS) {
        return @"Cannot enumerate USB devices to verify the iPhone UDID.";
    }
    NSMutableSet<NSString *> *serials = [NSMutableSet set];
    io_registry_entry_t entry;
    while ((entry = IOIteratorNext(entries))) {
        id ecid = CFBridgingRelease(IORegistryEntryCreateCFProperty(entry, CFSTR("UsbAppleDeviceECID"), NULL, 0));
        if (ecid) {
            id serial = CFBridgingRelease(IORegistryEntryCreateCFProperty(entry, CFSTR("USB Serial Number"), NULL, 0));
            // An unreadable serial must not turn two attached devices into one.
            [serials addObject:[serial isKindOfClass:NSString.class] ? normalizedID(serial) : @""];
        }
        IOObjectRelease(entry);
    }
    BOOL valid = IOIteratorIsValid(entries);
    IOObjectRelease(entries);
    if (!valid || ![serials containsObject:udid]) {
        return @"Cannot verify the requested iPhone on USB. Check the cable, unlock and trust this Mac.";
    }
    if (serials.count != 1) {
        return @"macOS anonymized the screen IDs. Disconnect other iOS devices before USB capture.";
    }
    return nil;
}

static OSStatus enableWiredScreens(void) {
    CMIOObjectPropertyAddress address = {kCMIOHardwarePropertyAllowWirelessScreenCaptureDevices,
                                         kCMIOObjectPropertyScopeGlobal, kCMIOObjectPropertyElementMain};
    UInt32 allow = 0;
    if (CMIOObjectHasProperty(kCMIOObjectSystemObject, &address)) {
        OSStatus status = CMIOObjectSetPropertyData(kCMIOObjectSystemObject, &address, 0, NULL, sizeof(allow), &allow);
        if (status != noErr) return status;
    }
    address.mSelector = kCMIOHardwarePropertyAllowScreenCaptureDevices;
    allow = 1;
    return CMIOObjectSetPropertyData(kCMIOObjectSystemObject, &address, 0, NULL, sizeof(allow), &allow);
}

// Some macOS versions only start the iOS screen assistant when a resident
// client subscribes to CMIO's device list and reads it directly.
static OSStatus primeDeviceList(const CMIOObjectPropertyAddress *list) {
    UInt32 bytes;
    OSStatus status = CMIOObjectGetPropertyDataSize(kCMIOObjectSystemObject, list, 0, NULL, &bytes);
    if (status != noErr || !bytes) return status;
    NSMutableData *ids = [NSMutableData dataWithLength:bytes];
    return CMIOObjectGetPropertyData(kCMIOObjectSystemObject, list, 0, NULL, bytes, &bytes, ids.mutableBytes);
}

// The helper runs on its own main thread. Let CMIO complete device discovery
// and service stdin even while the Camera permission prompt is open.
static void pump(void) {
    @autoreleasepool {
        CFRunLoopRunInMode(kCFRunLoopDefaultMode, 0.1, false);
    }
}

@interface SPUSBCapture : NSObject <AVCaptureVideoDataOutputSampleBufferDelegate>
@property(nonatomic, strong) SPEncoder *encoder;
@property(nonatomic) uint64_t interval;
@property(nonatomic) BOOL forceKeyframe;
@property(atomic) uint64_t lastFrame;
@property(nonatomic) BOOL stopped;
@property(nonatomic, copy) NSString *error;
@end

@implementation SPUSBCapture {
    uint64_t _nextFrame;
}

- (void)captureOutput:(AVCaptureOutput *)output
    didOutputSampleBuffer:(CMSampleBufferRef)sample
           fromConnection:(AVCaptureConnection *)connection {
    @autoreleasepool {
        // Use one monotonic timebase across format changes and rotations.
        uint64_t now = clock_gettime_nsec_np(CLOCK_UPTIME_RAW);
        if (now < _nextFrame) return;
        CVPixelBufferRef pixels = CMSampleBufferGetImageBuffer(sample);
        if (!pixels) return;
        _nextFrame += _interval;
        if (_nextFrame <= now) _nextFrame = now + _interval;
        self.lastFrame = now;
        [_encoder encodePixelBuffer:pixels timestamp:CMTimeMake(now, NSEC_PER_SEC) forceKeyframe:_forceKeyframe];
        _forceKeyframe = NO;
    }
}

- (BOOL)authorize {
    AVAuthorizationStatus access = [AVCaptureDevice authorizationStatusForMediaType:AVMediaTypeVideo];
    if (access == AVAuthorizationStatusAuthorized) return YES;
    if (access == AVAuthorizationStatusNotDetermined) {
        __block BOOL answered = NO;
        __block BOOL allowed = NO;
        [AVCaptureDevice requestAccessForMediaType:AVMediaTypeVideo completionHandler:^(BOOL granted) {
            dispatch_async(dispatch_get_main_queue(), ^{
                allowed = granted;
                answered = YES;
            });
        }];
        NSTimeInterval deadline = NSProcessInfo.processInfo.systemUptime + 25;
        while (!answered && !self.stopped && NSProcessInfo.processInfo.systemUptime < deadline) pump();
        if (self.stopped) return NO;
        if (allowed) return YES;
        if (!answered) {
            self.error = @"Camera permission timed out. Allow access and try again.";
            return NO;
        }
    }
    self.error = @"USB screen capture needs Camera access for the launching app in System Settings > Privacy & Security.";
    return NO;
}

- (AVCaptureDevice *)findScreen:(NSString *)udid {
    OSStatus status = enableWiredScreens();
    if (status != noErr) {
        self.error = [NSString stringWithFormat:@"Enabling USB screen capture failed (CMIO %d).", (int)status];
        return nil;
    }
#if __MAC_OS_X_VERSION_MIN_REQUIRED >= 140000
    AVCaptureDeviceType type = AVCaptureDeviceTypeExternal;
#else
    AVCaptureDeviceType type;
    if (@available(macOS 14, *)) {
        type = AVCaptureDeviceTypeExternal;
    } else {
        type = AVCaptureDeviceTypeExternalUnknown;
    }
#endif
    CMIOObjectPropertyAddress list = {kCMIOHardwarePropertyDevices, kCMIOObjectPropertyScopeGlobal,
                                      kCMIOObjectPropertyElementMain};
    __block AVCaptureDeviceDiscoverySession *discovery;
    CMIOObjectPropertyListenerBlock changed = ^(UInt32 count, const CMIOObjectPropertyAddress *addresses) {
        (void)count;
        (void)addresses;
        discovery = nil;
    };
    dispatch_queue_t main = dispatch_get_main_queue();
    status = CMIOObjectAddPropertyListenerBlock(kCMIOObjectSystemObject, &list, main, changed);
    if (status != noErr) {
        self.error = [NSString stringWithFormat:@"Cannot monitor USB screens (CMIO %d).", (int)status];
        return nil;
    }
    AVCaptureDevice *match = nil;
    status = primeDeviceList(&list);
    NSTimeInterval deadline = NSProcessInfo.processInfo.systemUptime + 12;
    while (status == noErr && !self.stopped && NSProcessInfo.processInfo.systemUptime < deadline) {
        // Never open a video-only source, including Continuity Camera.
        if (!discovery) {
            discovery = [AVCaptureDeviceDiscoverySession discoverySessionWithDeviceTypes:@[type]
                                                                               mediaType:AVMediaTypeMuxed
                                                                                position:AVCaptureDevicePositionUnspecified];
        }
        NSArray<AVCaptureDevice *> *screens = discovery.devices;
        for (AVCaptureDevice *device in screens) {
            if ([normalizedID(device.uniqueID) isEqualToString:udid]) {
                match = device;
                break;
            }
        }
        if (match) break;
        AVCaptureDevice *only = screens.firstObject;
        if (screens.count == 1 && [only.modelID isEqualToString:@"iOS Device"] &&
            [[NSUUID alloc] initWithUUIDString:only.uniqueID]) {
            self.error = checkOnlyPhone(udid);
            if (!self.error) match = only;
            break;
        }
        pump();
    }
    OSStatus removed = CMIOObjectRemovePropertyListenerBlock(kCMIOObjectSystemObject, &list, main, changed);
    if (status != noErr || removed != noErr) {
        self.error = [NSString stringWithFormat:@"USB screen discovery failed (CMIO %d).", (int)(status ?: removed)];
        return nil;
    }
    if (!match && !self.stopped && !self.error) {
        self.error = discovery.devices.count > 1
            ? @"No unique USB screen matches this UDID. Disconnect other iOS devices."
            : @"No matching USB screen. Unlock the iPhone, trust this Mac and close other capture apps.";
    }
    return match;
}

- (void)runScreen:(AVCaptureDevice *)screen frames:(dispatch_queue_t)frames {
    NSError *error = nil;
    AVCaptureDeviceInput *input = [AVCaptureDeviceInput deviceInputWithDevice:screen error:&error];
    if (!input) {
        self.error = [NSString stringWithFormat:@"Cannot open USB screen: %@", error.localizedDescription];
        return;
    }
    for (AVCaptureInputPort *port in input.ports) {
        if ([port.mediaType isEqualToString:AVMediaTypeAudio]) port.enabled = NO;
    }
    AVCaptureSession *session = [AVCaptureSession new];
    if (![session canAddInput:input]) {
        self.error = @"Cannot open iPhone screen input. Close other capture apps.";
        return;
    }
    [session addInput:input];
    AVCaptureVideoDataOutput *output = [AVCaptureVideoDataOutput new];
    if (![session canAddOutput:output]) {
        self.error = @"The iPhone screen provides no video output.";
        return;
    }
    [session addOutput:output];
    output.alwaysDiscardsLateVideoFrames = YES;
    output.videoSettings = @{
        (__bridge NSString *)kCVPixelBufferPixelFormatTypeKey: @(kCVPixelFormatType_420YpCbCr8BiPlanarVideoRange),
        (__bridge NSString *)kCVPixelBufferIOSurfacePropertiesKey: @{},
    };
    [output setSampleBufferDelegate:self queue:frames];
    NSNotificationCenter *center = NSNotificationCenter.defaultCenter;
    id observer = [center addObserverForName:AVCaptureSessionRuntimeErrorNotification object:session
                                      queue:NSOperationQueue.mainQueue usingBlock:^(NSNotification *note) {
        NSError *failure = note.userInfo[AVCaptureSessionErrorKey];
        self.error = [NSString stringWithFormat:@"USB screen capture failed: %@", failure.localizedDescription];
    }];
    dispatch_queue_t control = dispatch_queue_create("skyphone.usb.session", DISPATCH_QUEUE_SERIAL);
    uint64_t start = clock_gettime_nsec_np(CLOCK_UPTIME_RAW);
    dispatch_async(control, ^{ [session startRunning]; });
    while (!self.stopped && !self.error) {
        pump();
        if (self.stopped || self.error) break;
        uint64_t last = self.lastFrame;
        if (!screen.isConnected) {
            self.error = @"The iPhone USB screen disconnected.";
        } else if (clock_gettime_nsec_np(CLOCK_UPTIME_RAW) - (last ?: start) > 8 * NSEC_PER_SEC) {
            self.error = @"No USB video frames. Unlock the iPhone and close other capture apps.";
        }
    }
    [center removeObserver:observer];
    [output setSampleBufferDelegate:nil queue:NULL];
    dispatch_sync(control, ^{ [session stopRunning]; });
    dispatch_sync(frames, ^{ self.encoder = nil; });
}

@end

int skyphone_usb_main(const char *udid, uint32_t max_edge, uint32_t fps, uint32_t bitrate) {
    @autoreleasepool {
        SPUSBCapture *capture = [SPUSBCapture new];
        dispatch_queue_t frames = dispatch_queue_create("skyphone.usb.frames", DISPATCH_QUEUE_SERIAL);
        dispatch_source_t commands = dispatch_source_create(DISPATCH_SOURCE_TYPE_READ, STDIN_FILENO, 0,
                                                           dispatch_get_main_queue());
        dispatch_source_set_event_handler(commands, ^{
            char bytes[128];
            ssize_t n = read(STDIN_FILENO, bytes, sizeof(bytes));
            if (n == 0) {
                capture.stopped = YES;
            } else if (n < 0) {
                if (errno != EINTR && errno != EAGAIN) {
                    capture.error = [NSString stringWithFormat:@"USB control pipe: %s", strerror(errno)];
                    capture.stopped = YES;
                }
            } else if (memchr(bytes, 'K', n)) {
                dispatch_async(frames, ^{ capture.forceKeyframe = YES; });
            }
        });
        dispatch_resume(commands);
        if ([capture authorize]) {
            AVCaptureDevice *screen = [capture findScreen:normalizedID([NSString stringWithUTF8String:udid])];
            if (screen) {
                capture.interval = NSEC_PER_SEC / fps;
                capture.encoder = [[SPEncoder alloc] initWithMaxEdge:max_edge fps:fps bitrate:bitrate];
                [capture runScreen:screen frames:frames];
            }
        }
        dispatch_source_cancel(commands);
        if (!capture.error) return EXIT_SUCCESS;
        fprintf(stderr, "%s\n", capture.error.UTF8String);
        return EXIT_FAILURE;
    }
}
