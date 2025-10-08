// Learn more about Tauri commands at https://tauri.app/develop/calling-rust/
use tauri::{Builder, AppHandle};

#[tauri::command]
fn greet(name: &str, _app: AppHandle) -> Result<String, String> {
    log::info!("開始處理資料: {}", name);
    
    // 處理邏輯
    if name.is_empty() {
        log::warn!("收到空白資料");
        return Err("資料不能為空".to_string());
    }

    log::debug!("資料處理完成，長度: {}", name.len());

    Ok(format!("Hello, {}! You've been greeted from Rust!", name))
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_fs::init())
        .plugin(tauri_plugin_deep_link::init())
        .invoke_handler(tauri::generate_handler![greet])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
