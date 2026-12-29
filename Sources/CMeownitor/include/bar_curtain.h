#ifndef BAR_CURTAIN_H
#define BAR_CURTAIN_H

#import <Foundation/Foundation.h>

NS_ASSUME_NONNULL_BEGIN

/// The one edge to Apple's private MenuBarClientCore: while what `bar_curtain_hang` gives back is held, the menu bar shows only the
/// programs that are allowed and the system's own items. The system ties it to this process: when that ends, however it ends, all
/// icons are back. Looked up when it is used, so that a macOS without it is an answer and not a crash.
bool bar_curtain_exists(void);
/// Answers on the main queue, with what is to be dropped later or with why not.
void bar_curtain_hang(NSArray<NSString *> *allowed, void (^answer)(id _Nullable held, NSString *_Nullable why));
void bar_curtain_drop(id held);

NS_ASSUME_NONNULL_END
#endif
