mod alerts;
mod auth;
mod away;
mod kakao;
mod photos;
mod settings;
mod update;

use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant, SystemTime};

use kakao::Account;
use peek_core::{Message, Room, SearchHit, Snapshot};
use serde::Serialize;
use serde_json::{Map, Value};
use settings::Settings;
#[cfg(target_os = "macos")]
use tauri::menu::MenuItemKind;
#[cfg(any(target_os = "macos", windows))]
use tauri::menu::{Menu, MenuItem, PredefinedMenuItem};
use tauri::{AppHandle, Emitter, Manager, State, WebviewUrl, WebviewWindowBuilder, WindowEvent};
use tauri_plugin_autostart::ManagerExt as _;
use tauri_plugin_dialog::DialogExt;
use tauri_plugin_notification::NotificationExt;

struct AppState {
    data_dir: PathBuf,
    /// Our own file remembering the account (see `kakao::store`).
    account_file: PathBuf,
    tmp_dir: PathBuf,
    account: Mutex<Option<Account>>,
    snapshot: Mutex<Option<Snapshot>>,
    /// Source files' state when the last snapshot was attempted.
    loaded: Mutex<Option<Stamp>>,
    finding: AtomicBool,
    watching: AtomicBool,
    settings_file: PathBuf,
    settings: Mutex<Settings>,
    /// The webview's network cache (holds the loaded photos).
    web_cache: PathBuf,
    locked: AtomicBool,
    /// Last snapshot's state for notifications; `None` until the next snapshot sets it.
    baseline: Mutex<Option<alerts::Baseline>>,
}

type Res<T> = Result<T, String>;
fn err(e: impl std::fmt::Display) -> String {
    e.to_string()
}

