//! When the Mac is left alone: seconds since the last input, and screen lock / sleep / screensaver.

/// Seconds since the last keyboard, mouse or trackpad input anywhere in this login session.
#[cfg(target_os = "macos")]
pub fn idle_seconds() -> f64 {
    #[link(name = "CoreGraphics", kind = "framework")]
    unsafe extern "C" {
        fn CGEventSourceSecondsSinceLastEventType(state: i32, event: u32) -> f64;
    }
    const COMBINED_SESSION_STATE: i32 = 0;
    const ANY_INPUT_EVENT: u32 = !0;
    // SAFETY: a pure query with constant arguments.
    unsafe { CGEventSourceSecondsSinceLastEventType(COMBINED_SESSION_STATE, ANY_INPUT_EVENT) }
}

#[cfg(not(target_os = "macos"))]
pub fn idle_seconds() -> f64 {
    0.0
}

/// Calls `f` on the main thread when the screen locks, the Mac goes to sleep or the screensaver
/// starts. Call once, from the main thread; the observers live as long as the app.
#[cfg(target_os = "macos")]
pub fn on_leave(f: impl Fn() + 'static) {
    use std::ptr::NonNull;

    use block2::RcBlock;
    use objc2_app_kit::{NSWorkspace, NSWorkspaceWillSleepNotification};
    use objc2_foundation::{NSDistributedNotificationCenter, NSNotification, NSString};

    let block = RcBlock::new(move |_: NonNull<NSNotification>| f());
    let distributed = NSDistributedNotificationCenter::defaultCenter();
    for name in ["com.apple.screenIsLocked", "com.apple.screensaver.didstart"] {
        // SAFETY: no object filter; a nil queue runs the block on the posting (main) thread.
        let token = unsafe {
            distributed.addObserverForName_object_queue_usingBlock(
                Some(&NSString::from_str(name)),
                None,
                None,
                &block,
            )
        };
        std::mem::forget(token);
    }
    // SAFETY: as above; the extern static is a valid notification name.
    let token = unsafe {
        NSWorkspace::sharedWorkspace()
            .notificationCenter()
            .addObserverForName_object_queue_usingBlock(
                Some(NSWorkspaceWillSleepNotification),
                None,
                None,
                &block,
            )
    };
    std::mem::forget(token);
}

#[cfg(not(target_os = "macos"))]
pub fn on_leave(_: impl Fn() + 'static) {}
