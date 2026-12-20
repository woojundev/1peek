use std::path::Path;

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

#[derive(Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Appearance {
    System,
    Light,
    Dark,
}

/// Stored in the app data folder as `settings.json`; missing fields take their defaults.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Settings {
    pub launch_at_login: bool,
    pub appearance: Appearance,
    pub hide_business: bool,
    pub show_deleted_tab: bool,
    pub notify_silent: bool,
    pub notify_deleted: bool,
    pub notify_preview: bool,
    pub muted_rooms: Vec<String>,
    pub lock: bool,
    pub lock_after_minutes: u32,
    pub auto_load_photos: bool,
    /// Closing the window or ⌘Q only hides it (no Dock icon); watching and notifications go on.
    pub run_in_background: bool,
    /// Check every 6 hours, download in the background, install on quit.
    pub auto_update: bool,
}

impl Default for Settings {
    /// Windows starts at sign-in and keeps running in the tray: deleted messages are only caught
    /// while 1Peek runs (see `peek_core` Windows snapshot).
    fn default() -> Self {
        Settings {
            launch_at_login: cfg!(windows),
            appearance: Appearance::System,
            hide_business: true,
            show_deleted_tab: true,
            notify_silent: false,
            notify_deleted: false,
            notify_preview: true,
            muted_rooms: Vec::new(),
            lock: false,
            lock_after_minutes: 15,
            auto_load_photos: true,
            run_in_background: cfg!(windows),
            auto_update: true,
        }
    }
}

impl Settings {
    pub fn load(path: &Path) -> Settings {
        std::fs::read(path)
            .ok()
            .and_then(|b| serde_json::from_slice(&b).ok())
            .unwrap_or_default()
    }

    pub fn save(&self, path: &Path) -> Result<(), String> {
        let json = serde_json::to_vec_pretty(self).map_err(|e| e.to_string())?;
        std::fs::write(path, json).map_err(|e| e.to_string())
    }

    /// Applies a partial update; unknown keys and invalid values are rejected.
    pub fn patched(&self, patch: Map<String, Value>) -> Result<Settings, String> {
        let mut v = serde_json::to_value(self).map_err(|e| e.to_string())?;
        let obj = v.as_object_mut().ok_or("settings")?;
        for (k, val) in patch {
            match obj.get_mut(&k) {
                Some(slot) => *slot = val,
                None => return Err(format!("unknown setting: {k}")),
            }
        }
        let mut s: Settings = serde_json::from_value(v).map_err(|e| e.to_string())?;
        // Notifications only arrive while the app runs, so turning one on keeps it running.
        if (s.notify_silent && !self.notify_silent) || (s.notify_deleted && !self.notify_deleted) {
            s.run_in_background = true;
        }
        if ![1, 5, 15, 60].contains(&s.lock_after_minutes) {
            return Err("lockAfterMinutes must be 1, 5, 15 or 60".into());
        }
        Ok(s)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_and_tolerant_load() {
        let s: Settings = serde_json::from_str(r#"{"lock":true,"old":1}"#).unwrap();
        assert!(s.lock && s.hide_business && s.lock_after_minutes == 15);
        let kept: Settings = serde_json::from_str(r#"{"lockAfterMinutes":5}"#).unwrap();
        assert_eq!(kept.lock_after_minutes, 5);
        let json = serde_json::to_value(Settings::default()).unwrap();
        assert_eq!(json["appearance"], "system");
        assert_eq!(json["lockAfterMinutes"], 15);
        assert_eq!(json["mutedRooms"], serde_json::json!([]));
        assert_eq!(json["autoUpdate"], true);
    }

    #[test]
    fn patch() {
        let p = |v: Value| Settings::default().patched(v.as_object().unwrap().clone());
        let s = p(serde_json::json!({"hideBusiness": false, "mutedRooms": ["12"]})).unwrap();
        assert!(!s.hide_business && s.muted_rooms == ["12"]);
        assert!(p(serde_json::json!({"nope": 1})).is_err());
        assert!(p(serde_json::json!({"lockAfterMinutes": 7})).is_err());
        assert!(p(serde_json::json!({"appearance": "blue"})).is_err());
        assert_eq!(Settings::default().run_in_background, cfg!(windows));
        let off = |v: Value| {
            Settings {
                run_in_background: false,
                ..Settings::default()
            }
            .patched(v.as_object().unwrap().clone())
        };
        assert!(
            off(serde_json::json!({"notifyDeleted": true}))
                .unwrap()
                .run_in_background
        );
        // Turning background off later keeps notifications as they are.
        let on = off(serde_json::json!({"notifySilent": true})).unwrap();
        let off = on
            .patched(
                serde_json::json!({"runInBackground": false})
                    .as_object()
                    .unwrap()
                    .clone(),
            )
            .unwrap();
        assert!(off.notify_silent && !off.run_in_background);
    }
}
