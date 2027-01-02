use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use serde::{Deserialize, Serialize};
use tauri::menu::{Menu, MenuEvent, MenuItem, PredefinedMenuItem, Submenu};
use tauri::{AppHandle, Emitter, Manager, Wry};

use crate::recent::RecentState;

const RECENT_MENU_ID: &str = "file-open-recent";
const LABELS_FILE: &str = "native-menu-labels.json";

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct NativeMenuLabels {
    pub about_app: String,
    pub services: String,
    pub hide_app: String,
    pub hide_others: String,
    pub show_all: String,
    pub quit_app: String,
    pub file: String,
    pub edit: String,
    pub search: String,
    pub view: String,
    pub language: String,
    pub tools: String,
    pub window: String,
    pub help: String,
    pub new_tab: String,
    pub open: String,
    pub open_recent: String,
    pub no_recent_documents: String,
    pub clear_recent_documents: String,
    pub save: String,
    pub save_as: String,
    pub save_all: String,
    pub reload_original: String,
    pub close_tab: String,
    pub close_all_tabs: String,
    pub close_others: String,
    pub quit: String,
    pub undo: String,
    pub redo: String,
    pub cut: String,
    pub copy: String,
    pub paste: String,
    pub select_all: String,
    pub duplicate_line: String,
    pub delete_line: String,
    pub move_line_up: String,
    pub move_line_down: String,
    pub toggle_comment: String,
    pub join_lines: String,
    pub sort_asc: String,
    pub sort_desc: String,
    pub remove_duplicates: String,
    pub remove_empty: String,
    pub trim_trailing: String,
    pub to_upper: String,
    pub to_lower: String,
    pub to_title: String,
    pub tabs_to_spaces: String,
    pub spaces_to_tabs: String,
    pub find: String,
    pub replace: String,
    pub find_in_files: String,
    pub goto_line: String,
    pub toggle_bookmark: String,
    pub next_bookmark: String,
    pub clear_bookmarks: String,
    pub show_sidebar: String,
    pub show_toolbar: String,
    pub show_minimap: String,
    pub show_status_bar: String,
    pub split_view: String,
    pub focus_mode: String,
    pub word_wrap: String,
    pub show_whitespace: String,
    pub line_numbers: String,
    pub code_folding: String,
    pub autocomplete: String,
    pub highlight_active_line: String,
    pub zoom_in: String,
    pub zoom_out: String,
    pub zoom_reset: String,
    pub theme_prefix: String,
    pub interface_language: String,
    pub encoding: String,
    pub eol_unix: String,
    pub eol_windows: String,
    pub eol_mac: String,
    pub auto_detect_language: String,
    pub format_json: String,
    pub minify_json: String,
    pub base64_encode: String,
    pub base64_decode: String,
    pub url_encode: String,
    pub url_decode: String,
    pub compare_tabs: String,
    pub ftp_panel: String,
    pub document_stats: String,
    pub hash_uuid: String,
    pub export_html: String,
    pub record_macro: String,
    pub play_macro: String,
    pub shortcuts: String,
    pub download_deb: String,
    pub minimize: String,
    pub maximize: String,
    pub bring_all_to_front: String,
    pub languages: HashMap<String, String>,
    pub themes: HashMap<String, String>,
    pub locales: HashMap<String, String>,
}

fn map_of(entries: &[(&str, &str)]) -> HashMap<String, String> {
    entries
        .iter()
        .map(|(key, value)| ((*key).to_string(), (*value).to_string()))
        .collect()
}

