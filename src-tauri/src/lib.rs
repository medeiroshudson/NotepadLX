mod ftp;
mod menu;
mod recent;

#[cfg(target_os = "macos")]
mod macos;

use tauri::Manager;

use crate::recent::RecentState;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let builder = tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_fs::init())
        .setup(|app| {
            let handle = app.handle();

            handle.manage(RecentState::load(handle));
            handle.manage(menu::MenuLabelsState::load(handle));

            let (app_menu, recent_menu) = menu::build_menu(handle)?;
            handle.set_menu(app_menu)?;
            recent::attach_recent_menu(handle, recent_menu)?;

            #[cfg(target_os = "macos")]
            {
                macos::seed_recent_documents(&handle.state::<RecentState>().snapshot());
                macos::install(handle);
            }

            recent::flush_early_paths(handle);
            let args: Vec<String> = std::env::args().skip(1).collect();
            let cwd = std::env::current_dir().unwrap_or_default();
            recent::handle_cli_args(handle, &args, &cwd);

            Ok(())
        })
        .on_menu_event(menu::handle_menu_event)
        .invoke_handler(tauri::generate_handler![
            recent::register_recent_document,
            recent::normalize_file_path,
            recent::get_recent_documents,
            recent::clear_recent_documents,
            recent::frontend_ready,
            menu::sync_native_menu,
            ftp::ftp_health,
            ftp::ftp_list,
            ftp::ftp_read,
            ftp::ftp_write,
            ftp::ftp_mkdir,
            ftp::ftp_rename,
            ftp::ftp_delete,
        ]);

    #[cfg(any(target_os = "linux", target_os = "windows"))]
    let builder = builder.plugin(tauri_plugin_single_instance::init(|app, args, cwd| {
        let cwd = std::path::PathBuf::from(cwd);
        // The single-instance callback receives argv including the executable path.
        recent::handle_cli_args(app, args.get(1..).unwrap_or(&[]), &cwd);
        recent::focus_main(app);
    }));

    let app = builder
        .build(tauri::generate_context!())
        .expect("error while building NotepadLX");

    app.run(|app_handle, event| match event {
        #[cfg(target_os = "macos")]
        tauri::RunEvent::Reopen { .. } => {
            let existing = app_handle.get_webview_window("main");
            if existing.is_none() {
                let _ = tauri::WebviewWindowBuilder::new(
                    app_handle,
                    "main",
                    tauri::WebviewUrl::App("index.html".into()),
                )
                .title("NotepadLX")
                .inner_size(1280.0, 820.0)
                .min_inner_size(800.0, 500.0)
                .build();
            }
            recent::focus_main(app_handle);
        }
        #[cfg(any(target_os = "macos", target_os = "ios", target_os = "android"))]
        tauri::RunEvent::Opened { urls } => {
            recent::handle_opened_urls(app_handle, &urls);
        }
        _ => {}
    });
}
