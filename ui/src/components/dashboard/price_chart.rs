// ---
// Owner: Krinxy <dominic.bechtold@icloud.com>
// Contributors: Krinxy <dominic.bechtold@icloud.com>
// Last modified: 2026-09-26
// ---
use std::rc::Rc;

use leptos::html::Div;
use leptos::*;
use wasm_bindgen::prelude::*;

use crate::handlers::candles_handler::CandlesHandler;

#[wasm_bindgen(module = "/src/js/chart_interop.js")]
extern "C" {
    #[wasm_bindgen(js_name = mount_price_chart)]
    fn mount_price_chart(container: &web_sys::HtmlElement) -> ChartHandle;

    type ChartHandle;

    #[wasm_bindgen(method, js_name = setData)]
    fn set_data(this: &ChartHandle, candles: JsValue, volume: JsValue);

    #[wasm_bindgen(method)]
    fn remove(this: &ChartHandle);
}

#[component]
pub fn PriceChart(#[prop(into)] symbol: Signal<String>) -> impl IntoView {
    let container_ref = create_node_ref::<Div>();

    create_effect(move |_| {
        let symbol_value = symbol.get();
        let Some(container) = container_ref.get() else {
            return;
        };
        let handle = Rc::new(mount_price_chart(&container));
        let handle_for_fetch = Rc::clone(&handle);

        wasm_bindgen_futures::spawn_local(async move {
            let series = CandlesHandler::new().get_candles(&symbol_value).await;
            let candles_js = serde_wasm_bindgen::to_value(&series.candles).unwrap_or(JsValue::NULL);
            let volume_js = serde_wasm_bindgen::to_value(&series.volume).unwrap_or(JsValue::NULL);
            handle_for_fetch.set_data(candles_js, volume_js);
        });

        on_cleanup(move || {
            handle.remove();
        });
    });

    view! { <div node_ref=container_ref class="isolate h-full w-full"></div> }
}
