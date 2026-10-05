// ---
// Owner: Krinxy <dominic.bechtold@icloud.com>
// Contributors: Krinxy <dominic.bechtold@icloud.com>
// Last modified: 2026-10-05
// ---
use serde::{Deserialize, Serialize};
use wasm_bindgen::JsValue;

use crate::infra::tauri_bridge::TauriBridge;

#[derive(Clone, Copy, Serialize, Deserialize)]
pub struct WindowSize {
    pub width: u32,
    pub height: u32,
}

#[derive(Serialize)]
struct SetWindowSizeArgs {
    width: u32,
    height: u32,
}

pub struct WindowSizeHandler;

impl WindowSizeHandler {
    pub fn new() -> Self {
        Self
    }

    pub async fn get_size(&self) -> Option<WindowSize> {
        let response = TauriBridge::new().invoke("get_window_size", JsValue::UNDEFINED).await.ok()?;
        serde_wasm_bindgen::from_value(response).ok()
    }

    pub async fn set_size(&self, width: u32, height: u32) {
        let Ok(args) = serde_wasm_bindgen::to_value(&SetWindowSizeArgs { width, height }) else {
            return;
        };
        let _ = TauriBridge::new().invoke("set_window_size", args).await;
    }
}
