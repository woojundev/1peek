//! Photo viewer commands: download to ~/Downloads, reveal in Finder, copy as an image.

use std::path::{Path, PathBuf};

use tauri::{AppHandle, Manager};
use tauri_plugin_clipboard_manager::ClipboardExt;

type Res<T> = Result<T, String>;
fn err(e: impl std::fmt::Display) -> String {
    e.to_string()
}

const MAX_BYTES: u64 = 64 << 20;

/// Only https photo CDN hosts are fetched.
fn allowed(url: &str) -> bool {
    let Some(rest) = url.strip_prefix("https://") else {
        return false;
    };
    let host = rest.split(['/', '?', '#']).next().unwrap_or("");
    !host.contains(['@', ':']) && host.ends_with(".kakaocdn.net")
}

/// Downloads the bytes and the content type.
fn fetch(url: &str) -> Res<(Vec<u8>, String)> {
    if !allowed(url) {
        return Err("url not allowed".into());
    }
    let mut res = ureq::get(url).call().map_err(err)?;
    let ct = res
        .headers()
        .get("content-type")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("")
        .to_owned();
    let bytes = res
        .body_mut()
        .with_config()
        .limit(MAX_BYTES)
        .read_to_vec()
        .map_err(err)?;
    Ok((bytes, ct))
}

/// File extension from the content type, else from the bytes.
fn extension(ct: &str, bytes: &[u8]) -> String {
    let sub = ct
        .split(';')
        .next()
        .unwrap_or("")
        .trim()
        .strip_prefix("image/");
    match sub {
        Some("jpeg" | "jpg" | "pjpeg") => "jpg".into(),
        Some(s) if !s.is_empty() && s.chars().all(|c| c.is_ascii_alphanumeric()) => s.into(),
        _ => image::guess_format(bytes)
            .ok()
            .and_then(|f| f.extensions_str().first())
            .map_or("jpg".into(), |e| (*e).into()),
    }
}

/// Local time as `YYYYMMDD-HHMMSS`.
#[cfg(windows)]
fn stamp() -> String {
    use windows_sys::Win32::System::SystemInformation::GetLocalTime;
    // SAFETY: fills the struct we pass.
    let t = unsafe {
        let mut t = std::mem::zeroed();
        GetLocalTime(&mut t);
        t
    };
    format!(
        "{:04}{:02}{:02}-{:02}{:02}{:02}",
        t.wYear, t.wMonth, t.wDay, t.wHour, t.wMinute, t.wSecond
    )
}

/// Local time as `YYYYMMDD-HHMMSS`.
#[cfg(not(windows))]
fn stamp() -> String {
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs() as libc::time_t)
        .unwrap_or(0);
    // SAFETY: localtime_r only writes into the zeroed `tm` we pass.
    let tm = unsafe {
        let mut tm: libc::tm = std::mem::zeroed();
        libc::localtime_r(&now, &mut tm);
        tm
    };
    format!(
        "{:04}{:02}{:02}-{:02}{:02}{:02}",
        tm.tm_year + 1900,
        tm.tm_mon + 1,
        tm.tm_mday,
        tm.tm_hour,
        tm.tm_min,
        tm.tm_sec
    )
}

/// Writes `bytes` to `dir/<base>.<ext>`, or `<base>-2.<ext>`, `-3`… if taken.
fn write_new(dir: &Path, base: &str, ext: &str, bytes: &[u8]) -> Res<PathBuf> {
    use std::io::Write;
    for n in 1.. {
        let name = if n == 1 {
            format!("{base}.{ext}")
        } else {
            format!("{base}-{n}.{ext}")
        };
        let path = dir.join(name);
        match std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&path)
        {
            Ok(mut f) => return f.write_all(bytes).map(|_| path).map_err(err),
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(e) => return Err(err(e)),
        }
    }
    unreachable!()
}

async fn blocking<T: Send + 'static>(f: impl FnOnce() -> Res<T> + Send + 'static) -> Res<T> {
    tauri::async_runtime::spawn_blocking(f).await.map_err(err)?
}

/// Saves the original to the Downloads folder as `1Peek-YYYYMMDD-HHMMSS.<ext>` and returns the path.
#[tauri::command]
pub async fn save_image(app: AppHandle, url: String) -> Res<String> {
    let dir = app.path().download_dir().map_err(err)?;
    blocking(move || {
        let (bytes, ct) = fetch(&url)?;
        let ext = extension(&ct, &bytes);
        let path = write_new(&dir, &format!("1Peek-{}", stamp()), &ext, &bytes)?;
        Ok(path.to_string_lossy().into_owned())
    })
    .await
}

/// Shows the file selected in Finder (Explorer on Windows).
#[tauri::command]
pub fn reveal_path(path: String) -> Res<()> {
    tauri_plugin_opener::reveal_item_in_dir(path).map_err(err)
}

/// Puts the image itself (decoded RGBA) on the clipboard.
#[tauri::command]
pub async fn copy_image(app: AppHandle, url: String) -> Res<()> {
    blocking(move || {
        let (bytes, _) = fetch(&url)?;
        let img = image::load_from_memory(&bytes).map_err(err)?.into_rgba8();
        let (w, h) = img.dimensions();
        let img = tauri::image::Image::new_owned(img.into_raw(), w, h);
        app.clipboard().write_image(&img).map_err(err)
    })
    .await
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_cdn_https() {
        assert!(allowed("https://talk.kakaocdn.net/dn/a/b.jpg?x=1"));
        assert!(!allowed("http://talk.kakaocdn.net/a.jpg"));
        assert!(!allowed("https://kakaocdn.net.evil.com/a.jpg"));
        assert!(!allowed("https://evil.com/.kakaocdn.net"));
        assert!(!allowed("https://user@x.kakaocdn.net/a"));
        assert!(!allowed("https://x.kakaocdn.net:444/a"));
        assert!(!allowed("file:///etc/passwd"));
    }

    #[test]
    fn extensions_and_names() {
        assert_eq!(extension("image/jpeg", b""), "jpg");
        assert_eq!(extension("image/png; charset=x", b""), "png");
        assert_eq!(extension("application/octet-stream", b"GIF89a...."), "gif");
        assert_eq!(extension("", b"??"), "jpg");
        let dir = std::env::temp_dir().join(format!("peek-save-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let a = write_new(&dir, "1Peek-x", "jpg", b"1").unwrap();
        let b = write_new(&dir, "1Peek-x", "jpg", b"2").unwrap();
        let c = write_new(&dir, "1Peek-x", "jpg", b"3").unwrap();
        assert!(
            a.ends_with("1Peek-x.jpg")
                && b.ends_with("1Peek-x-2.jpg")
                && c.ends_with("1Peek-x-3.jpg")
        );
        std::fs::remove_dir_all(&dir).unwrap();
        assert_eq!(stamp().len(), 15);
    }

    /// Real download; run on the Mac with `PEEK_TEST_IMAGE_URL=<cdn url> cargo test -- --ignored`.
    #[test]
    #[ignore]
    fn fetch_real() {
        let url = std::env::var("PEEK_TEST_IMAGE_URL").unwrap();
        let (bytes, ct) = fetch(&url).unwrap();
        let img = image::load_from_memory(&bytes).unwrap();
        println!(
            "ok: {} bytes, {ct}, ext {}, {}x{}",
            bytes.len(),
            extension(&ct, &bytes),
            img.width(),
            img.height()
        );
    }
}
