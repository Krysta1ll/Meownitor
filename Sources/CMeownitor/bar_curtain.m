#import "bar_curtain.h"
#import <dlfcn.h>
#import <objc/message.h>

static Class named(NSString *name) {
    dlopen("/System/Library/PrivateFrameworks/MenuBarClientCore.framework/MenuBarClientCore", RTLD_LAZY | RTLD_LOCAL);
    return NSClassFromString(name);
}

static SEL const_sel(const char *name) { return sel_registerName(name); }
#define MAKE const_sel("initWithAllowedSystemItems:allowedBundleIdentifiers:")
#define START const_sel("activateWithConfiguration:completionHandler:")
#define END const_sel("invalidate")

bool bar_curtain_exists(void) {
    Class what = named(@"MBAssessmentModeConfiguration"), hold = named(@"MBAssessmentModeAssertion");
    return [what instancesRespondToSelector:MAKE] && [hold instancesRespondToSelector:START] && [hold instancesRespondToSelector:END];
}

void bar_curtain_hang(NSArray<NSString *> *allowed, void (^answer)(id, NSString *)) {
    void (^say)(id, NSString *) = ^(id held, NSString *why) { dispatch_async(dispatch_get_main_queue(), ^{ answer(held, why); }); };
    if (!bar_curtain_exists()) { say(nil, @"missing"); return; }
    @try {
        // the system's own items by number; numbers it does not know are passed over
        NSMutableArray *system = [NSMutableArray array];
        for (int i = 0; i < 64; i++) [system addObject:@(i)];
        id what = ((id(*)(id, SEL, NSArray *, NSArray *))objc_msgSend)([named(@"MBAssessmentModeConfiguration") alloc], MAKE, system, [allowed copy]);
        id hold = [[named(@"MBAssessmentModeAssertion") alloc] init];
        ((void (*)(id, SEL, id, void (^)(NSError *)))objc_msgSend)(hold, START, what, ^(NSError *e) { say(e ? nil : hold, e.localizedDescription); });
    } @catch (NSException *e) {
        say(nil, e.reason ?: e.name);
    }
}

void bar_curtain_drop(id held) {
    @try {
        if ([held respondsToSelector:END]) ((void (*)(id, SEL))objc_msgSend)(held, END);
    } @catch (NSException *e) {
        NSLog(@"bar curtain: %@", e.reason);
    }
}
