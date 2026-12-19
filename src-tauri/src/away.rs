//! When the computer is left alone: seconds since the last input, and screen lock / sleep / screensaver.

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

/// Seconds since the last keyboard or mouse input in this session.
#[cfg(windows)]
pub fn idle_seconds() -> f64 {
    use windows_sys::Win32::System::SystemInformation::GetTickCount64;
    use windows_sys::Win32::UI::Input::KeyboardAndMouse::{GetLastInputInfo, LASTINPUTINFO};
    let mut li = LASTINPUTINFO {
        cbSize: size_of::<LASTINPUTINFO>() as u32,
        dwTime: 0,
    };
    // SAFETY: a properly sized struct.
    if unsafe { GetLastInputInfo(&mut li) } == 0 {
        return 0.0;
    }
    // `dwTime` is a 32-bit tick count.
    let now = unsafe { GetTickCount64() } as u32;
    f64::from(now.wrapping_sub(li.dwTime)) / 1000.0
}

#[cfg(not(any(target_os = "macos", windows)))]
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

/// Calls `f` (on a background thread) when the screen locks — the input desktop is then the
/// secure one — or the computer wakes from sleep (a 1 s poll that took much longer).
#[cfg(windows)]
pub fn on_leave(f: impl Fn() + Send + 'static) {
    use std::time::{Duration, Instant};
    use windows_sys::Win32::System::StationsAndDesktops::{
        CloseDesktop, DESKTOP_SWITCHDESKTOP, OpenInputDesktop, SwitchDesktop,
    };
    fn locked() -> bool {
        // SAFETY: plain calls; the handle is closed right away.
        unsafe {
            let h = OpenInputDesktop(0, 0, DESKTOP_SWITCHDESKTOP);
            if h.is_null() {
                return true;
            }
            let ok = SwitchDesktop(h) != 0;
            CloseDesktop(h);
            !ok
        }
    }
    std::thread::spawn(move || {
        let mut was = locked();
        let mut last = Instant::now();
        loop {
            std::thread::sleep(Duration::from_secs(1));
            let slept = last.elapsed() > Duration::from_secs(10);
            last = Instant::now();
            let now = locked();
            if (now && !was) || slept {
                f();
            }
            was = now;
        }
    });
}

#[cfg(not(any(target_os = "macos", windows)))]
pub fn on_leave(_: impl Fn() + 'static) {}
