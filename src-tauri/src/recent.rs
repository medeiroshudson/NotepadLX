use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;

use tauri::menu::Submenu;
use tauri::{AppHandle, Emitter, Manager, Url, Wry};
use tauri_plugin_fs::FsExt;

const MAX_RECENT: usize = 10;
const RECENT_FILE: &str = "recent-documents.json";

static EARLY_OPEN_PATHS: Mutex<Vec<String>> = Mutex::new(Vec::new());

pub struct RecentState {
    pub items: Mutex<Vec<String>>,
    pub menu: Mutex<Option<Submenu<Wry>>>,
    pub pending_open: Mutex<Vec<String>>,
    pub frontend_ready: AtomicBool,
}

impl RecentState {
    pub fn load(app: &AppHandle) -> Self {
        Self {
            items: Mutex::new(read_items(app)),
            menu: Mutex::new(None),
            pending_open: Mutex::new(Vec::new()),
            frontend_ready: AtomicBool::new(false),
        }
    }

    pub fn snapshot(&self) -> Vec<String> {
        self.items
            .lock()
            .map(|items| items.clone())
            .unwrap_or_default()
    }
}

fn recent_file(app: &AppHandle) -> Option<PathBuf> {
    app.path()
        .app_data_dir()
        .ok()
        .map(|dir| dir.join(RECENT_FILE))
}

fn read_items(app: &AppHandle) -> Vec<String> {
    let Some(path) = recent_file(app) else {
        return Vec::new();
    };
    let Ok(raw) = fs::read_to_string(path) else {
        return Vec::new();
    };
    let mut items: Vec<String> = serde_json::from_str(&raw).unwrap_or_default();
    items.truncate(MAX_RECENT);
    items
}

fn write_items(app: &AppHandle, items: &[String]) {
    let Some(path) = recent_file(app) else {
        return;
    };
    if let Some(parent) = path.parent() {
        let _ = fs::create_dir_all(parent);
    }
    if let Ok(data) = serde_json::to_vec_pretty(items) {
        let _ = fs::write(path, data);
    }
}

pub fn normalize_path(path: &str) -> String {
    Path::new(path)
        .canonicalize()
        .unwrap_or_else(|_| PathBuf::from(path))
        .to_string_lossy()
        .into_owned()
}

pub fn attach_recent_menu(app: &AppHandle, menu: Submenu<Wry>) -> tauri::Result<()> {
    let state = app.state::<RecentState>();
    if let Ok(mut slot) = state.menu.lock() {
        *slot = Some(menu);
    }
    refresh_recent_menu(app)
}

pub fn refresh_recent_menu(app: &AppHandle) -> tauri::Result<()> {
    let state = app.state::<RecentState>();
    let items = state.snapshot();
    let slot = state.menu.lock().ok();
    if let Some(menu) = slot.as_ref().and_then(|guard| guard.as_ref()) {
        crate::menu::refresh_recent_menu(menu, app, &items)?;
    }
    Ok(())
}

pub fn register_recent_path(app: &AppHandle, path: &str) -> Vec<String> {
    let normalized = normalize_path(path);
    let state = app.state::<RecentState>();
    let list = {
        let mut items = match state.items.lock() {
            Ok(guard) => guard,
            Err(_) => return Vec::new(),
        };
        items.retain(|entry| entry != &normalized);
        items.insert(0, normalized.clone());
        items.truncate(MAX_RECENT);
        items.clone()
    };
    write_items(app, &list);
    let _ = refresh_recent_menu(app);
    sync_macos_note(app, &normalized);
    let _ = app.emit("recent-documents-changed", &list);
    list
}

pub fn clear_recent_state(app: &AppHandle) {
    let state = app.state::<RecentState>();
    if let Ok(mut items) = state.items.lock() {
        items.clear();
    }
    write_items(app, &[]);
    let _ = refresh_recent_menu(app);
    sync_macos_clear(app);
    let _ = app.emit("recent-documents-changed", Vec::<String>::new());
}

fn prepare_open_path(app: &AppHandle, raw: &str) -> Option<String> {
    let path = Path::new(raw);
    if !path.is_file() {
        return None;
    }
    let normalized = normalize_path(raw);
    // Recent documents opened from the Dock menu need an explicit runtime scope
    // grant so the fs plugin can read them from the webview.
    let _ = app.fs_scope().allow_file(Path::new(&normalized));
    register_recent_path(app, &normalized);
    Some(normalized)
}

