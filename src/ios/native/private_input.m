// This file is the entire test entry point for a temporary *private* runner.
// It links the pinned WDA support library, but never starts its HTTP server.
// The build prepends a random loopback port and a pair of single-use nonces.
#import <XCTest/XCTest.h>
#import <WebDriverAgentLib/FBConfiguration.h>
#import <WebDriverAgentLib/XCUIApplication+FBHelpers.h>
#import <WebDriverAgentLib/XCUIDevice+FBHelpers.h>
#import <WebDriverAgentLib/XCUIElement+FBWebDriverAttributes.h>
#import "../PrivateHeaders/XCTest/XCUIApplication.h"
#import "../PrivateHeaders/XCTest/XCPointerEventPath.h"
#import "../WebDriverAgentLib/Utilities/FBXCTestDaemonsProxy.h"

#include <arpa/inet.h>
#include <notify.h>
#include <poll.h>
#include <sys/socket.h>
#include <unistd.h>

// Fail closed if the lock service cannot be queried. The WDA event listener
// alone has no initial state when a runner is launched on a locked phone.
static BOOL unlocked(void) {
  int token;
  if (notify_register_check("com.apple.springboard.lockstate", &token) != NOTIFY_STATUS_OK) {
    return NO;
  }
  uint64_t state = UINT64_MAX;
  uint32_t result = notify_get_state(token, &state);
  notify_cancel(token);
  return result == NOTIFY_STATUS_OK && state == 0 && !XCUIDevice.sharedDevice.fb_isScreenLocked;
}

// Only the public bundle identifier leaves the phone. Hold on to the original
// process and element identifiers locally, never to a field's value or label.
static NSArray *focus(void) {
  if (!unlocked()) return nil;
  NSArray<XCUIApplication *> *apps = [XCUIApplication fb_activeApplications];
  if (apps.count != 1) return nil;
  XCUIApplication *app = apps.firstObject;
  NSString *bundle = app.bundleID;
  if (!bundle.length || ([bundle.lowercaseString hasPrefix:@"com.apple."]
                         && ![bundle.lowercaseString isEqualToString:@"com.apple.mobilesafari"])
      || app.state != XCUIApplicationStateRunningForeground || app.processID <= 0
      || app.alerts.count != 0) return nil;
  XCUIElement *field = app.fb_activeElement;
  if (field.elementType != XCUIElementTypeSecureTextField || !field.enabled
      || !field.hasKeyboardFocus) return nil;
  NSString *uid = field.wdUID;
  return uid.length ? @[bundle, @(app.processID), uid] : nil;
}

// Neither FBTypeText nor WDA's element/value route is suitable: they put
// characters into the XCTest event title and pass shouldRedact:NO.
static BOOL enterText(NSString *text, NSArray *target) {
  XCPointerEventPath *path = [[XCPointerEventPath alloc] initForTextInput];
  [path typeText:text atOffset:0 typingSpeed:60 shouldRedact:YES];
  XCSynthesizedEventRecord *event =
      [[XCSynthesizedEventRecord alloc] initWithName:@"Private input"];
  [event addPointerEventPath:path];
  if (![target isEqualToArray:focus()] || !unlocked()) return NO;
  return [FBXCTestDaemonsProxy synthesizeEventWithRecord:event error:NULL];
}

static void serveOnce(int fd) {
  int yes = 1;
  struct timeval timeout = { .tv_sec = 5 };
  if (setsockopt(fd, SOL_SOCKET, SO_NOSIGPIPE, &yes, sizeof(yes)) ||
      setsockopt(fd, SOL_SOCKET, SO_RCVTIMEO, &timeout, sizeof(timeout)) ||
      setsockopt(fd, SOL_SOCKET, SO_SNDTIMEO, &timeout, sizeof(timeout))) return;
  uint8_t proof[sizeof(hostNonce)];
  if (send(fd, runnerNonce, sizeof(runnerNonce), 0) != sizeof(runnerNonce)
      || recv(fd, proof, sizeof(proof), MSG_WAITALL) != sizeof(proof)
      || memcmp(proof, hostNonce, sizeof(proof))) return;

  NSArray *target = focus();
  NSData *bundle = [target.firstObject dataUsingEncoding:NSASCIIStringEncoding];
  if (!bundle.length || bundle.length > UINT8_MAX) return;
  uint8_t count = (uint8_t)bundle.length;
  if (send(fd, &count, 1, 0) != 1 ||
      send(fd, bundle.bytes, count, 0) != count) return;

  // One dedicated connection, one input. Once the Mac drops the connection
  // (cancel, unplug, timeout), this runner cannot accept another request.
  struct pollfd pending = { .fd = fd, .events = POLLIN };
  if (poll(&pending, 1, 90000) != 1) return;
  uint16_t length;
  if (recv(fd, &length, sizeof(length), MSG_WAITALL) != sizeof(length)) return;
  length = ntohs(length);
  uint8_t bytes[256] = {0};
  if (length == 0 || length > sizeof(bytes)) return;
  @try {
    if (recv(fd, bytes, length, MSG_WAITALL) != length) return;
    @autoreleasepool {
      NSString *text = [[NSString alloc] initWithBytes:bytes length:length encoding:NSUTF8StringEncoding];
      if (!text.length || [text rangeOfCharacterFromSet:NSCharacterSet.controlCharacterSet].location != NSNotFound
          || [text rangeOfCharacterFromSet:NSCharacterSet.newlineCharacterSet].location != NSNotFound
          || [text rangeOfCharacterFromSet:[NSCharacterSet characterSetWithRange:NSMakeRange(0xE000, 0x1900)]].location != NSNotFound) return;
      if (enterText(text, target)) send(fd, "\1", 1, 0);
    }
  } @finally {
    memset_s(bytes, sizeof(bytes), 0, sizeof(bytes));
  }
}

@interface SkyphonePrivateInput : XCTestCase
@end

@implementation SkyphonePrivateInput
+ (void)setUp {
  [FBConfiguration disableScreenshots];
  [FBConfiguration disableScreenRecordings];
  [FBConfiguration disableRemoteQueryEvaluation];
  [FBConfiguration disableApplicationUIInterruptionsHandling];
  [super setUp];
}

- (void)testPrivateInput {
  NSUserDefaults *prefs = NSUserDefaults.standardUserDefaults;
  if (![prefs boolForKey:@"DisableScreenshots"] || ![prefs boolForKey:@"DisableDiagnosticScreenRecordings"]) return;
  struct sockaddr_in addr = {
    .sin_len = sizeof(addr), .sin_family = AF_INET, .sin_port = htons(privatePort),
    .sin_addr = { .s_addr = htonl(INADDR_LOOPBACK) },
  };
  int listener = socket(AF_INET, SOCK_STREAM, 0);
  if (listener < 0) return;
  int fd = -1;
  struct pollfd pending = { .fd = listener, .events = POLLIN };
  if (!bind(listener, (struct sockaddr *)&addr, sizeof(addr)) &&
      !listen(listener, 1) && poll(&pending, 1, 30000) == 1) {
    fd = accept(listener, NULL, NULL);
  }
  close(listener);
  if (fd < 0) return;
  @try {
    serveOnce(fd);
  } @catch (__unused NSException *exception) {
    // Unsupported XCTest APIs and focus changes both fail by closing the
    // socket. Never forward OS exception details into the test report.
  } @finally {
    close(fd);
  }
}
@end