impl Default for NativeMenuLabels {
    fn default() -> Self {
        Self {
            about_app: "About NotepadLX".to_string(),
            services: "Services".to_string(),
            hide_app: "Hide NotepadLX".to_string(),
            hide_others: "Hide Others".to_string(),
            show_all: "Show All".to_string(),
            quit_app: "Quit NotepadLX".to_string(),
            file: "File".to_string(),
            edit: "Edit".to_string(),
            search: "Search".to_string(),
            view: "View".to_string(),
            language: "Language".to_string(),
            tools: "Tools".to_string(),
            window: "Window".to_string(),
            help: "Help".to_string(),
            new_tab: "New".to_string(),
            open: "Open file...".to_string(),
            open_recent: "Open Recent".to_string(),
            no_recent_documents: "No Recent Documents".to_string(),
            clear_recent_documents: "Clear Recent Documents".to_string(),
            save: "Save".to_string(),
            save_as: "Save as...".to_string(),
            save_all: "Save all".to_string(),
            reload_original: "Reload original".to_string(),
            close_tab: "Close tab".to_string(),
            close_all_tabs: "Close all tabs".to_string(),
            close_others: "Close other tabs".to_string(),
            quit: "Quit".to_string(),
            undo: "Undo".to_string(),
            redo: "Redo".to_string(),
            cut: "Cut".to_string(),
            copy: "Copy".to_string(),
            paste: "Paste".to_string(),
            select_all: "Select all".to_string(),
            duplicate_line: "Duplicate line".to_string(),
            delete_line: "Delete line".to_string(),
            move_line_up: "Move line up".to_string(),
            move_line_down: "Move line down".to_string(),
            toggle_comment: "Toggle comment".to_string(),
            join_lines: "Join lines".to_string(),
            sort_asc: "Sort lines (A → Z)".to_string(),
            sort_desc: "Sort lines (Z → A)".to_string(),
            remove_duplicates: "Remove duplicate lines".to_string(),
            remove_empty: "Remove empty lines".to_string(),
            trim_trailing: "Trim trailing spaces".to_string(),
            to_upper: "UPPERCASE".to_string(),
            to_lower: "lowercase".to_string(),
            to_title: "Title Case".to_string(),
            tabs_to_spaces: "Convert TABs to spaces".to_string(),
            spaces_to_tabs: "Convert spaces to TABs".to_string(),
            find: "Find...".to_string(),
            replace: "Replace...".to_string(),
            find_in_files: "Find in all tabs...".to_string(),
            goto_line: "Go to line...".to_string(),
            toggle_bookmark: "Toggle bookmark".to_string(),
            next_bookmark: "Next bookmark".to_string(),
            clear_bookmarks: "Clear tab bookmarks".to_string(),
            show_sidebar: "Side panel".to_string(),
            show_toolbar: "Toolbar".to_string(),
            show_minimap: "Document map".to_string(),
            show_status_bar: "Status bar".to_string(),
            split_view: "Split view".to_string(),
            focus_mode: "Focus mode (fullscreen)".to_string(),
            word_wrap: "Word wrap".to_string(),
            show_whitespace: "Show whitespace & EOL".to_string(),
            line_numbers: "Line numbers".to_string(),
            code_folding: "Code folding".to_string(),
            autocomplete: "Autocomplete".to_string(),
            highlight_active_line: "Highlight active line".to_string(),
            zoom_in: "Zoom in".to_string(),
            zoom_out: "Zoom out".to_string(),
            zoom_reset: "Reset zoom (100%)".to_string(),
            theme_prefix: "Theme".to_string(),
            interface_language: "Interface language".to_string(),
            encoding: "Encoding".to_string(),
            eol_unix: "Unix (LF)".to_string(),
            eol_windows: "Windows (CRLF)".to_string(),
            eol_mac: "Mac (CR)".to_string(),
            auto_detect_language: "Auto-detect from extension".to_string(),
            format_json: "Format JSON".to_string(),
            minify_json: "Minify JSON".to_string(),
            base64_encode: "Encode Base64".to_string(),
            base64_decode: "Decode Base64".to_string(),
            url_encode: "Encode URL".to_string(),
            url_decode: "Decode URL".to_string(),
            compare_tabs: "Compare two tabs (Diff)...".to_string(),
            ftp_panel: "FTP / SFTP (NppFTP)...".to_string(),
            document_stats: "Document summary...".to_string(),
            hash_uuid: "SHA-256 / UUID generator...".to_string(),
            export_html: "Export as HTML...".to_string(),
            record_macro: "Record macro".to_string(),
            play_macro: "Play last macro".to_string(),
            shortcuts: "Keyboard shortcuts...".to_string(),
            download_deb: "Download .deb package (Linux)".to_string(),
            minimize: "Minimize".to_string(),
            maximize: "Maximize".to_string(),
            bring_all_to_front: "Bring All to Front".to_string(),
            languages: map_of(&[
                ("plaintext", "Plain Text"),
                ("javascript", "JavaScript"),
                ("typescript", "TypeScript"),
                ("python", "Python"),
                ("bash", "Shell Script"),
                ("cpp", "C / C++"),
                ("html", "HTML"),
                ("css", "CSS"),
                ("json", "JSON"),
                ("sql", "SQL"),
                ("xml", "XML / SVG"),
                ("yaml", "YAML"),
                ("markdown", "Markdown"),
                ("rust", "Rust"),
                ("go", "Go"),
                ("php", "PHP"),
                ("ini", "INI / Conf / .env"),
                ("dockerfile", "Dockerfile"),
            ]),
            themes: map_of(&[
                ("adwaita-dark", "Adwaita Dark"),
                ("npp-light", "Classic Light (N++)"),
                ("monokai", "Obsidian / Monokai"),
                ("nord", "Nord"),
                ("solarized-light", "Solarized Light"),
            ]),
            locales: map_of(&[
                ("pt", "Português (BR)"),
                ("en", "English"),
                ("es", "Español"),
                ("it", "Italiano"),
                ("de", "Deutsch"),
                ("fr", "Français"),
                ("ru", "Русский"),
            ]),
        }
    }
}