/// Error codes understood by the onboarding screen.
fn code(e: &peek_core::Error) -> String {
    use peek_core::Error::*;
    match e {
        NoAccount | UserIdNotFound => "notLoggedIn".into(),
        KakaoNotRunning => "kakaoNotRunning".into(),
        Io(_) | DbNotFound => "wrongFolder".into(),
        _ => format!("unsupported:{}", kakao::version()),
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct SetupState {
    step: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    error: Option<String>,
}

/// `noKakao` (not installed) or `kakaoNeverRun` (no data folder yet, stat only); `None` otherwise.
fn kakao_missing(st: &AppState) -> Option<&'static str> {
    if !kakao::installed() {
        return Some("noKakao");
    }
    kakao::never_run(&st.data_dir).then_some("kakaoNeverRun")
}

type Stamp = Vec<Option<(u64, SystemTime)>>;

/// Size and mtime of the account's databases and WALs (stat only, never opened).
fn source_stamp(data_dir: &Path, acc: &Account) -> Stamp {
    let stat = |p: &Path| {
        let m = std::fs::metadata(p).ok()?;
        Some((m.len(), m.modified().ok()?))
    };
    kakao::sources(data_dir, acc)
        .iter()
        .map(|p| stat(p))
        .collect()
}

/// Opens a fresh snapshot for the current account and replaces the old one.
fn reopen(st: &AppState) -> Res<()> {
    let acc = st.account.lock().unwrap();
    let acc = acc.as_ref().ok_or("no account")?;
    // Taken before cloning: the copy holds at least this state.
    *st.loaded.lock().unwrap() = Some(source_stamp(&st.data_dir, acc));
    // Each snapshot gets its own folder so dropping the old one never touches the new copy.
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_err(err)?
        .as_nanos();
    let dir = st.tmp_dir.join(nanos.to_string());
    std::fs::create_dir_all(&dir).map_err(err)?;
    let keep = st.account_file.with_file_name("originals");
    let mut snap = kakao::open(&st.data_dir, acc, &dir, &keep).map_err(|e| code(&e))?;
    snap.set_hide_business(st.settings.lock().unwrap().hide_business);
    let old = st.snapshot.lock().unwrap().replace(snap);
    drop(old);
    for e in std::fs::read_dir(&st.tmp_dir).map_err(err)?.flatten() {
        if e.path() != dir {
            let _ = std::fs::remove_dir_all(e.path());
        }
    }
    Ok(())
}

fn with_snap<T>(st: &AppState, f: impl FnOnce(&Snapshot) -> peek_core::Result<T>) -> Res<T> {
    if st.locked.load(Ordering::SeqCst) {
        return Err("locked".into());
    }
    let g = st.snapshot.lock().unwrap();
    f(g.as_ref().ok_or("not ready")?).map_err(err)
}

/// Reopens the snapshot when the database or its WAL changes. File events miss writes to the
/// open WAL, so this polls their size and mtime instead.
fn start_watch(app: &AppHandle) {
    let st = app.state::<AppState>();
    if st.watching.swap(true, Ordering::SeqCst) {
        return;
    }
    let app = app.clone();
    std::thread::spawn(move || {
        let st = app.state::<AppState>();
        let (mut prev, mut since) = (None, Instant::now());
        loop {
            std::thread::sleep(Duration::from_millis(200));
            let cur = st
                .account
                .lock()
                .unwrap()
                .as_ref()
                .map(|a| source_stamp(&st.data_dir, a));
            if cur == *st.loaded.lock().unwrap() {
                since = Instant::now();
            } else if cur == prev || since.elapsed() >= Duration::from_secs(2) {
                // Quiet for a tick (or changing for 2 s): one reload per burst of writes.
                // A failed attempt is retried only after the files change again.
                if reload(&app).is_ok() {
                    let _ = app.emit("db-changed", ());
                }
                since = Instant::now();
            }
            prev = cur;
        }
    });
}

fn ready(app: &AppHandle, acc: Account) -> Res<()> {
    let st = app.state::<AppState>();
    *st.account.lock().unwrap() = Some(acc);
    reload(app)?;
    start_watch(app);
    Ok(())
}

#[tauri::command]
fn setup_state(app: AppHandle) -> SetupState {
    let st = app.state::<AppState>();
    let s = |step| SetupState { step, error: None };
    if st.snapshot.lock().unwrap().is_some() {
        return s("ready");
    }
    if !kakao::can_read(&st.data_dir) {
        return s(kakao_missing(&st).unwrap_or("needFolder"));
    }
    let Some(acc) = kakao::stored(&st.data_dir, &st.account_file) else {
        return s("needAccount");
    };
    match ready(&app, acc) {
        Ok(()) => s("ready"),
        Err(e) => SetupState {
            step: "unsupported",
            error: Some(e),
        },
    }
}

#[tauri::command]
/// `Err("noKakao" | "kakaoNeverRun")` without opening the panel when there is no folder to pick.
async fn pick_folder(app: AppHandle) -> Res<bool> {
    let st = app.state::<AppState>();
    if let Some(missing) = kakao_missing(&st) {
        return Err(missing.into());
    }
    let start = st.data_dir.parent().map(PathBuf::from).unwrap_or_default();
    let picked = app
        .dialog()
        .file()
        .set_directory(start)
        .blocking_pick_folder();
    Ok(picked.is_some() && kakao::can_read(&st.data_dir))
}

/// Opens KakaoTalk, or where to get it when it isn't installed.
#[tauri::command]
fn open_kakao() -> Res<()> {
    kakao::open_app()
        .then_some(())
        .ok_or_else(|| "open failed".into())
}

#[derive(Clone, Serialize)]
struct Progress {
    ratio: f32,
}
#[derive(Clone, Serialize)]
struct Done {
    ok: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    error: Option<String>,
}

#[tauri::command]
fn find_account(app: AppHandle) {
    let st = app.state::<AppState>();
    if st.finding.swap(true, Ordering::SeqCst) {
        return;
    }
    std::thread::spawn(move || {
        let run = || -> Res<()> {
            let st = app.state::<AppState>();
            let cancel = AtomicBool::new(false);
            let last = Mutex::new(0f32);
            let acc = kakao::find(
                &st.data_dir,
                |r| {
                    let mut l = last.lock().unwrap();
                    if r - *l >= 0.01 || r >= 1.0 {
                        *l = r;
                        let _ = app.emit("account-progress", Progress { ratio: r });
                    }
                },
                &cancel,
            )
            .map_err(|e| code(&e))?;
            kakao::store(&st.account_file, &acc).map_err(err)?;
            ready(&app, acc)
        };
        let r = run();
        app.state::<AppState>()
            .finding
            .store(false, Ordering::SeqCst);
        let _ = app.emit(
            "account-done",
            Done {
                ok: r.is_ok(),
                error: r.err(),
            },
        );
    });
}

/// Re-copies the database now (the user pressed refresh).
#[tauri::command]
fn refresh(app: AppHandle) -> Res<()> {
    reload(&app)?;
    let _ = app.emit("db-changed", ());
    Ok(())
}

#[tauri::command]
fn rooms(st: State<AppState>) -> Res<Vec<Room>> {
    with_snap(&st, |s| s.rooms())
}

#[tauri::command]
fn messages(
    st: State<AppState>,
    chat_id: String,
    before_log_id: Option<String>,
    limit: Option<u32>,
) -> Res<Vec<Message>> {
    let chat_id: i64 = chat_id.parse().map_err(err)?;
    let before = before_log_id
        .map(|b| b.parse::<i64>())
        .transpose()
        .map_err(err)?;
    let limit = limit.unwrap_or(80).min(2000);
    with_snap(&st, |s| s.messages(chat_id, before, limit))
}

#[tauri::command]
fn messages_around(st: State<AppState>, chat_id: String, log_id: String) -> Res<Vec<Message>> {
    let chat_id: i64 = chat_id.parse().map_err(err)?;
    let log_id: i64 = log_id.parse().map_err(err)?;
    with_snap(&st, |s| s.messages_around(chat_id, log_id, 80))
}

#[tauri::command]
fn deleted(st: State<AppState>) -> Res<Vec<SearchHit>> {
    with_snap(&st, |s| s.deleted(2000))
}

#[tauri::command]
fn search(st: State<AppState>, query: String) -> Res<Vec<SearchHit>> {
    with_snap(&st, |s| s.search(&query, 200))
}

/// Opens a fresh snapshot and sends notifications for what changed since the last one.
fn reload(app: &AppHandle) -> Res<()> {
    reopen(&app.state::<AppState>())?;
    check_alerts(app);
    Ok(())
}

fn unix_now() -> i64 {
    SystemTime::now()
        .duration_since(SystemTime::UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0)
}

fn check_alerts(app: &AppHandle) {
    maybe_lock(app);
    let st = app.state::<AppState>();
    let s = st.settings.lock().unwrap().clone();
    let mut base = st.baseline.lock().unwrap();
    if !s.notify_silent && !s.notify_deleted {
        *base = None;
        return;
    }
    let locked = st.locked.load(Ordering::SeqCst);
    let found = {
        let g = st.snapshot.lock().unwrap();
        let Some(snap) = g.as_ref() else { return };
        alerts::scan(snap, base.as_ref(), &s, locked, unix_now())
    };
    let Ok((next, list)) = found else { return };
    *base = Some(next);
    for a in list {
        let _ = app
            .notification()
            .builder()
            .title(a.title)
            .body(a.body)
            .extra("chatId", a.chat_id.to_string())
            .show();
    }
}

fn show_main(app: &AppHandle) {
    #[cfg(target_os = "macos")]
    let _ = app.set_activation_policy(tauri::ActivationPolicy::Regular);
    if let Some(w) = app.get_webview_window("main") {
        let _ = w.unminimize();
        let _ = w.show();
        let _ = w.set_focus();
    }
}

/// Closing the window or ⌘Q: quits, or with `runInBackground` hides the window
/// (⌘Q also leaves the Dock; closing keeps the Dock icon like other Mac apps).
fn close_or_hide(app: &AppHandle, leave_dock: bool) {
    if !app
        .state::<AppState>()
        .settings
        .lock()
        .unwrap()
        .run_in_background
    {
        return app.exit(0);
    }
    if let Some(w) = app.get_webview_window("main") {
        let _ = w.hide();
    }
    #[cfg(windows)]
    tray_hint(app);
    if !leave_dock {
        return;
    }
    if let Some(w) = app.get_webview_window("settings") {
        let _ = w.close();
    }
    #[cfg(target_os = "macos")]
    let _ = app.set_activation_policy(tauri::ActivationPolicy::Accessory);
}

fn lock_now(app: &AppHandle) {
    if !app.state::<AppState>().locked.swap(true, Ordering::SeqCst) {
        let _ = app.emit("locked", ());
        if let Some(w) = app.get_webview_window("settings") {
            let _ = w.close();
        }
    }
}

fn lock_on(app: &AppHandle) -> bool {
    app.state::<AppState>().settings.lock().unwrap().lock
}

/// Locks when the lock is on and the Mac has had no input for `lockAfterMinutes`.
fn maybe_lock(app: &AppHandle) {
    let minutes = app
        .state::<AppState>()
        .settings
        .lock()
        .unwrap()
        .lock_after_minutes;
    if lock_on(app) && away::idle_seconds() >= f64::from(minutes) * 60.0 {
        lock_now(app);
    }
}

#[tauri::command]
fn get_settings(st: State<AppState>) -> Settings {
    st.settings.lock().unwrap().clone()
}

#[tauri::command]
async fn set_settings(app: AppHandle, patch: Map<String, Value>) -> Res<Settings> {
    let st = app.state::<AppState>();
    if st.locked.load(Ordering::SeqCst) {
        return Err("locked".into());
    }
    let (old, new) = {
        let mut cur = st.settings.lock().unwrap();
        let new = cur.patched(patch)?;
        if new.launch_at_login != cur.launch_at_login {
            let auto = app.autolaunch();
            if new.launch_at_login {
                auto.enable()
            } else {
                auto.disable()
            }
            .map_err(err)?;
        }
        new.save(&st.settings_file)?;
        (std::mem::replace(&mut *cur, new.clone()), new)
    };
    let _ = app.emit("settings-changed", &new);
    let business = new.hide_business != old.hide_business;
    if business && let Some(s) = st.snapshot.lock().unwrap().as_mut() {
        s.set_hide_business(new.hide_business);
    }
    if business
        || new.notify_silent != old.notify_silent
        || new.notify_deleted != old.notify_deleted
    {
        // Start over so rooms that just became visible are not announced.
        *st.baseline.lock().unwrap() = None;
        check_alerts(&app);
    }
    if business {
        let _ = app.emit("db-changed", ());
    }
    if new.auto_update && !old.auto_update {
        let app = app.clone();
        tauri::async_runtime::spawn(async move { update::check(&app).await });
    }
    Ok(new)
}

#[tauri::command]
async fn open_settings(app: AppHandle) -> Res<()> {
    if let Some(w) = app.get_webview_window("settings") {
        let _ = w.unminimize();
        let _ = w.show();
        return w.set_focus().map_err(err);
    }
    let b = WebviewWindowBuilder::new(&app, "settings", WebviewUrl::App("settings".into()))
        .title("설정")
        .inner_size(640.0, 460.0)
        .resizable(false)
        .maximizable(false)
        .minimizable(false);
    #[cfg(target_os = "macos")]
    let b = b
        .title_bar_style(tauri::TitleBarStyle::Overlay)
        .hidden_title(true)
        // Button centre = y − 2 = 16, the 32 px title line's centre.
        .traffic_light_position(tauri::LogicalPosition::new(14.0, 18.0));
    // Windows: our own title band and buttons (`WindowControls.svelte`), like the main window.
    #[cfg(windows)]
    let b = b.decorations(false).shadow(true);
    b.build().map(|_| ()).map_err(err)
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct AppInfo {
    kakao_version: String,
    account_connected: bool,
    data_folder: String,
    app_version: String,
    photo_cache_bytes: u64,
    update: update::Status,
}

fn dir_size(p: &Path) -> u64 {
    let Ok(rd) = std::fs::read_dir(p) else {
        return 0;
    };
    rd.flatten()
        .map(|e| match e.file_type() {
            Ok(t) if t.is_dir() => dir_size(&e.path()),
            Ok(_) => e.metadata().map(|m| m.len()).unwrap_or(0),
            Err(_) => 0,
        })
        .sum()
}

#[tauri::command]
async fn app_info(app: AppHandle) -> AppInfo {
    let st = app.state::<AppState>();
    AppInfo {
        kakao_version: kakao::version(),
        account_connected: st.snapshot.lock().unwrap().is_some(),
        data_folder: st.data_dir.to_string_lossy().into_owned(),
        app_version: app.package_info().version.to_string(),
        photo_cache_bytes: dir_size(&st.web_cache),
        update: update::status(&app),
    }
}

/// Manual check (settings, onboarding): downloads a newer version and returns the final state.
#[tauri::command]
async fn check_update(app: AppHandle) -> update::Status {
    update::check(&app).await
}

/// Restarts into the downloaded update (installed on the way out, see `RunEvent::Exit`).
#[tauri::command]
fn install_update(app: AppHandle) -> Res<()> {
    if update::status(&app).state != update::Phase::Ready {
        return Err("no update".into());
    }
    app.request_restart();
    Ok(())
}

/// Clears every webview's browsing data, including its HTTP cache of photos.
#[tauri::command]
fn clear_photo_cache(app: AppHandle) -> Res<()> {
    for w in app.webview_windows().values() {
        w.clear_all_browsing_data().map_err(err)?;
    }
    Ok(())
}

#[tauri::command]
async fn unlock(app: AppHandle) -> Res<bool> {
    let st = app.state::<AppState>();
    if !st.locked.load(Ordering::SeqCst) {
        return Ok(true);
    }
    let handle = app.clone();
    let ok = tauri::async_runtime::spawn_blocking(move || auth::authenticate(&handle))
        .await
        .map_err(err)?;
    if ok {
        st.locked.store(false, Ordering::SeqCst);
    }
    Ok(ok)
}

#[tauri::command]
fn lock_state(app: AppHandle) -> bool {
    maybe_lock(&app);
    app.state::<AppState>().locked.load(Ordering::SeqCst)
}

/// Settings window button: quits even in background mode.
#[tauri::command]
fn quit(app: AppHandle) {
    app.exit(0);
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct OpenRoom {
    chat_id: String,
}

/// The Mac app menu: Settings, and Quit that only hides in background mode.
#[cfg(target_os = "macos")]
fn app_menu(app: &AppHandle) -> tauri::Result<Menu<tauri::Wry>> {
    let menu = Menu::default(app)?;
    if let Some(MenuItemKind::Submenu(about)) = menu.items()?.into_iter().next() {
        about.insert(&PredefinedMenuItem::separator(app)?, 1)?;
        let item = MenuItem::with_id(app, "settings", "설정…", true, Some("CmdOrCtrl+,"))?;
        about.insert(&item, 2)?;
        // The system Quit can't be stopped, so ⌘Q is ours (it only hides in background mode).
        let last = about.items()?.len().saturating_sub(1);
        if let Some(MenuItemKind::Predefined(_)) = about.items()?.get(last) {
            about.remove_at(last)?;
        }
        let quit = "1Peek 종료";
        about.append(&MenuItem::with_id(
            app,
            "quit",
            quit,
            true,
            Some("CmdOrCtrl+Q"),
        )?)?;
        let all = MenuItem::with_id(
            app,
            "quit-all",
            "1Peek 완전히 종료",
            true,
            Some("Alt+CmdOrCtrl+Q"),
        )?;
        about.append(&all)?;
    }
    Ok(menu)
}

/// The first time the window is closed into the tray, says where 1Peek went (once, ever).
#[cfg(windows)]
fn tray_hint(app: &AppHandle) {
    let Ok(dir) = app.path().app_data_dir() else {
        return;
    };
    let mark = dir.join("tray-hint");
    if mark.exists() || std::fs::write(&mark, b"").is_err() {
        return;
    }
    let _ = app
        .notification()
        .builder()
        .title("1Peek이 백그라운드에서 실행 중이에요")
        .body("새 메시지와 삭제된 메시지를 계속 기록해요. 작업 표시줄 오른쪽 아래 트레이 아이콘에서 다시 열 수 있어요.")
        .show();
}

/// Windows has no app menu: the tray icon opens the window, and its menu has Settings and Quit.
#[cfg(windows)]
fn tray(app: &AppHandle) -> tauri::Result<()> {
    use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
    let menu = Menu::with_items(
        app,
        &[
            &MenuItem::with_id(app, "settings", "설정…", true, None::<&str>)?,
            &PredefinedMenuItem::separator(app)?,
            &MenuItem::with_id(app, "quit-all", "1Peek 완전히 종료", true, None::<&str>)?,
        ],
    )?;
    let mut b = TrayIconBuilder::with_id("main")
        .tooltip("1Peek")
        .menu(&menu)
        .show_menu_on_left_click(false)
        .on_tray_icon_event(|tray, e| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = e
            {
                show_main(tray.app_handle());
            }
        });
    if let Some(icon) = app.default_window_icon() {
        b = b.icon(icon.clone());
    }
    b.build(app).map(|_| ())
}

/// Windows: the sign-in launch starts in the tray (`--hidden`); the Mac opens the window.
fn autostart<R: tauri::Runtime>() -> tauri::plugin::TauriPlugin<R> {
    let b = tauri_plugin_autostart::Builder::new();
    #[cfg(windows)]
    let b = b.args([HIDDEN]);
    b.build()
}

#[cfg(windows)]
const HIDDEN: &str = "--hidden";

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let builder = tauri::Builder::default()
        // A second launch focuses this one instead of starting another.
        .plugin(tauri_plugin_single_instance::init(|app, _, _| {
            show_main(app)
        }))
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_clipboard_manager::init())
        .plugin(tauri_plugin_notification::init())
        .plugin(autostart())
        .plugin(tauri_plugin_updater::Builder::new().build());
    #[cfg(target_os = "macos")]
    let builder = builder.menu(app_menu);
    builder
        .on_menu_event(|app, e| match e.id().as_ref() {
            "settings" => {
                let app = app.clone();
                tauri::async_runtime::spawn(async move { open_settings(app).await });
            }
            "quit" => close_or_hide(app, true),
            "quit-all" => app.exit(0),
            _ => {}
        })
        .on_window_event(|window, e| match e {
            WindowEvent::CloseRequested { api, .. } if window.label() == "main" => {
                api.prevent_close();
                close_or_hide(window.app_handle(), false);
            }
            _ => {}
        })
        .setup(|app| {
            let cache = app.path().app_cache_dir()?;
            let tmp_dir = cache.join("snapshot");
            let data = app.path().app_data_dir()?;
            std::fs::create_dir_all(&data)?;
            let _ = std::fs::remove_dir_all(&tmp_dir);
            std::fs::create_dir_all(&tmp_dir)?;
            let settings_file = data.join("settings.json");
            // First run on Windows: the default sign-in launch is registered right away.
            #[cfg(windows)]
            if !settings_file.exists() {
                let s = Settings::default();
                if s.launch_at_login {
                    let _ = app.autolaunch().enable();
                }
                let _ = s.save(&settings_file);
            }
            let settings = Settings::load(&settings_file);
            // The main window starts hidden on Windows (tauri.windows.conf.json); show it unless
            // this is the sign-in launch.
            #[cfg(windows)]
            if !std::env::args().any(|a| a == HIDDEN)
                && let Some(w) = app.get_webview_window("main")
            {
                w.show()?;
                w.set_focus()?;
            }
            app.manage(AppState {
                data_dir: kakao::data_dir(),
                account_file: data.join("account"),
                tmp_dir,
                account: Mutex::new(None),
                snapshot: Mutex::new(None),
                loaded: Mutex::new(None),
                finding: AtomicBool::new(false),
                watching: AtomicBool::new(false),
                settings_file,
                locked: AtomicBool::new(settings.lock),
                settings: Mutex::new(settings),
                // The webview's own data folder (holds its HTTP cache of photos).
                #[cfg(not(windows))]
                web_cache: cache.join("WebKit"),
                #[cfg(windows)]
                web_cache: app.path().app_local_data_dir()?.join("EBWebView"),
                baseline: Mutex::new(None),
            });
            app.manage(update::Updates::default());
            let handle = app.handle().clone();
            app.notification().on_action(move |p| {
                let chat_id = p
                    .notification()
                    .and_then(|n| n.extra().get("chatId"))
                    .and_then(|v| v.as_str());
                if let (Some(chat_id), "tap") = (chat_id, p.action_id()) {
                    show_main(&handle);
                    let chat_id = chat_id.to_owned();
                    let _ = handle.emit_to("main", "open-room", OpenRoom { chat_id });
                }
            })?;
            #[cfg(windows)]
            tray(app.handle())?;
            // Locks right away when the screen locks, the computer sleeps or the screensaver starts…
            let handle = app.handle().clone();
            away::on_leave(move || {
                if lock_on(&handle) {
                    lock_now(&handle);
                }
            });
            // … and once the Mac has had no input for the away time.
            let handle = app.handle().clone();
            std::thread::spawn(move || {
                loop {
                    std::thread::sleep(Duration::from_secs(15));
                    maybe_lock(&handle);
                }
            });
            // Automatic updates: 10 s after launch, then every 6 hours.
            let handle = app.handle().clone();
            std::thread::spawn(move || {
                std::thread::sleep(Duration::from_secs(10));
                loop {
                    let on = handle
                        .state::<AppState>()
                        .settings
                        .lock()
                        .unwrap()
                        .auto_update;
                    if on {
                        tauri::async_runtime::block_on(update::check(&handle));
                    }
                    std::thread::sleep(Duration::from_secs(6 * 3600));
                }
            });
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            setup_state,
            pick_folder,
            open_kakao,
            find_account,
            refresh,
            rooms,
            messages,
            messages_around,
            deleted,
            search,
            get_settings,
            set_settings,
            open_settings,
            app_info,
            clear_photo_cache,
            unlock,
            lock_state,
            photos::save_image,
            photos::reveal_path,
            photos::copy_image,
            check_update,
            install_update,
            quit
        ])
        .build(tauri::generate_context!())
        .expect("error while building 1Peek")
        .run(|app, ev| match ev {
            #[cfg(target_os = "macos")]
            tauri::RunEvent::Reopen { .. } => show_main(app),
            tauri::RunEvent::Exit => {
                // Drop the snapshot so its copies are deleted.
                app.state::<AppState>().snapshot.lock().unwrap().take();
                update::install_pending(app);
            }
            _ => {}
        });
}
