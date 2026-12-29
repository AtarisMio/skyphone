// Offline only. Never evaluate a real policy, show a prompt or contact a phone.
#import "private_input.m"
#include <assert.h>

@interface PolicyProbe : LAContext
@property BOOL touchIDAvailable;
@property BOOL systemAvailable;
@property NSUInteger systemChecks;
@end

@implementation PolicyProbe
- (BOOL)canEvaluatePolicy:(LAPolicy)policy error:(NSError **)error {
    if (policy == LAPolicyDeviceOwnerAuthenticationWithBiometrics) return self.touchIDAvailable;
    assert(policy == LAPolicyDeviceOwnerAuthentication);
    self.systemChecks++;
    return self.systemAvailable;
}
@end

int main(void) {
    @autoreleasepool {
        PolicyProbe *probe = [PolicyProbe new];
        probe.systemAvailable = YES;
        probe.touchIDAvailable = YES;
        assert(authenticationPolicy(probe, NO) == LAPolicyDeviceOwnerAuthenticationWithBiometrics);
        assert(authenticationPolicy(probe, YES) == LAPolicyDeviceOwnerAuthenticationWithBiometrics);
        probe.touchIDAvailable = NO;
        assert(authenticationPolicy(probe, NO) == 0);
        assert(probe.systemChecks == 0);
        assert(authenticationPolicy(probe, YES) == LAPolicyDeviceOwnerAuthentication);
        probe.systemAvailable = NO;
        assert(authenticationPolicy(probe, YES) == 0);

        assert(!validInput(@"", NO, 256));
        assert(!validInput(@"a\nb", NO, 256));
        assert(!validInput(@"\uE007", NO, 256));
        assert(!validInput(@"\u2028", NO, 256));
        assert(validInput(@"abc !~", YES, 6));
        assert(!validInput(@"abc !~", YES, 5));
        assert(!validInput(@"🔐", YES, 256));
        assert(!validInput(@"🔐", NO, 3));
        assert(validInput(@"🔐", NO, 4));
    }
}
