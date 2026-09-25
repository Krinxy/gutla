// ---
// Owner: Krinxy <dominic.bechtold@icloud.com>
// Contributors: Krinxy <dominic.bechtold@icloud.com>
// Last modified: 2026-09-26
// ---
mod java_gateway_sidecar;

use std::sync::Mutex;

use tauri::Manager;

use java_gateway_sidecar::JavaGatewaySidecar;

// Learn more about Tauri commands at https://tauri.app/develop/calling-rust/
#[tauri::command]
fn greet(name: &str) -> String {
    format!("Hello, {}! You've been greeted from Rust!", name)
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .manage(Mutex::new(JavaGatewaySidecar::new()))
        .invoke_handler(tauri::generate_handler![greet])
        .setup(|app| {
            app.state::<Mutex<JavaGatewaySidecar>>().lock().unwrap().start();
            Ok(())
        })
        .build(tauri::generate_context!())
        .expect("error while building tauri application")
        .run(|app_handle, event| {
            if let tauri::RunEvent::Exit = event {
                app_handle.state::<Mutex<JavaGatewaySidecar>>().lock().unwrap().stop();
            }
        });
}
