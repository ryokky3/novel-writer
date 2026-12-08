mod commands;
pub mod models;
pub mod storage;

use commands::*;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_fs::init())
        .invoke_handler(tauri::generate_handler![
            create_project,
            open_project,
            save_project_meta,
            list_chapters,
            read_chapter,
            save_chapter,
            create_chapter,
            delete_chapter,
            reorder_chapters,
            get_plot_data,
            save_plot_data,
            get_ideas,
            save_ideas,
            export_epub,
            list_history,
            read_history,
            restore_history,
            get_sync_conflicts,
            sync_to_folder,
            import_from_sync_folder,
            open_single_file,
            save_single_file,
            create_single_file,
            get_workspace_state,
            set_workspace_state,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
