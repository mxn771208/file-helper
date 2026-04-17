pub mod commands;
pub mod utils;

use file_helper_logging::{delete_old_logs, init_log, logging, Type};
use tauri::Manager;

fn setup_logging(app: &tauri::App) {
    let log_dir = app
        .path()
        .app_log_dir()
        .unwrap_or_else(|_| std::path::PathBuf::from("logs"));

    if let Err(e) = init_log(&log_dir) {
        logging!(error, Type::Init, "Failed to init log: {}", e);
    }

    delete_old_logs(&log_dir, 7);
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    #[cfg(target_os = "linux")]
    utils::linux::workarounds::apply_nvidia_dmabuf_renderer_workaround();

    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_fs::init())
        .plugin(tauri_plugin_store::Builder::default().build())
        .setup(|app| {
            setup_logging(app);

            logging!(info, Type::Init, "文件批量处理工具启动...");

            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::rename::rename_files,
            commands::rename::preview_rename,
            commands::rename::undo_rename,
            commands::text::read_text_file,
            commands::text::write_text_file,
            commands::text::batch_replace,
            commands::text::delete_empty_lines,
            commands::text::delete_keyword_lines,
            commands::text::convert_encoding,
            commands::text::detect_file_encoding,
            commands::text::get_available_encodings,
            commands::text::merge_files,
            commands::text::extract_data,
            commands::text::write_csv_file,
            commands::excel::read_excel,
            commands::excel::write_excel,
            commands::excel::merge_excel,
            commands::excel::split_excel,
            commands::excel::dedup_excel,
            commands::excel::convert_excel,
            commands::image::read_image_info,
            commands::image::save_image_data,
            commands::image::read_file_binary,
            commands::image::process_image,
            commands::image::batch_resize,
            commands::image::batch_rotate,
            commands::organize::classify_files,
            commands::organize::organize_by_date,
            commands::organize::delete_empty_dirs,
            commands::organize::find_duplicates,
            commands::system::get_machine_code,
            commands::system::check_license,
            commands::system::get_license,
            commands::system::get_app_settings,
            commands::system::save_app_settings,
            commands::system::get_system_info,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
