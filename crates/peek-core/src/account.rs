use std::fmt;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering::Relaxed};

use base64::Engine;
use rayon::prelude::*;
use sha2::{Digest, Sha256, Sha512};

use crate::{Error, Result};

/// Logged-in account. `Debug` never shows the values.
#[derive(Clone, PartialEq, Eq)]
pub struct Account {
    pub user_id: u64,
    pub uuid: String,
}

impl fmt::Debug for Account {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Account")
            .field("user_id", &"<redacted>")
            .field("uuid", &"<redacted>")
            .finish()
    }
}

/// Hardware UUID (`IOPlatformUUID`).
#[cfg(target_os = "macos")]
pub fn device_uuid() -> Result<String> {
    let out = std::process::Command::new("/usr/sbin/ioreg")
        .args(["-rd1", "-c", "IOPlatformExpertDevice"])
        .output()?;
    String::from_utf8_lossy(&out.stdout)
        .lines()
        .find(|l| l.contains("\"IOPlatformUUID\""))
        .and_then(|l| l.split('"').nth(3))
        .filter(|u| u.len() == 36)
        .map(str::to_owned)
        .ok_or(Error::NoUuid)
}

#[cfg(not(target_os = "macos"))]
pub fn device_uuid() -> Result<String> {
    Err(Error::Unsupported)
}

const ACCOUNT_KEY: &str = "DENYFILEEXTIONSIONREVISION:";

/// `sha512(userId)` candidates from the app preferences, excluding the logged-out `sha512("0")`.
pub fn account_hashes(data_dir: &Path) -> Result<Vec<[u8; 64]>> {
    let zero: [u8; 64] = Sha512::digest(b"0").into();
    let mut out = Vec::new();
    for entry in std::fs::read_dir(data_dir.join("Library/Preferences"))? {
        let name = entry?.file_name();
        let name = name.to_string_lossy();
        if !(name.starts_with("com.kakao.KakaoTalkMac") && name.ends_with(".plist")) {
            continue;
        }
        let value = plist::Value::from_file(data_dir.join("Library/Preferences").join(&*name))?;
        let Some(dict) = value.as_dictionary() else {
            continue;
        };
        for key in dict.keys() {
            if let Some(h) = key.strip_prefix(ACCOUNT_KEY).and_then(hex64)
                && h != zero
                && !out.contains(&h)
            {
                out.push(h);
            }
        }
    }
    if out.is_empty() {
        return Err(Error::NoAccount);
    }
    Ok(out)
}

fn hex64(s: &str) -> Option<[u8; 64]> {
    let b = s.as_bytes();
    if b.len() != 128 {
        return None;
    }
    let nib = |c: u8| (c as char).to_digit(16).map(|d| d as u8);
    let mut out = [0u8; 64];
    for (i, o) in out.iter_mut().enumerate() {
        *o = nib(b[2 * i])? << 4 | nib(b[2 * i + 1])?;
    }
    Some(out)
}

/// Finds the decimal user id whose sha512 is one of `hashes` (9 digits first, then shorter, then 10).
/// `progress` gets the searched fraction of the whole 1..10^10 space.
pub fn find_user_id(
    hashes: &[[u8; 64]],
    progress: impl Fn(f32) + Sync,
    cancel: &AtomicBool,
) -> Result<u64> {
    let mut ranges = vec![(100_000_000, 1_000_000_000)];
    ranges.extend((0..8).map(|d| (10u64.pow(d), 10u64.pow(d + 1))));
    ranges.push((1_000_000_000, 10_000_000_000));
    search(&ranges, hashes, progress, cancel)
}

const CHUNK: u64 = 1 << 20;