pub struct MenuLabelsState {
    labels: Mutex<NativeMenuLabels>,
}

impl MenuLabelsState {
    pub fn load(app: &AppHandle) -> Self {
        let labels = read_persisted_labels(app).unwrap_or_default();
        Self {
            labels: Mutex::new(labels),
        }
    }

    fn get(&self) -> NativeMenuLabels {
        self.labels
            .lock()
            .map(|guard| guard.clone())
            .unwrap_or_default()
    }

    fn set(&self, labels: NativeMenuLabels) {
        if let Ok(mut guard) = self.labels.lock() {
            *guard = labels;
        }
    }
}

fn labels_file(app: &AppHandle) -> Option<PathBuf> {
    app.path()
        .app_data_dir()
        .ok()
        .map(|dir| dir.join(LABELS_FILE))
}

fn read_persisted_labels(app: &AppHandle) -> Option<NativeMenuLabels> {
    let path = labels_file(app)?;
    let raw = fs::read_to_string(path).ok()?;
    serde_json::from_str(&raw).ok()
}

fn persist_labels(app: &AppHandle, labels: &NativeMenuLabels) {
    let Some(path) = labels_file(app) else {
        return;
    };
    if let Some(parent) = path.parent() {
        let _ = fs::create_dir_all(parent);
    }
    if let Ok(data) = serde_json::to_vec_pretty(labels) {
        let _ = fs::write(path, data);
    }
}

pub fn current_labels(app: &AppHandle) -> NativeMenuLabels {
    app.try_state::<MenuLabelsState>()
        .map(|state| state.get())
        .unwrap_or_default()
}

pub fn apply_labels(app: &AppHandle, labels: NativeMenuLabels) -> tauri::Result<()> {
    if let Some(state) = app.try_state::<MenuLabelsState>() {
        state.set(labels.clone());
    }
    persist_labels(app, &labels);
    let (menu, recent_menu) = build_menu(app)?;
    app.set_menu(menu)?;
    crate::recent::attach_recent_menu(app, recent_menu)?;
    Ok(())
}

#[tauri::command]
pub fn sync_native_menu(app: AppHandle, labels: NativeMenuLabels) -> Result<(), String> {
    apply_labels(&app, labels).map_err(|err| err.to_string())
}

fn item(
    app: &AppHandle,
    id: &str,
    label: &str,
    accelerator: Option<&str>,
) -> tauri::Result<MenuItem<Wry>> {
    MenuItem::with_id(app, id, label, true, accelerator)
}

fn separator(app: &AppHandle) -> tauri::Result<PredefinedMenuItem<Wry>> {
    PredefinedMenuItem::separator(app)
}

fn append_item(
    menu: &Submenu<Wry>,
    app: &AppHandle,
    id: &str,
    label: &str,
    accelerator: Option<&str>,
) -> tauri::Result<()> {
    menu.append(&item(app, id, label, accelerator)?)
}

