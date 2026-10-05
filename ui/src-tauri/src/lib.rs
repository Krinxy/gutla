// ---
// Owner: Krinxy <dominic.bechtold@icloud.com>
// Contributors: Krinxy <dominic.bechtold@icloud.com>
// Last modified: 2026-10-05
// ---
mod ipc_commands;
mod java_gateway_sidecar;
mod window_capture;
mod window_positioner;
mod window_preference;

use std::sync::{Arc, Mutex};

use tauri::Manager;
use tauri_plugin_global_shortcut::{Code, Modifiers, ShortcutState};

use ipc_commands::IpcCommands;
use java_gateway_sidecar::JavaGatewaySidecar;
use window_capture::{CaptureRect, CaptureRegionState, WindowCapturePoller};
use window_positioner::WindowPositioner;
use window_preference::{WindowSizePreference, WindowSizeStore};

// Learn more about Tauri commands at https://tauri.app/develop/calling-rust/
#[tauri::command]
fn greet(name: &str) -> String {
    format!("Hello, {}! You've been greeted from Rust!", name)
}

// #[tauri::command] must be a free function, so this is a thin shim delegating to IpcCommands,
// the same exception the Leptos #[component] macro gets on the frontend.
#[tauri::command]
fn ping(message: String) -> String {
    IpcCommands::ping(message)
}

#[tauri::command]
fn set_capture_region(state: tauri::State<Arc<Mutex<CaptureRegionState>>>, capture_all: bool, rect: Option<CaptureRect>) {
    WindowCapturePoller::set_region(&state, capture_all, rect);
}

#[tauri::command]
fn get_window_size(state: tauri::State<Mutex<WindowSizePreference>>) -> WindowSizePreference {
    *state.lock().unwrap()
}

#[tauri::command]
fn set_window_size(
    app: tauri::AppHandle,
    state: tauri::State<Mutex<WindowSizePreference>>,
    width: u32,
    height: u32,
) {
    let preference = WindowSizePreference { width, height };
    *state.lock().unwrap() = preference;
    WindowSizeStore::save(&app, preference);
    if let Some(window) = app.get_webview_window("main") {
        if let Some(monitor) = WindowPositioner::monitor_containing_window(&window) {
            WindowPositioner::fit_to_monitor(&window, &monitor, preference);
        }
    }
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(
            tauri_plugin_global_shortcut::Builder::new()
                .with_shortcuts(["F8"])
                .expect("F8 is a valid shortcut accelerator")
                .with_handler(|app, shortcut, event| {
                    if event.state != ShortcutState::Pressed || !shortcut.matches(Modifiers::empty(), Code::F8) {
                        return;
                    }
                    let Some(window) = app.get_webview_window("main") else {
                        return;
                    };
                    let Some(current_monitor) = WindowPositioner::monitor_containing_window(&window) else {
                        return;
                    };
                    let Some(next_monitor) = WindowPositioner::next_monitor(&window, &current_monitor) else {
                        return;
                    };
                    let preference = *app.state::<Mutex<WindowSizePreference>>().lock().unwrap();
                    WindowPositioner::fit_to_monitor(&window, &next_monitor, preference);
                })
                .build(),
        )
        .manage(Mutex::new(JavaGatewaySidecar::new()))
        .manage(Arc::new(Mutex::new(CaptureRegionState::default())))
        .invoke_handler(tauri::generate_handler![greet, ping, set_capture_region, get_window_size, set_window_size])
        .setup(|app| {
            app.state::<Mutex<JavaGatewaySidecar>>().lock().unwrap().start();
            let window_size_preference = WindowSizeStore::load(app.handle());
            app.manage(Mutex::new(window_size_preference));
            if let Some(window) = app.get_webview_window("main") {
                WindowPositioner::fit_to_primary_monitor(&window, window_size_preference);
                let clamp_window = window.clone();
                window.on_window_event(move |event| {
                    if let tauri::WindowEvent::Moved(_) = event {
                        if let Some(monitor) = WindowPositioner::monitor_containing_window(&clamp_window) {
                            WindowPositioner::clamp_to_monitor(&clamp_window, &monitor);
                        }
                    }
                });
                let capture_state = app.state::<Arc<Mutex<CaptureRegionState>>>().inner().clone();
                WindowCapturePoller::start(window, capture_state);
            }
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
