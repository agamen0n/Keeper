use std::path::{Path, PathBuf};

use rusqlite::Connection;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::OnceLock;

use egui::Context;
use windows::core::w;
use windows::Win32::Foundation::{CloseHandle, GetLastError, BOOL, ERROR_ALREADY_EXISTS, HWND};
use windows::Win32::Graphics::Dwm::{DwmSetWindowAttribute, DWMWA_USE_IMMERSIVE_DARK_MODE};
use windows::Win32::System::Threading::{
    CreateEventW, CreateMutexW, OpenEventW, SetEvent, WaitForSingleObject, EVENT_MODIFY_STATE,
    INFINITE,
};
use windows::Win32::UI::Input::KeyboardAndMouse::{
    RegisterHotKey, MOD_ALT, MOD_CONTROL, MOD_NOREPEAT,
};
use windows::Win32::UI::WindowsAndMessaging::{
    GetMessageW, IsWindowVisible, MSG, SW_SHOW, SetForegroundWindow, ShowWindow, WM_HOTKEY,
};

static SHOW_REQUEST: AtomicBool = AtomicBool::new(false);
static TOGGLE_REQUEST: AtomicBool = AtomicBool::new(false);
static CONTEXT: OnceLock<Context> = OnceLock::new();
static HWND_STORE: OnceLock<isize> = OnceLock::new();

pub fn register_ctx(ctx: Context) {
    let _ = CONTEXT.set(ctx);
}

pub fn register_hwnd(hwnd: isize) {
    let _ = HWND_STORE.set(hwnd);
}

pub fn show_window_now() {
    if let Some(&hwnd) = HWND_STORE.get() {
        unsafe {
            let h = HWND(hwnd as *mut core::ffi::c_void);
            let _ = ShowWindow(h, SW_SHOW);
            let _ = SetForegroundWindow(h);
        }
    }
    SHOW_REQUEST.store(true, Ordering::SeqCst);
    notify_ctx();
}

pub fn notify_ctx() {
    if let Some(ctx) = CONTEXT.get() {
        ctx.request_repaint();
    }
}

pub fn take_show_request() -> bool {
    SHOW_REQUEST.swap(false, Ordering::SeqCst)
}

pub fn take_toggle_request() -> bool {
    TOGGLE_REQUEST.swap(false, Ordering::SeqCst)
}

/// Returns true when this process owns the single-instance lock.
/// When another instance is already running, it asks it to show and returns false.
pub fn acquire_single_instance() -> bool {
    unsafe {
        match CreateMutexW(None, BOOL::from(true), w!("Local\\KeeperAppMutexV1")) {
            Ok(handle) => {
                if GetLastError() == ERROR_ALREADY_EXISTS {
                    let _ = CloseHandle(handle);
                    signal_show();
                    return false;
                }
                // HANDLE has no Drop impl: letting it go out of scope keeps the mutex alive
                // for the lifetime of the process.
                let _keep_alive = handle;
                start_show_listener();
                start_hotkey();
                true
            }
            Err(_) => true,
        }
    }
}

fn start_show_listener() {
    std::thread::spawn(|| unsafe {
        let Ok(event) = CreateEventW(None, false, false, w!("Local\\KeeperAppShowV1")) else {
            return;
        };
        loop {
            let result = WaitForSingleObject(event, INFINITE);
            if result.0 != 0 {
                break;
            }
            // The window may be hidden (tray/start minimized) and therefore not
            // repaint on its own; show it through Win32 before requesting a repaint.
            show_window_now();
        }
    });
}

fn signal_show() {
    unsafe {
        if let Ok(event) = OpenEventW(EVENT_MODIFY_STATE, false, w!("Local\\KeeperAppShowV1")) {
            let _ = SetEvent(event);
            let _ = CloseHandle(event);
        }
    }
}

fn start_hotkey() {
    std::thread::spawn(|| unsafe {
        let id = 0x4B31;
        if RegisterHotKey(None, id, MOD_CONTROL | MOD_ALT | MOD_NOREPEAT, 'K' as u32).is_err() {
            return;
        }
        let mut message = MSG::default();
        while GetMessageW(&mut message, None, 0, 0).0 > 0 {
            if message.message == WM_HOTKEY {
                // If the window is hidden, make it visible first so the app can
                // process the toggle request (a hidden window may not repaint).
                if let Some(&hwnd) = HWND_STORE.get() {
                    let visible = IsWindowVisible(HWND(hwnd as *mut core::ffi::c_void)).as_bool();
                    if !visible {
                        show_window_now();
                    }
                }
                TOGGLE_REQUEST.store(true, Ordering::SeqCst);
                notify_ctx();
            }
        }
    });
}

pub fn set_dark_titlebar(hwnd: isize) {
    unsafe {
        let enabled: BOOL = BOOL::from(true);
        let _ = DwmSetWindowAttribute(
            HWND(hwnd as *mut core::ffi::c_void),
            DWMWA_USE_IMMERSIVE_DARK_MODE,
            &enabled as *const BOOL as *const core::ffi::c_void,
            std::mem::size_of::<BOOL>() as u32,
        );
    }
}

