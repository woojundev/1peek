//! Touch ID (or account password) through LocalAuthentication; Windows Hello on Windows.

/// Shown by macOS as "1Peek에서 다음 동작을 시도함: {REASON}"; the Windows Hello prompt's message.
#[cfg(any(target_os = "macos", windows))]
const REASON: &str = "잠금 해제";

/// Blocks until the user authenticates or cancels. Call off the main thread.
#[cfg(target_os = "macos")]
pub fn authenticate(_: &tauri::AppHandle) -> bool {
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

/// Blocks until the user authenticates with Windows Hello (PIN, face, fingerprint) or cancels.
/// The prompt is owned by the main window. Call off the main thread.
#[cfg(windows)]
pub fn authenticate(app: &tauri::AppHandle) -> bool {
    use tauri::Manager;
    use windows::Security::Credentials::UI::{UserConsentVerificationResult, UserConsentVerifier};
    use windows::Win32::Foundation::HWND;
    use windows::Win32::System::WinRT::IUserConsentVerifierInterop;
    use windows::core::{HSTRING, factory};
    use windows_future::IAsyncOperation;

    let Some(hwnd) = app.get_webview_window("main").and_then(|w| w.hwnd().ok()) else {
        return false;
    };
    let run = || -> windows::core::Result<bool> {
        let interop = factory::<UserConsentVerifier, IUserConsentVerifierInterop>()?;
        // SAFETY: a live window handle and a valid message string.
        let op: IAsyncOperation<UserConsentVerificationResult> = unsafe {
            interop.RequestVerificationForWindowAsync(HWND(hwnd.0), &HSTRING::from(REASON))
        }?;
        Ok(op.join()? == UserConsentVerificationResult::Verified)
    };
    run().unwrap_or(false)
}

#[cfg(not(any(target_os = "macos", windows)))]
pub fn authenticate(_: &tauri::AppHandle) -> bool {
    false
}
