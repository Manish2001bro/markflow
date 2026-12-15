mod commands;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![
            commands::run_demo,
            commands::pdf_to_markdown,
            commands::image_to_markdown,
            commands::ai_status,
            commands::ai_save,
            commands::ai_clear,
            commands::ai_models,
            commands::ai_test,
            commands::ai_complete,
        ])
        .run(tauri::generate_context!())
        .expect("error while running application");
}
