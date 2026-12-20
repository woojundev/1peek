//! Where KakaoTalk keeps its data on this platform, and how the account is found and remembered.

#[cfg(not(windows))]
pub use mac::*;
#[cfg(windows)]
pub use win::*;

#[cfg(not(windows))]
mod mac {
    use std::path::{Path, PathBuf};
    use std::sync::atomic::AtomicBool;

    use peek_core::Snapshot;

    pub type Account = peek_core::Account;

    const KAKAO_ID: &str = "com.kakao.KakaoTalkMac";

    pub fn data_dir() -> PathBuf {
        let home = std::env::var_os("HOME")
            .map(PathBuf::from)
            .unwrap_or_default();
        home.join("Library/Containers/com.kakao.KakaoTalkMac/Data")
    }

    /// Whether KakaoTalk is registered with Launch Services (no permission needed).
    #[cfg(target_os = "macos")]
    pub fn installed() -> bool {
        use objc2_app_kit::NSWorkspace;
        use objc2_foundation::NSString;
        NSWorkspace::sharedWorkspace()
            .URLForApplicationWithBundleIdentifier(&NSString::from_str(KAKAO_ID))
            .is_some()
    }
    #[cfg(not(target_os = "macos"))]
    pub fn installed() -> bool {
        true
    }

    pub fn version() -> String {
        plist::Value::from_file("/Applications/KakaoTalk.app/Contents/Info.plist")
            .ok()
            .and_then(|v| {
                v.as_dictionary()?
                    .get("CFBundleShortVersionString")?
                    .as_string()
                    .map(String::from)
            })
            .unwrap_or_default()
    }

    /// No app container yet (stat only).
    pub fn never_run(data_dir: &Path) -> bool {
        data_dir.parent().is_none_or(|c| !c.exists())
    }

    /// The sandbox lets us list the database folder (after the folder was picked).
    pub fn can_read(data_dir: &Path) -> bool {
        std::fs::read_dir(peek_core::db_dir(data_dir)).is_ok()
    }

    /// The database and its WAL (stat only, never opened).
    pub fn sources(data_dir: &Path, acc: &Account) -> Vec<PathBuf> {
        let db = peek_core::db_dir(data_dir).join(peek_core::db_name(acc.user_id, &acc.uuid));
        let wal = PathBuf::from(format!("{}-wal", db.display()));
        vec![db, wal]
    }

    pub fn open(
        data_dir: &Path,
        acc: &Account,
        dir: &Path,
        _: &Path,
    ) -> peek_core::Result<Snapshot> {
        Snapshot::open(data_dir, acc, dir)
    }

    /// The remembered account number, if it still names this Mac's database.
    pub fn stored(data_dir: &Path, file: &Path) -> Option<Account> {
        let user_id = std::fs::read_to_string(file).ok()?.trim().parse().ok()?;
        let acc = Account {
            user_id,
            uuid: peek_core::device_uuid().ok()?,
        };
        peek_core::verify(data_dir, &acc).ok()?;
        Some(acc)
    }

    /// Finds the account number from the app preferences (`progress` 0..1).
    pub fn find(
        data_dir: &Path,
        progress: impl Fn(f32) + Sync,
        cancel: &AtomicBool,
    ) -> peek_core::Result<Account> {
        let uuid = peek_core::device_uuid()?;
        let hashes = peek_core::account_hashes(data_dir)?;
        // Most ids have 9 digits, searched first (the first 9% of the range).
        let user_id = peek_core::find_user_id(&hashes, |r| progress((r / 0.09).min(0.99)), cancel)?;
        let acc = Account { user_id, uuid };
        peek_core::verify(data_dir, &acc)?;
        Ok(acc)
    }

    /// Our own file holding only the account number (re-derivable in seconds).
    pub fn store(file: &Path, acc: &Account) -> std::io::Result<()> {
        use std::io::Write;
        use std::os::unix::fs::OpenOptionsExt;
        std::fs::OpenOptions::new()
            .write(true)
            .create(true)
            .truncate(true)
            .mode(0o600)
            .open(file)?
            .write_all(acc.user_id.to_string().as_bytes())
    }

    /// Opens KakaoTalk, or its Mac App Store page when it isn't installed.
    pub fn open_app() -> bool {
        let open = |args: &[&str]| {
            std::process::Command::new("open")
                .args(args)
                .status()
                .is_ok_and(|s| s.success())
        };
        if installed() {
            open(&["-b", KAKAO_ID])
        } else {
            open(&["macappstore://apps.apple.com/app/id869223134"])
                || open(&["https://apps.apple.com/app/id869223134?mt=12"])
        }
    }
}

#[cfg(windows)]
mod win {
    use std::path::{Path, PathBuf};
    use std::sync::atomic::AtomicBool;

    use peek_core::{Snapshot, WinAccount};
    use windows_sys::Win32::Foundation::LocalFree;
    use windows_sys::Win32::Security::Cryptography::{
        CRYPT_INTEGER_BLOB, CRYPTPROTECT_UI_FORBIDDEN, CryptProtectData, CryptUnprotectData,
    };
    use windows_sys::Win32::System::Registry::{HKEY_CURRENT_USER, RRF_RT_REG_SZ, RegGetValueW};

    pub type Account = WinAccount;

    const DOWNLOAD: &str = "https://www.kakaocorp.com/page/service/service/KakaoTalk";