pub fn build_menu(app: &AppHandle) -> tauri::Result<(Menu<Wry>, Submenu<Wry>)> {
    let labels = current_labels(app);
    let menu = Menu::new(app)?;

    #[cfg(target_os = "macos")]
    {
        let app_menu = Submenu::new(app, "NotepadLX", true)?;
        append_item(&app_menu, app, "about", &labels.about_app, None)?;
        app_menu.append(&separator(app)?)?;
        app_menu.append(&PredefinedMenuItem::services(
            app,
            Some(labels.services.as_str()),
        )?)?;
        app_menu.append(&separator(app)?)?;
        app_menu.append(&PredefinedMenuItem::hide(
            app,
            Some(labels.hide_app.as_str()),
        )?)?;
        app_menu.append(&PredefinedMenuItem::hide_others(
            app,
            Some(labels.hide_others.as_str()),
        )?)?;
        app_menu.append(&PredefinedMenuItem::show_all(
            app,
            Some(labels.show_all.as_str()),
        )?)?;
        app_menu.append(&separator(app)?)?;
        app_menu.append(&PredefinedMenuItem::quit(
            app,
            Some(labels.quit_app.as_str()),
        )?)?;
        menu.append(&app_menu)?;
    }

    // File menu.
    let file_menu = Submenu::new(app, labels.file.as_str(), true)?;
    append_item(
        &file_menu,
        app,
        "new-tab",
        &labels.new_tab,
        Some("CmdOrCtrl+N"),
    )?;
    append_item(
        &file_menu,
        app,
        "open-files",
        &labels.open,
        Some("CmdOrCtrl+O"),
    )?;
    let recent_menu = Submenu::with_id(app, RECENT_MENU_ID, labels.open_recent.as_str(), true)?;
    file_menu.append(&recent_menu)?;
    file_menu.append(&separator(app)?)?;
    append_item(&file_menu, app, "save", &labels.save, Some("CmdOrCtrl+S"))?;
    append_item(&file_menu, app, "save-as", &labels.save_as, None)?;
    append_item(
        &file_menu,
        app,
        "save-all",
        &labels.save_all,
        Some("CmdOrCtrl+Shift+S"),
    )?;
    append_item(&file_menu, app, "reload-tab", &labels.reload_original, None)?;
    file_menu.append(&separator(app)?)?;
    append_item(
        &file_menu,
        app,
        "close-tab",
        &labels.close_tab,
        Some("CmdOrCtrl+W"),
    )?;
    append_item(&file_menu, app, "close-all", &labels.close_all_tabs, None)?;
    #[cfg(not(target_os = "macos"))]
    {
        file_menu.append(&separator(app)?)?;
        append_item(&file_menu, app, "quit", &labels.quit, Some("CmdOrCtrl+Q"))?;
    }
    menu.append(&file_menu)?;

    // Edit menu.
    let edit_menu = Submenu::new(app, labels.edit.as_str(), true)?;
    append_item(&edit_menu, app, "undo", &labels.undo, Some("CmdOrCtrl+Z"))?;
    append_item(
        &edit_menu,
        app,
        "redo",
        &labels.redo,
        Some("CmdOrCtrl+Shift+Z"),
    )?;
    edit_menu.append(&separator(app)?)?;
    edit_menu.append(&PredefinedMenuItem::cut(app, Some(labels.cut.as_str()))?)?;
    edit_menu.append(&PredefinedMenuItem::copy(app, Some(labels.copy.as_str()))?)?;
    edit_menu.append(&PredefinedMenuItem::paste(
        app,
        Some(labels.paste.as_str()),
    )?)?;
    append_item(
        &edit_menu,
        app,
        "select-all",
        &labels.select_all,
        Some("CmdOrCtrl+A"),
    )?;
    edit_menu.append(&separator(app)?)?;
    append_item(
        &edit_menu,
        app,
        "duplicate-line",
        &labels.duplicate_line,
        Some("CmdOrCtrl+Shift+D"),
    )?;
    append_item(&edit_menu, app, "delete-line", &labels.delete_line, None)?;
    append_item(
        &edit_menu,
        app,
        "move-line-up",
        &labels.move_line_up,
        Some("Alt+Up"),
    )?;
    append_item(
        &edit_menu,
        app,
        "move-line-down",
        &labels.move_line_down,
        Some("Alt+Down"),
    )?;
    append_item(
        &edit_menu,
        app,
        "toggle-comment",
        &labels.toggle_comment,
        None,
    )?;
    edit_menu.append(&separator(app)?)?;
    append_item(&edit_menu, app, "join-lines", &labels.join_lines, None)?;
    append_item(&edit_menu, app, "sort-asc", &labels.sort_asc, None)?;
    append_item(&edit_menu, app, "sort-desc", &labels.sort_desc, None)?;
    append_item(
        &edit_menu,
        app,
        "remove-duplicates",
        &labels.remove_duplicates,
        None,
    )?;
    append_item(&edit_menu, app, "remove-empty", &labels.remove_empty, None)?;
    append_item(
        &edit_menu,
        app,
        "trim-trailing",
        &labels.trim_trailing,
        None,
    )?;
    edit_menu.append(&separator(app)?)?;
    append_item(&edit_menu, app, "to-upper", &labels.to_upper, None)?;
    append_item(&edit_menu, app, "to-lower", &labels.to_lower, None)?;
    append_item(&edit_menu, app, "to-title", &labels.to_title, None)?;
    edit_menu.append(&separator(app)?)?;
    append_item(
        &edit_menu,
        app,
        "tabs-to-spaces",
        &labels.tabs_to_spaces,
        None,
    )?;
    append_item(
        &edit_menu,
        app,
        "spaces-to-tabs",
        &labels.spaces_to_tabs,
        None,
    )?;
    menu.append(&edit_menu)?;

    // Search/Find menu.
    let find_menu = Submenu::new(app, labels.search.as_str(), true)?;
    append_item(&find_menu, app, "find", &labels.find, Some("CmdOrCtrl+F"))?;
    append_item(
        &find_menu,
        app,
        "replace",
        &labels.replace,
        Some("CmdOrCtrl+H"),
    )?;
    append_item(
        &find_menu,
        app,
        "find-in-files",
        &labels.find_in_files,
        Some("CmdOrCtrl+Shift+F"),
    )?;
    append_item(
        &find_menu,
        app,
        "goto-line",
        &labels.goto_line,
        Some("CmdOrCtrl+G"),
    )?;
    find_menu.append(&separator(app)?)?;
    append_item(
        &find_menu,
        app,
        "toggle-bookmark",
        &labels.toggle_bookmark,
        Some("CmdOrCtrl+F2"),
    )?;
    append_item(
        &find_menu,
        app,
        "next-bookmark",
        &labels.next_bookmark,
        Some("F2"),
    )?;
    append_item(
        &find_menu,
        app,
        "clear-bookmarks",
        &labels.clear_bookmarks,
        None,
    )?;
    menu.append(&find_menu)?;

    // View menu.
    let view_menu = Submenu::new(app, labels.view.as_str(), true)?;
    append_item(
        &view_menu,
        app,
        "toggle-setting:showSidebar",
        &labels.show_sidebar,
        None,
    )?;
    append_item(
        &view_menu,
        app,
        "toggle-setting:showToolbar",
        &labels.show_toolbar,
        None,
    )?;
    append_item(
        &view_menu,
        app,
        "toggle-setting:showMinimap",
        &labels.show_minimap,
        None,
    )?;
    append_item(
        &view_menu,
        app,
        "toggle-setting:showStatusBar",
        &labels.show_status_bar,
        None,
    )?;
    view_menu.append(&separator(app)?)?;
    append_item(&view_menu, app, "toggle-split", &labels.split_view, None)?;
    append_item(
        &view_menu,
        app,
        "toggle-focus",
        &labels.focus_mode,
        Some("F11"),
    )?;
    view_menu.append(&separator(app)?)?;
    append_item(
        &view_menu,
        app,
        "toggle-setting:wordWrap",
        &labels.word_wrap,
        None,
    )?;
    append_item(
        &view_menu,
        app,
        "toggle-setting:showWhitespace",
        &labels.show_whitespace,
        None,
    )?;
    append_item(
        &view_menu,
        app,
        "toggle-setting:showLineNumbers",
        &labels.line_numbers,
        None,
    )?;
    append_item(
        &view_menu,
        app,
        "toggle-setting:codeFolding",
        &labels.code_folding,
        None,
    )?;
    append_item(
        &view_menu,
        app,
        "toggle-setting:autocomplete",
        &labels.autocomplete,
        Some("CmdOrCtrl+Space"),
    )?;
    append_item(
        &view_menu,
        app,
        "toggle-setting:highlightActiveLine",
        &labels.highlight_active_line,
        None,
    )?;
    view_menu.append(&separator(app)?)?;
    append_item(
        &view_menu,
        app,
        "zoom-in",
        &labels.zoom_in,
        Some("CmdOrCtrl+="),
    )?;
    append_item(
        &view_menu,
        app,
        "zoom-out",
        &labels.zoom_out,
        Some("CmdOrCtrl+-"),
    )?;
    append_item(
        &view_menu,
        app,
        "zoom-reset",
        &labels.zoom_reset,
        Some("CmdOrCtrl+0"),
    )?;
    view_menu.append(&separator(app)?)?;

    let theme_menu = Submenu::new(app, labels.theme_prefix.as_str(), true)?;
    for id in [
        "adwaita-dark",
        "npp-light",
        "monokai",
        "nord",
        "solarized-light",
    ] {
        let label = labels
            .themes
            .get(id)
            .cloned()
            .unwrap_or_else(|| id.to_string());
        append_item(&theme_menu, app, &format!("set-theme:{id}"), &label, None)?;
    }
    view_menu.append(&theme_menu)?;

    let locale_menu = Submenu::new(app, labels.interface_language.as_str(), true)?;
    for id in ["pt", "en", "es", "it", "de", "fr", "ru"] {
        let label = labels
            .locales
            .get(id)
            .cloned()
            .unwrap_or_else(|| id.to_string());
        append_item(&locale_menu, app, &format!("set-locale:{id}"), &label, None)?;
    }
    view_menu.append(&locale_menu)?;

    let encoding_menu = Submenu::new(app, labels.encoding.as_str(), true)?;
    for enc in ["UTF-8", "UTF-8-BOM", "ISO-8859-1", "ASCII"] {
        append_item(&encoding_menu, app, &format!("enc:{enc}"), enc, None)?;
    }
    encoding_menu.append(&separator(app)?)?;
    for (id, label) in [
        ("LF", labels.eol_unix.as_str()),
        ("CRLF", labels.eol_windows.as_str()),
        ("CR", labels.eol_mac.as_str()),
    ] {
        append_item(&encoding_menu, app, &format!("eol:{id}"), label, None)?;
    }
    view_menu.append(&encoding_menu)?;
    menu.append(&view_menu)?;

    // Language menu.
    let language_menu = Submenu::new(app, labels.language.as_str(), true)?;
    append_item(
        &language_menu,
        app,
        "auto-detect-lang",
        &labels.auto_detect_language,
        None,
    )?;
    language_menu.append(&separator(app)?)?;
    for id in [
        "plaintext",
        "javascript",
        "typescript",
        "python",
        "bash",
        "cpp",
        "html",
        "css",
        "json",
        "sql",
        "xml",
        "yaml",
        "markdown",
        "rust",
        "go",
        "php",
        "ini",
        "dockerfile",
    ] {
        let label = labels
            .languages
            .get(id)
            .cloned()
            .unwrap_or_else(|| id.to_string());
        append_item(&language_menu, app, &format!("lang:{id}"), &label, None)?;
    }
    menu.append(&language_menu)?;

    // Tools menu.
    let tools_menu = Submenu::new(app, labels.tools.as_str(), true)?;
    append_item(&tools_menu, app, "format-json", &labels.format_json, None)?;
    append_item(&tools_menu, app, "minify-json", &labels.minify_json, None)?;
    tools_menu.append(&separator(app)?)?;
    append_item(
        &tools_menu,
        app,
        "base64-encode",
        &labels.base64_encode,
        None,
    )?;
    append_item(
        &tools_menu,
        app,
        "base64-decode",
        &labels.base64_decode,
        None,
    )?;
    append_item(&tools_menu, app, "url-encode", &labels.url_encode, None)?;
    append_item(&tools_menu, app, "url-decode", &labels.url_decode, None)?;
    tools_menu.append(&separator(app)?)?;
    append_item(&tools_menu, app, "open-diff", &labels.compare_tabs, None)?;
    append_item(&tools_menu, app, "open-ftp", &labels.ftp_panel, None)?;
    append_item(&tools_menu, app, "open-stats", &labels.document_stats, None)?;
    append_item(&tools_menu, app, "open-hash-uuid", &labels.hash_uuid, None)?;
    append_item(&tools_menu, app, "export-html", &labels.export_html, None)?;
    tools_menu.append(&separator(app)?)?;
    append_item(
        &tools_menu,
        app,
        "toggle-macro-record",
        &labels.record_macro,
        None,
    )?;
    append_item(&tools_menu, app, "play-macro", &labels.play_macro, None)?;
    menu.append(&tools_menu)?;

    // Window menu.
    let window_menu = Submenu::new(app, labels.window.as_str(), true)?;
    window_menu.append(&PredefinedMenuItem::minimize(
        app,
        Some(labels.minimize.as_str()),
    )?)?;
    window_menu.append(&PredefinedMenuItem::maximize(
        app,
        Some(labels.maximize.as_str()),
    )?)?;
    window_menu.append(&separator(app)?)?;
    window_menu.append(&PredefinedMenuItem::bring_all_to_front(
        app,
        Some(labels.bring_all_to_front.as_str()),
    )?)?;
    #[cfg(target_os = "macos")]
    {
        let _ = window_menu.set_as_windows_menu_for_nsapp();
    }
    menu.append(&window_menu)?;

    // Help menu.
    let help_menu = Submenu::new(app, labels.help.as_str(), true)?;
    append_item(&help_menu, app, "shortcuts", &labels.shortcuts, None)?;
    #[cfg(target_os = "linux")]
    {
        append_item(&help_menu, app, "download-deb", &labels.download_deb, None)?;
        help_menu.append(&separator(app)?)?;
    }
    #[cfg(not(target_os = "macos"))]
    {
        append_item(&help_menu, app, "about", &labels.about_app, None)?;
    }
    #[cfg(target_os = "macos")]
    {
        let _ = help_menu.set_as_help_menu_for_nsapp();
    }
    menu.append(&help_menu)?;

    Ok((menu, recent_menu))
}

