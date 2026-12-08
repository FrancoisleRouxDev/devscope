use devscope_scanner::{analyze_folder_path, FolderReport};

#[tauri::command]
fn analyze_folder(path: String) -> Result<FolderReport, String> {
    analyze_folder_path(&path)
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .invoke_handler(tauri::generate_handler![analyze_folder])
        .run(tauri::generate_context!())
        .expect("error while running devscope Tauri prototype");
}