/// Each range must lie within one decade (all numbers have the same digit count).
fn search(
    ranges: &[(u64, u64)],
    hashes: &[[u8; 64]],
    progress: impl Fn(f32) + Sync,
    cancel: &AtomicBool,
) -> Result<u64> {
    if hashes.is_empty() {
        return Err(Error::NoAccount);
    }
    let targets: Vec<[u64; 8]> = hashes
        .iter()
        .map(|h| {
            std::array::from_fn(|i| u64::from_be_bytes(h[i * 8..i * 8 + 8].try_into().unwrap()))
        })
        .collect();
    let total: u64 = ranges.iter().map(|(lo, hi)| hi - lo).sum();
    let done = AtomicU64::new(0);
    let found = AtomicU64::new(0);
    for &(lo, hi) in ranges {
        (0..(hi - lo).div_ceil(CHUNK))
            .into_par_iter()
            .for_each(|c| {
                if found.load(Relaxed) != 0 || cancel.load(Relaxed) {
                    return;
                }
                let start = lo + c * CHUNK;
                let end = (start + CHUNK).min(hi);
                if let Some(n) = scan(start, end, &targets, &found, cancel) {
                    found.store(n, Relaxed);
                }
                let d = done.fetch_add(end - start, Relaxed) + end - start;
                progress(d as f32 / total as f32);
            });
        match found.load(Relaxed) {
            0 if cancel.load(Relaxed) => return Err(Error::Cancelled),
            0 => {}
            n => return Ok(n),
        }
    }
    Err(Error::UserIdNotFound)
}

const SHA512_IV: [u64; 8] = [
    0x6a09e667f3bcc908,
    0xbb67ae8584caa73b,
    0x3c6ef372fe94f82b,
    0xa54ff53a5f1d36f1,
    0x510e527fade682d1,
    0x9b05688c2b3e6c1f,
    0x1f83d9abfb41bd6b,
    0x5be0cd19137e2179,
];

/// Hashes `start..end` as decimal strings in one padded SHA-512 block, incrementing digits in place.
fn scan(
    start: u64,
    end: u64,
    targets: &[[u64; 8]],
    found: &AtomicU64,
    cancel: &AtomicBool,
) -> Option<u64> {
    let mut block = [0u8; 128];
    let digits = start.to_string();
    let len = digits.len();
    block[..len].copy_from_slice(digits.as_bytes());
    block[len] = 0x80;
    block[120..].copy_from_slice(&((len as u64) * 8).to_be_bytes());
    let mut n = start;
    loop {
        let mut state = SHA512_IV;
        sha2::block_api::compress512(&mut state, std::slice::from_ref(&block));
        if targets.iter().any(|t| t[0] == state[0] && *t == state) {
            return Some(n);
        }
        n += 1;
        if n == end {
            return None;
        }
        if n & 0xffff == 0 && (found.load(Relaxed) != 0 || cancel.load(Relaxed)) {
            return None;
        }
        let digits = &mut block[..len];
        let mut i = len - 1;
        while digits[i] == b'9' {
            digits[i] = b'0';
            i -= 1;
        }
        digits[i] += 1;
    }
}

fn hashed_uuid(uuid: &str) -> String {
    let mut raw = sha1::Sha1::digest(uuid).to_vec();
    raw.extend_from_slice(&Sha256::digest(uuid));
    base64::engine::general_purpose::STANDARD.encode(raw)
}

fn pbkdf2_hex(password: &str, salt: &str) -> String {
    let mut out = [0u8; 128];
    pbkdf2::pbkdf2_hmac::<Sha256>(password.as_bytes(), salt.as_bytes(), 100_000, &mut out);
    out.iter().map(|b| format!("{b:02x}")).collect()
}

fn rev(s: &str) -> String {
    s.chars().rev().collect()
}

/// Database file name (78 hex chars).
pub fn db_name(user_id: u64, uuid: &str) -> String {
    let id = user_id.to_string();
    let s = [".", "F", &id, "A", "F", &rev(uuid), ".", "|"].join(".");
    pbkdf2_hex(&s, &rev(&hashed_uuid(uuid)))[28..28 + 78].to_owned()
}

/// SQLCipher passphrase (256 hex chars).
pub fn secure_key(user_id: u64, uuid: &str) -> String {
    let id = user_id.to_string();
    let hu = hashed_uuid(uuid);
    let s = ["A", &hu, "|", "F", &uuid[..5], "H", &id, "|", &uuid[7..]].join("F");
    pbkdf2_hex(&rev(&s), &uuid[uuid.len() * 3 / 10..])
}

/// Directory holding the database inside the app's `Data` container folder.
pub fn db_dir(data_dir: &Path) -> PathBuf {
    data_dir.join("Library/Application Support/com.kakao.KakaoTalkMac")
}