pub fn refresh_recent_menu(
    menu: &Submenu<Wry>,
    app: &AppHandle,
    paths: &[String],
) -> tauri::Result<()> {
    let labels = current_labels(app);
    if let Ok(old_items) = menu.items() {
        for old in old_items {
            let _ = menu.remove(&old);
        }
    }

    if paths.is_empty() {
        let empty = MenuItem::with_id(
            app,
            "recent-empty",
            &labels.no_recent_documents,
            false,
            None::<&str>,
        )?;
        menu.append(&empty)?;
        menu.append(&separator(app)?)?;
        let clear = MenuItem::with_id(
            app,
            "clear-recent",
            &labels.clear_recent_documents,
            false,
            None::<&str>,
        )?;
        menu.append(&clear)?;
        return Ok(());
    }

    for (index, path) in paths.iter().take(10).enumerate() {
        let label = Path::new(path)
            .file_name()
            .and_then(|name| name.to_str())
            .map(|name| name.to_string())
            .unwrap_or_else(|| path.clone());
        let item_id = format!("recent:{index}");
        let recent_item = MenuItem::with_id(app, item_id, label, true, None::<&str>)?;
        menu.append(&recent_item)?;
    }
    menu.append(&separator(app)?)?;
    let clear = MenuItem::with_id(
        app,
        "clear-recent",
        &labels.clear_recent_documents,
        true,
        None::<&str>,
    )?;
    menu.append(&clear)?;
    Ok(())
}

pub fn handle_menu_event(app: &AppHandle, event: MenuEvent) {
    let id = event.id().as_ref().to_string();

    if let Some(index) = id.strip_prefix("recent:") {
        if let Ok(index) = index.parse::<usize>() {
            let paths = app.state::<RecentState>().snapshot();
            if let Some(path) = paths.get(index) {
                crate::recent::open_paths_from_native(app, vec![path.clone()]);
            }
        }
        return;
    }

    match id.as_str() {
        "clear-recent" => crate::recent::clear_recent_state(app),
        "quit" => app.exit(0),
        _ => {
            let _ = app.emit("menu-action", id);
        }
    }
}
