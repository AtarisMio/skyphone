// Runs on the main thread of the short-lived helper, without a web view.
#import <AppKit/AppKit.h>
#import <LocalAuthentication/LocalAuthentication.h>
#include <stdbool.h>
#import <IOKit/IOKitLib.h>
#import <IOKit/pwr_mgt/IOPM.h>

static BOOL lidClosed(void) {
    io_service_t root = IOServiceGetMatchingService(MACH_PORT_NULL, IOServiceMatching("IOPMrootDomain"));
    if (!root) return NO;
    CFTypeRef value = IORegistryEntryCreateCFProperty(root, CFSTR(kAppleClamshellStateKey), NULL, 0);
    IOObjectRelease(root);
    BOOL closed = value && CFEqual(value, kCFBooleanTrue);
    if (value) CFRelease(value);
    return closed;
}

// Choose once before the prompt. A cancelled or failed Touch ID attempt is final.
static LAPolicy authenticationPolicy(LAContext *context, BOOL closed) {
    LAPolicy biometric = LAPolicyDeviceOwnerAuthenticationWithBiometrics;
    if ([context canEvaluatePolicy:biometric error:nil]) return biometric;
    return closed && [context canEvaluatePolicy:LAPolicyDeviceOwnerAuthentication error:nil]
        ? LAPolicyDeviceOwnerAuthentication : 0;
}

static BOOL validInput(NSString *value, BOOL android, NSUInteger limit) {
    NSUInteger bytes = [value lengthOfBytesUsingEncoding:NSUTF8StringEncoding];
    if (!bytes || bytes > limit) return NO;
    if (android) {
        NSCharacterSet *printable = [NSCharacterSet characterSetWithRange:NSMakeRange(0x20, 95)];
        return [value rangeOfCharacterFromSet:printable.invertedSet].location == NSNotFound;
    }
    // Keep submission and automation keys out of the single-line field.
    NSCharacterSet *keys = [NSCharacterSet characterSetWithRange:NSMakeRange(0xe000, 0x1900)];
    return [value rangeOfCharacterFromSet:NSCharacterSet.controlCharacterSet].location == NSNotFound &&
           [value rangeOfCharacterFromSet:NSCharacterSet.newlineCharacterSet].location == NSNotFound &&
           [value rangeOfCharacterFromSet:keys].location == NSNotFound;
}

@interface SPPrivateField : NSSecureTextField
@property (weak) NSButton *confirm;
@property BOOL android;
@property NSUInteger limit;
@end

@implementation SPPrivateField
- (BOOL)becomeFirstResponder {
    if (![super becomeFirstResponder]) return NO;
    NSTextView *editor = (NSTextView *)self.currentEditor;
    [editor unregisterDraggedTypes];
    editor.allowsUndo = NO;
    editor.automaticTextReplacementEnabled = NO;
    editor.automaticSpellingCorrectionEnabled = NO;
    editor.automaticTextCompletionEnabled = NO;
    editor.automaticQuoteSubstitutionEnabled = NO;
    editor.automaticDashSubstitutionEnabled = NO;
    editor.continuousSpellCheckingEnabled = NO;
    editor.accessibilityProtectedContent = YES;
    editor.accessibilityElement = NO;
    editor.menu = nil;
    return YES;
}

// The standard secure editor delegates changes to its owning text field.
// Refuse paste, drag, completion and other replacement sources.
- (BOOL)textView:(NSTextView *)view shouldChangeTextInRange:(NSRange)range
    replacementString:(NSString *)replacement {
    NSEvent *event = NSApp.currentEvent;
    return replacement.length == 0 ||
        (event.type == NSEventTypeKeyDown &&
         !(event.modifierFlags & (NSEventModifierFlagCommand | NSEventModifierFlagControl)) &&
         [event.characters isEqualToString:replacement]);
}

- (void)textDidChange:(NSNotification *)notification {
    [super textDidChange:notification];
    self.confirm.enabled = validInput(self.stringValue, self.android, self.limit);
}
@end

