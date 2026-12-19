//! Touch ID (or account password) through LocalAuthentication.

/// Shown by macOS as "1Peek에서 다음 동작을 시도함: {REASON}".
#[cfg(target_os = "macos")]
const REASON: &str = "잠금 해제";

/// Blocks until the user authenticates or cancels. Call off the main thread.
#[cfg(target_os = "macos")]
pub fn authenticate() -> bool {
    use block2::RcBlock;
    use objc2::runtime::Bool;
    use objc2_foundation::{NSError, NSString};
    use objc2_local_authentication::{LAContext, LAPolicy};

    let (tx, rx) = std::sync::mpsc::channel();
    let reply = RcBlock::new(move |ok: Bool, _err: *mut NSError| {
        let _ = tx.send(ok.as_bool());
    });
    // SAFETY: the reply block only sends on a channel, which is safe from any thread.
    let ctx = unsafe { LAContext::new() };
    unsafe {
        ctx.evaluatePolicy_localizedReason_reply(
            LAPolicy::DeviceOwnerAuthentication,
            &NSString::from_str(REASON),
            &reply,
        );
    }
    let ok = rx.recv().unwrap_or(false);
    drop(ctx);
    ok
}

#[cfg(not(target_os = "macos"))]
pub fn authenticate() -> bool {
    false
}