    fn local() -> PathBuf {
        std::env::var_os("LOCALAPPDATA")
            .map(PathBuf::from)
            .unwrap_or_default()
    }

    pub fn data_dir() -> PathBuf {
        local().join(r"Kakao\Talk")
    }

    fn exe() -> PathBuf {
        local().join(r"Programs\Kakao\KakaoTalk\bin\KakaoTalkUI.exe")
    }

    pub fn installed() -> bool {
        exe().is_file()
    }

    fn reg(key: &str, value: &str) -> Option<String> {
        let w = |s: &str| s.encode_utf16().chain(Some(0)).collect::<Vec<u16>>();
        let (k, v) = (w(key), w(value));
        let mut buf = vec![0u16; 256];
        let mut len = (buf.len() * 2) as u32;
        // SAFETY: NUL-terminated strings and a buffer of `len` bytes.
        let r = unsafe {
            RegGetValueW(
                HKEY_CURRENT_USER,
                k.as_ptr(),
                v.as_ptr(),
                RRF_RT_REG_SZ,
                std::ptr::null_mut(),
                buf.as_mut_ptr().cast(),
                &mut len,
            )
        };
        (r == 0).then(|| {
            buf.truncate((len as usize / 2).saturating_sub(1));
            String::from_utf16_lossy(&buf)
        })
    }

    pub fn version() -> String {
        reg(
            r"Software\Microsoft\Windows\CurrentVersion\Uninstall\Talk",
            "DisplayVersion",
        )
        .unwrap_or_default()
    }

    /// No account folder yet (stat only).
    pub fn never_run(data_dir: &Path) -> bool {
        !data_dir.join("users").is_dir()
    }

    pub fn can_read(data_dir: &Path) -> bool {
        !never_run(data_dir)
    }

    pub fn sources(_: &Path, acc: &Account) -> Vec<PathBuf> {
        peek_core::sources(acc)
    }

    /// `keep`: encrypted originals of recent messages, so deleted ones still show after a restart.
    pub fn open(_: &Path, acc: &Account, dir: &Path, keep: &Path) -> peek_core::Result<Snapshot> {
        Snapshot::open_win(acc, dir, keep)
    }

    fn dpapi(data: &[u8], protect: bool) -> Option<Vec<u8>> {
        let input = CRYPT_INTEGER_BLOB {
            cbData: data.len() as u32,
            pbData: data.as_ptr() as *mut u8,
        };
        let mut out = CRYPT_INTEGER_BLOB {
            cbData: 0,
            pbData: std::ptr::null_mut(),
        };
        use std::ptr::{null, null_mut};
        let flags = CRYPTPROTECT_UI_FORBIDDEN;
        // SAFETY: valid blobs; the output buffer is freed with LocalFree below.
        let ok = unsafe {
            if protect {
                CryptProtectData(&input, null(), null(), null(), null(), flags, &mut out)
            } else {
                CryptUnprotectData(&input, null_mut(), null(), null(), null(), flags, &mut out)
            }
        };
        if ok == 0 {
            return None;
        }
        // SAFETY: the API returned `cbData` bytes at `pbData`.
        let v = unsafe { std::slice::from_raw_parts(out.pbData, out.cbData as usize) }.to_vec();
        // SAFETY: allocated by the API with LocalAlloc.
        unsafe { LocalFree(out.pbData.cast()) };
        Some(v)
    }

    /// The remembered recipe (only this Windows user can decrypt the file), if it still opens an
    /// account folder on this PC.
    pub fn stored(data_dir: &Path, file: &Path) -> Option<Account> {
        let recipe: [u8; 32] = dpapi(&std::fs::read(file).ok()?, false)?.try_into().ok()?;
        let devices = peek_core::device_keys().ok()?;
        peek_core::account_dirs(data_dir)
            .into_iter()
            .find_map(|dir| {
                devices.iter().find_map(|device| {
                    let acc = WinAccount {
                        dir: dir.clone(),
                        recipe,
                        device: device.clone(),
                    };
                    peek_core::verify_win(&acc).ok().map(|_| acc)
                })
            })
    }

    /// Reads the recipe from the running KakaoTalk (`progress` 0..1).
    pub fn find(
        data_dir: &Path,
        progress: impl Fn(f32) + Sync,
        cancel: &AtomicBool,
    ) -> peek_core::Result<Account> {
        if !peek_core::kakao_running() {
            return Err(peek_core::Error::KakaoNotRunning);
        }
        let dir = peek_core::account_dirs(data_dir)
            .into_iter()
            .next()
            .ok_or(peek_core::Error::NoAccount)?;
        let devices = peek_core::device_keys()?;
        let (recipe, device) = peek_core::read_recipe(&dir, &devices, progress, cancel)?;
        Ok(WinAccount {
            dir,
            recipe,
            device,
        })
    }

    pub fn store(file: &Path, acc: &Account) -> std::io::Result<()> {
        let blob = dpapi(&acc.recipe, true).ok_or_else(std::io::Error::last_os_error)?;
        std::fs::write(file, blob)
    }

    /// Opens KakaoTalk, or its download page when it isn't installed.
    pub fn open_app() -> bool {
        if installed() {
            std::process::Command::new(exe()).spawn().is_ok()
        } else {
            std::process::Command::new("explorer")
                .arg(DOWNLOAD)
                .spawn()
                .is_ok()
        }
    }
}
