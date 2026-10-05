// ---
// Owner: Krinxy <dominic.bechtold@icloud.com>
// Contributors: Krinxy <dominic.bechtold@icloud.com>
// Last modified: 2026-10-05
// ---
use crate::infra::tauri_bridge::TauriBridge;

#[derive(serde::Serialize)]
struct CaptureRectArgs {
    top: f64,
    left: f64,
    width: f64,
    height: f64,
}

#[derive(serde::Serialize)]
struct SetCaptureRegionArgs {
    #[serde(rename = "captureAll")]
    capture_all: bool,
    rect: Option<CaptureRectArgs>,
}

pub struct WindowCaptureReporter;

impl WindowCaptureReporter {
    pub fn new() -> Self {
        Self
    }

    fn element_rect(&self, selector: &str) -> Option<CaptureRectArgs> {
        let window = web_sys::window()?;
        let document = window.document()?;
        let element = document.query_selector(selector).ok()??;
        let rect = element.get_bounding_client_rect();
        Some(CaptureRectArgs { top: rect.top(), left: rect.left(), width: rect.width(), height: rect.height() })
    }

    pub fn report(&self, capture_all: bool, selector: &str) {
        let rect = if capture_all { None } else { self.element_rect(selector) };
        let args = SetCaptureRegionArgs { capture_all, rect };
        let Ok(js_args) = serde_wasm_bindgen::to_value(&args) else {
            return;
        };
        wasm_bindgen_futures::spawn_local(async move {
            let _ = TauriBridge::new().invoke("set_capture_region", js_args).await;
        });
    }
}
