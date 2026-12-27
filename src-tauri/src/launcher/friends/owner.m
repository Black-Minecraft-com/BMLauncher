#import <Foundation/Foundation.h>
#import <LocalAuthentication/LocalAuthentication.h>
#import <dispatch/dispatch.h>

@interface BMDeviceOwner : NSObject
+ (BOOL)confirmTransfer;
@end

@implementation BMDeviceOwner
+ (BOOL)confirmTransfer {
    LAContext *context = [[LAContext alloc] init];
    if (![context canEvaluatePolicy:LAPolicyDeviceOwnerAuthentication error:nil]) return NO;
    dispatch_semaphore_t finished = dispatch_semaphore_create(0);
    __block BOOL approved = NO;
    NSString *reason = [NSLocale.preferredLanguages.firstObject hasPrefix:@"ru"]
        ? @"Перенести друзей BM Launcher на другой компьютер"
        : @"Move your BM Launcher friends to another computer";
    [context evaluatePolicy:LAPolicyDeviceOwnerAuthentication localizedReason:reason reply:^(BOOL success, NSError *error) {
        approved = success && error == nil;
        dispatch_semaphore_signal(finished);
    }];
    long result = dispatch_semaphore_wait(finished, dispatch_time(DISPATCH_TIME_NOW, 90 * NSEC_PER_SEC));
    [context invalidate];
    return result == 0 && approved;
}
@end

int bm_confirm_transfer(void) {
    @autoreleasepool {
        return [BMDeviceOwner confirmTransfer] ? 1 : 0;
    }
}