fn is_writable(dir: &Path) -> bool {
    if std::fs::create_dir_all(dir).is_err() {
        return false;
    }
    let probe = dir.join(".keeper-write-test");
    let ok = std::fs::write(&probe, b"ok").is_ok();
    let _ = std::fs::remove_file(&probe);
    ok
}

/// Portable data directory: next to the executable when writable, otherwise %APPDATA%.
/// The boolean reports whether the fallback location was used.
pub fn data_dir() -> (PathBuf, bool) {
    if let Some(exe) = std::env::current_exe().ok().and_then(|p| p.parent().map(PathBuf::from)) {
        let candidate = exe.join("KeeperData");
        if is_writable(&candidate) {
            return (candidate, false);
        }
    }
    let base = std::env::var("APPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(|_| std::env::temp_dir());
    let fallback = base.join("Keeper");
    let _ = std::fs::create_dir_all(&fallback);
    (fallback, true)
}

pub fn open_in_explorer(path: &Path) {
    let _ = std::process::Command::new("explorer.exe").arg(path).spawn();
}

pub fn open_file(path: &Path) -> Result<(), String> {
    std::process::Command::new("cmd")
        .args(["/C", "start", "", &path.display().to_string()])
        .spawn()
        .map(|_| ())
        .map_err(|e| e.to_string())
}

pub fn autostart_enabled() -> bool {
    use winreg::enums::HKEY_CURRENT_USER;
    use winreg::RegKey;
    let hkcu = RegKey::predef(HKEY_CURRENT_USER);
    hkcu.open_subkey("Software\\Microsoft\\Windows\\CurrentVersion\\Run")
        .ok()
        .and_then(|key| key.get_value::<String, _>("Keeper").ok())
        .is_some()
}

pub fn set_autostart(enabled: bool) -> Result<(), String> {
    use winreg::enums::{HKEY_CURRENT_USER, KEY_SET_VALUE};
    use winreg::RegKey;
    let hkcu = RegKey::predef(HKEY_CURRENT_USER);
    let (key, _) = hkcu
        .create_subkey("Software\\Microsoft\\Windows\\CurrentVersion\\Run")
        .map_err(|e| e.to_string())?;
    if enabled {
        let exe = std::env::current_exe().map_err(|e| e.to_string())?;
        key.set_value("Keeper", &format!("\"{}\"", exe.display()))
            .map_err(|e| e.to_string())?;
    } else {
        let _ = key.delete_value("Keeper");
    }
    let _ = KEY_SET_VALUE;
    Ok(())
}

fn count_items(db_path: &Path) -> i64 {
    if !db_path.exists() {
        return 0;
    }
    let conn = match Connection::open(db_path) {
        Ok(c) => c,
        Err(_) => return 0,
    };
    conn.query_row("SELECT COUNT(*) FROM items", [], |row| row.get(0))
        .unwrap_or(0)
}

fn candidate_data_dirs() -> Vec<PathBuf> {
    let mut out = Vec::new();
    if let Some(exe) = std::env::current_exe().ok().and_then(|p| p.parent().map(PathBuf::from)) {
        out.push(exe.join("KeeperData"));
        out.push(exe.join("..").join("target").join("release").join("KeeperData"));
    }
    if let Ok(base) = std::env::var("APPDATA") {
        out.push(PathBuf::from(base).join("Keeper"));
    }
    if let Ok(base) = std::env::var("LOCALAPPDATA") {
        out.push(PathBuf::from(base).join("Keeper"));
    }
    out
}

/// Preserve user data across updates/relocations: if the chosen data dir has no items
/// but another known location does, copy that database (and settings) over. Never deletes.
pub fn migrate_data(target: &Path) {
    let _ = std::fs::create_dir_all(target);
    let target_db = target.join("keeper.db");
    let target_count = count_items(&target_db);

    // Find the candidate with the most items.
    let mut best: Option<(PathBuf, i64)> = None;
    for c in candidate_data_dirs() {
        if c == *target {
            continue;
        }
        let n = count_items(&c.join("keeper.db"));
        if n > 0 && n > best.as_ref().map(|b| b.1).unwrap_or(0) {
            best = Some((c, n));
        }
    }

    if let Some((src_dir, src_count)) = best {
        if src_count > target_count {
            // Backup existing target db first.
            if target_db.exists() {
                let _ = std::fs::copy(&target_db, target.join("keeper.db.bak"));
            }
            let _ = std::fs::copy(src_dir.join("keeper.db"), &target_db);
            if src_dir.join("settings.json").exists() && !target.join("settings.json").exists() {
                let _ = std::fs::copy(src_dir.join("settings.json"), target.join("settings.json"));
            }
        }
    }

    // Keep a backup in %APPDATA% when we have data, so future installs can recover.
    if target_count > 0 || count_items(&target_db) > 0 {
        if let Ok(base) = std::env::var("APPDATA") {
            let backup_dir = PathBuf::from(base).join("Keeper");
            let _ = std::fs::create_dir_all(&backup_dir);
            let backup_db = backup_dir.join("keeper.db");
            // Only overwrite backup if target has at least as many items.
            if count_items(&target_db) >= count_items(&backup_db) {
                let _ = std::fs::copy(&target_db, &backup_db);
                if target.join("settings.json").exists() {
                    let _ = std::fs::copy(target.join("settings.json"), backup_dir.join("settings.json"));
                }
            }
        }
    }
}

