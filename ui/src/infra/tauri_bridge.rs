// ---
// Owner: Krinxy <dominic.bechtold@icloud.com>
// Contributors: Krinxy <dominic.bechtold@icloud.com>
// Last modified: 2026-10-05
// ---
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(js_namespace = ["window", "__TAURI__", "core"], catch, js_name = invoke)]
    async fn invoke_raw(cmd: &str, args: JsValue) -> Result<JsValue, JsValue>;
}

pub struct TauriBridge;

impl TauriBridge {
    pub fn new() -> Self {
        Self
    }

    pub async fn invoke(&self, command: &str, args: JsValue) -> Result<JsValue, JsValue> {
        invoke_raw(command, args).await
    }
}