/// Checks that the database named after `acc` exists (stat only).
pub fn verify(data_dir: &Path, acc: &Account) -> Result<()> {
    match std::fs::metadata(db_dir(data_dir).join(db_name(acc.user_id, &acc.uuid))) {
        Ok(m) if m.is_file() => Ok(()),
        Ok(_) => Err(Error::DbNotFound),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Err(Error::DbNotFound),
        Err(e) => Err(e.into()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const UUID: &str = "0A1B2C3D-4E5F-6071-8293-A4B5C6D7E8F9";

    #[test]
    fn known_answers() {
        assert_eq!(
            hashed_uuid(UUID),
            "SVAXpfvzjBm0wEzIQwPUi60BRcHX0TU/vGRVK7sMkmEgxryvyuw/+cF3ZUApnC34vWE8RQ=="
        );
        assert_eq!(
            db_name(123456789, UUID),
            "b8dc6d312e37a32cb6c7d7ab64481da928435f284b77086428d0ba85d0e05772ce55bf7612f83e"
        );
        assert_eq!(
            secure_key(123456789, UUID),
            "8b939b1cae1e1b8a1f65f1597b1970cd3b63e14167ed454afe6d9535675c97ff6ce07f5551995510922e634cbe451d9ba19ae3c8db5a8d91d32ab4593d8274a5f291c9d5b3a057c78a8a21c91c52a6cbd8834c408a5dafe2964a5611d4fa6611f87b84d72b2ea7f41262ab4f4033bcd993f90a985e7f7e68d6972a0b73f36437"
        );
    }

    fn h(n: u64) -> [u8; 64] {
        Sha512::digest(n.to_string()).into()
    }

    #[test]
    fn search_finds_across_carries() {
        let cancel = AtomicBool::new(false);
        for n in [1, 9, 10, 99, 100, 1999, 2000, 99_999, 1_048_576, 1_048_577] {
            let d = n.to_string().len() as u32;
            let r = [(10u64.pow(d - 1), 10u64.pow(d))];
            assert_eq!(search(&r, &[h(0), h(n)], |_| {}, &cancel).unwrap(), n);
        }
    }

    #[test]
    fn search_reports_missing_and_progress() {
        let cancel = AtomicBool::new(false);
        let last = std::sync::Mutex::new(0f32);
        let r = search(
            &[(1000, 10_000)],
            &[h(5)],
            |p| *last.lock().unwrap() = p,
            &cancel,
        );
        assert!(matches!(r, Err(Error::UserIdNotFound)));
        assert_eq!(*last.lock().unwrap(), 1.0);
    }

    #[test]
    fn find_user_id_nine_digits_first() {
        let cancel = AtomicBool::new(false);
        assert_eq!(
            find_user_id(&[h(100_000_003)], |_| {}, &cancel).unwrap(),
            100_000_003
        );
    }

    #[test]
    fn find_user_id_cancel() {
        let cancel = AtomicBool::new(true);
        assert!(matches!(
            find_user_id(&[h(7)], |_| {}, &cancel),
            Err(Error::Cancelled)
        ));
    }

    #[test]
    fn account_hashes_from_plist() {
        let dir = std::env::temp_dir().join(format!("peek-acc-{}", std::process::id()));
        let prefs = dir.join("Library/Preferences");
        std::fs::create_dir_all(&prefs).unwrap();
        let hex = |b: [u8; 64]| b.iter().map(|x| format!("{x:02x}")).collect::<String>();
        let zero: [u8; 64] = Sha512::digest(b"0").into();
        let mut d = plist::Dictionary::new();
        d.insert(format!("{ACCOUNT_KEY}{}", hex(zero)), 1.into());
        d.insert(format!("{ACCOUNT_KEY}{}", hex(h(31337))), 2.into());
        d.insert(format!("SINCE:{}", hex(h(1))), 3.into());
        plist::Value::Dictionary(d)
            .to_file_binary(prefs.join("com.kakao.KakaoTalkMac.0123.plist"))
            .unwrap();
        assert_eq!(account_hashes(&dir).unwrap(), vec![h(31337)]);
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn debug_redacts() {
        let s = format!(
            "{:?}",
            Account {
                user_id: 987654321,
                uuid: UUID.into()
            }
        );
        assert!(!s.contains("987654321") && !s.contains("0A1B"));
    }
}
