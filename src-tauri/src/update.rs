//! Updates: check → download in the background (kept in memory) → install when the app really quits.

use serde::Serialize;
use tauri::async_runtime::Mutex;
use tauri::{AppHandle, Emitter, Manager};
use tauri_plugin_updater::{Update, UpdaterExt};

#[derive(Clone, Copy, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Phase {
    #[default]
    Idle,
    Checking,
    Downloading,
    Ready,
    None,
    Error,
}

/// Payload of the `update-state` event.
#[derive(Clone, Default, Serialize)]
pub struct Status {
    pub state: Phase,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub version: Option<String>,
}

#[derive(Default)]
pub struct Updates {
    /// Locked for a whole check, so a second check waits for the first and then finds the download.
    pending: Mutex<Option<(Update, Vec<u8>)>>,
    status: std::sync::Mutex<Status>,
}

fn set(app: &AppHandle, state: Phase, version: Option<String>) -> Status {
    let s = Status { state, version };
    *app.state::<Updates>().status.lock().unwrap() = s.clone();
    let _ = app.emit("update-state", &s);
    s
}

pub fn status(app: &AppHandle) -> Status {
    app.state::<Updates>().status.lock().unwrap().clone()
}

/// Checks for a newer version and downloads it; returns where it ended.
pub async fn check(app: &AppHandle) -> Status {
    let st = app.state::<Updates>();
    let mut pending = st.pending.lock().await;
    if let Some((u, _)) = pending.as_ref() {
        return set(app, Phase::Ready, Some(u.version.clone()));
    }
    set(app, Phase::Checking, None);
    let found = async {
        let Some(u) = app.updater()?.check().await? else {
            return Ok(None);
        };
        set(app, Phase::Downloading, Some(u.version.clone()));
        let bytes = u.download(|_, _| {}, || {}).await?;
        Ok::<_, tauri_plugin_updater::Error>(Some((u, bytes)))
    }
    .await;
    match found {
        Ok(Some(p)) => {
            let v = p.0.version.clone();
            *pending = Some(p);
            set(app, Phase::Ready, Some(v))
        }
        Ok(None) => set(app, Phase::None, None),
        Err(e) => {
            eprintln!("update: {e}");
            set(app, Phase::Error, None)
        }
    }
}

/// Replaces the app bundle with the downloaded update, if there is one (on every real quit).
pub fn install_pending(app: &AppHandle) {
    let st = app.state::<Updates>();
    let Ok(mut p) = st.pending.try_lock() else {
        return;
    };
    if let Some((u, bytes)) = p.take()
        && let Err(e) = u.install(bytes)
    {
        eprintln!("update install: {e}");
    }
}