// Release the editor and its temporary strings before system authentication.
static NSUInteger readPassword(NSString *target, BOOL android, BOOL zh, NSDate *deadline,
                               uint8_t *out, size_t capacity) {
    @autoreleasepool {
        NSAlert *alert = [NSAlert new];
        alert.messageText = zh ? @"安全输入密码" : @"Private password entry";
        NSString *instructions = zh
            ? @"Skyphone 已停止采集和远程控制。只输入密码，不提交表单。完成后请手动恢复。\n\n"
               "网页登录只能识别浏览器，请在手机上核对域名。"
            : @"Skyphone capture and remote control are off. Your password will be filled without "
               "submitting the form. Resume manually.\n\nFor websites, only the browser is identified. "
               "Verify the domain on your phone.";
        NSString *hint = android ? (zh ? @"手动输入，限 256 个可打印 ASCII 字符" : @"Type up to 256 printable ASCII characters")
                                 : (zh ? @"手动输入，最多 256 字节" : @"Type a password, up to 256 bytes");
        alert.informativeText = [NSString stringWithFormat:@"%@\n\n%@", target, instructions];
        NSButton *send = [alert addButtonWithTitle:zh ? @"验证并输入" : @"Verify and fill"];
        send.enabled = NO;
        [alert addButtonWithTitle:zh ? @"取消" : @"Cancel"].keyEquivalent = @"\e";
        SPPrivateField *field = [[SPPrivateField alloc] initWithFrame:NSMakeRect(0, 0, 320, 26)];
        field.confirm = send;
        field.limit = capacity;
        field.android = android;
        field.placeholderString = hint;
        field.usesSingleLineMode = YES;
        field.automaticTextCompletionEnabled = NO;
        field.contentType = nil;
        field.accessibilityProtectedContent = YES;
        field.accessibilityElement = NO;
        if (@available(macOS 15.2, *)) field.allowsWritingTools = NO;
        [field unregisterDraggedTypes];
        alert.accessoryView = field;
        [alert layout];
        NSWindow *window = alert.window;
        window.initialFirstResponder = field;
        window.restorable = NO;
        window.sharingType = NSWindowSharingNone; // Legacy only. Never rely on window capture exclusion.
        window.defaultButtonCell = nil;
        send.keyEquivalent = @"";

        NSNotificationCenter *center = NSNotificationCenter.defaultCenter;
        id lostFocus = [center addObserverForName:NSWindowDidResignKeyNotification
            object:window queue:nil usingBlock:^(NSNotification *__unused note) {
                if (NSApp.modalWindow == window) [NSApp stopModalWithCode:NSModalResponseCancel];
            }];
        NSTimer *timer = [[NSTimer alloc] initWithFireDate:deadline interval:0 repeats:NO
            block:^(NSTimer *__unused timer) { [NSApp stopModalWithCode:NSModalResponseCancel]; }];
        [NSRunLoop.mainRunLoop addTimer:timer forMode:NSModalPanelRunLoopMode];
        if (@available(macOS 14, *)) [NSApp activate];
        else [NSApp activateIgnoringOtherApps:YES];
        NSModalResponse response = [alert runModal];
        [timer invalidate];
        [center removeObserver:lostFocus];
        NSUInteger written = 0;
        if (response == NSAlertFirstButtonReturn && NSApp.active && send.enabled) {
            NSString *value = field.stringValue;
            NSRange remaining;
            if (!validInput(value, android, capacity) ||
                ![value getBytes:out maxLength:capacity usedLength:&written
                       encoding:NSUTF8StringEncoding options:0
                          range:NSMakeRange(0, value.length) remainingRange:&remaining] ||
                remaining.length) written = 0;
        }
        [field abortEditing];
        field.stringValue = @"";
        [window makeFirstResponder:nil];
        [window orderOut:nil];
        return written;
    }
}

// Returns the number of bytes, 0 on cancel/timeout, or -1 on failure.
int skyphone_private_prompt(const char *device, const char *app, bool android, bool zh,
                            uint8_t *out, size_t capacity) {
    @autoreleasepool {
        if (!NSThread.isMainThread) return -1;
        [NSApplication sharedApplication];
        [NSApp setActivationPolicy:NSApplicationActivationPolicyAccessory];
        [NSApp finishLaunching];
        LAContext *context = [LAContext new];
        context.touchIDAuthenticationAllowableReuseDuration = 0;
        LAPolicy policy = authenticationPolicy(context, lidClosed());
        if (!policy) return -1;
        if (policy == LAPolicyDeviceOwnerAuthenticationWithBiometrics) context.localizedFallbackTitle = @"";

        NSString *target = [NSString stringWithFormat:@"%@  ·  %@", @(device), @(app)];
        NSDate *deadline = [NSDate dateWithTimeIntervalSinceNow:60];
        NSUInteger written = readPassword(target, android, zh, deadline, out, capacity);
        if (!written || deadline.timeIntervalSinceNow <= 0) return 0;
        if (policy == LAPolicyDeviceOwnerAuthentication && !lidClosed()) return -1;

        NSString *reason = [NSString stringWithFormat:
            zh ? @"将密码输入 %@。" : @"Fill the password for %@.", target];
        __block int result = -2;
        [context evaluatePolicy:policy localizedReason:reason reply:^(BOOL ok, NSError *error) {
            dispatch_async(dispatch_get_main_queue(), ^{
                result = ok ? (int)written : (error.code == LAErrorUserCancel ? 0 : -1);
            });
        }];
        while (result == -2 && deadline.timeIntervalSinceNow > 0) {
            [NSRunLoop.mainRunLoop runMode:NSDefaultRunLoopMode beforeDate:deadline];
        }
        [context invalidate];
        return deadline.timeIntervalSinceNow > 0 ? result : 0;
    }
}