pub fn flush_early_paths(app: &AppHandle) {
    let state = app.state::<RecentState>();
    let early: Vec<String> = match EARLY_OPEN_PATHS.lock() {
        Ok(mut guard) => guard.drain(..).collect(),
        Err(_) => return,
    };
    for raw in early {
        if let Some(normalized) = prepare_open_path(app, &raw) {
            if let Ok(mut pending) = state.pending_open.lock() {
                pending.push(normalized);
            }
        }
    }
}

pub fn focus_main(app: &AppHandle) {
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.unminimize();
        let _ = window.show();
        let _ = window.set_focus();
    }
}

pub fn open_paths_from_native(app: &AppHandle, paths: Vec<String>) {
    let Some(state) = app.try_state::<RecentState>() else {
        if let Ok(mut early) = EARLY_OPEN_PATHS.lock() {
            early.extend(paths);
        }
        return;
    };

    let mut to_emit = Vec::new();
    let mut seen = std::collections::HashSet::new();
    for raw in paths {
        let Some(normalized) = prepare_open_path(app, &raw) else {
            continue;
        };
        if !seen.insert(normalized.clone()) {
            continue;
        }
        // Decide under the pending queue lock so a path cannot be queued after
        // frontend_ready has already drained the queue.
        let ready = match state.pending_open.lock() {
            Ok(mut pending) => {
                if state.frontend_ready.load(Ordering::SeqCst) {
                    true
                } else {
                    pending.push(normalized.clone());
                    false
                }
            }
            Err(_) => false,
        };
        if ready {
            to_emit.push(normalized);
        }
    }

    if !to_emit.is_empty() {
        let _ = app.emit("desktop://open-files", to_emit);
    }
    focus_main(app);
}

pub fn handle_opened_urls(app: &AppHandle, urls: &[Url]) {
    let paths: Vec<String> = urls
        .iter()
        .filter_map(|url| url.to_file_path().ok())
        .map(|path| path.to_string_lossy().into_owned())
        .collect();
    if !paths.is_empty() {
        open_paths_from_native(app, paths);
    }
}

pub fn handle_cli_args(app: &AppHandle, args: &[String], cwd: &Path) {
    let mut paths = Vec::new();
    for arg in args {
        if arg.starts_with('-') {
            continue;
        }
        let candidate = Path::new(arg);
        let full = if candidate.is_absolute() {
            candidate.to_path_buf()
        } else {
            cwd.join(candidate)
        };
        if full.is_file() {
            paths.push(full.to_string_lossy().into_owned());
        }
    }
    if !paths.is_empty() {
        open_paths_from_native(app, paths);
    }
}

#[cfg(target_os = "macos")]
fn sync_macos_note(app: &AppHandle, path: &str) {
    crate::macos::note_recent_document(app, path);
}

#[cfg(not(target_os = "macos"))]
fn sync_macos_note(_app: &AppHandle, _path: &str) {}

#[cfg(target_os = "macos")]
fn sync_macos_clear(app: &AppHandle) {
    crate::macos::clear_recent_documents(app);
}

#[cfg(not(target_os = "macos"))]
fn sync_macos_clear(_app: &AppHandle) {}

#[tauri::command]
pub fn normalize_file_path(app: AppHandle, path: String) -> String {
    let normalized = normalize_path(&path);
    // Grant the runtime fs scope so the webview can keep reading and writing
    // the normalized path returned to it.
    let _ = app.fs_scope().allow_file(Path::new(&normalized));
    normalized
}

#[tauri::command]
pub fn register_recent_document(app: AppHandle, path: String) -> Vec<String> {
    register_recent_path(&app, &path)
}

#[tauri::command]
pub fn get_recent_documents(state: tauri::State<'_, RecentState>) -> Vec<String> {
    state.snapshot()
}

#[tauri::command]
pub fn clear_recent_documents(app: AppHandle) -> Vec<String> {
    clear_recent_state(&app);
    Vec::new()
}

#[tauri::command]
pub fn frontend_ready(app: AppHandle) -> Vec<String> {
    let state = app.state::<RecentState>();
    state.frontend_ready.store(true, Ordering::SeqCst);

    let early: Vec<String> = match EARLY_OPEN_PATHS.lock() {
        Ok(mut guard) => guard.drain(..).collect(),
        Err(_) => Vec::new(),
    };
    let mut prepared = Vec::new();
    for raw in early {
        if let Some(normalized) = prepare_open_path(&app, &raw) {
            prepared.push(normalized);
        }
    }

    let mut pending = match state.pending_open.lock() {
        Ok(mut guard) => {
            guard.extend(prepared);
            std::mem::take(&mut *guard)
        }
        Err(_) => prepared,
    };
    pending.sort();
    pending.dedup();
    pending
}
