// ---
// Owner: Krinxy <dominic.bechtold@icloud.com>
// Contributors: Krinxy <dominic.bechtold@icloud.com>
// Last modified: 2026-10-05
// ---
use std::rc::Rc;

use leptos::html::Div;
use leptos::*;
use wasm_bindgen::prelude::*;

use crate::app::ChartColorSignal;
use crate::handlers::candles_handler::CandlesHandler;

#[wasm_bindgen(module = "/src/js/chart_interop.js")]
extern "C" {
    #[wasm_bindgen(js_name = mount_price_chart)]
    fn mount_price_chart(container: &web_sys::HtmlElement, up_color: &str, down_color: &str) -> ChartHandle;

    type ChartHandle;

    #[wasm_bindgen(method, js_name = setData)]
    fn set_data(this: &ChartHandle, candles: JsValue, volume: JsValue);

    #[wasm_bindgen(method, js_name = applyColors)]
    fn apply_colors(this: &ChartHandle, up_color: &str, down_color: &str);

    #[wasm_bindgen(method)]
    fn remove(this: &ChartHandle);
}

#[component]
pub fn PriceChart(#[prop(into)] symbol: Signal<String>) -> impl IntoView {
    let container_ref = create_node_ref::<Div>();
    let ChartColorSignal(up_color, down_color) = use_context::<ChartColorSignal>().expect("ChartColorSignal provided by App");

    let handle_signal: RwSignal<Option<Rc<ChartHandle>>> = create_rw_signal(None);

    create_effect(move |_| {
        let symbol_value = symbol.get();
        let Some(container) = container_ref.get() else {
            return;
        };
        let handle = Rc::new(mount_price_chart(&container, &up_color.get_untracked(), &down_color.get_untracked()));
        let handle_for_fetch = Rc::clone(&handle);
        handle_signal.set(Some(Rc::clone(&handle)));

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

    create_effect(move |_| {
        let up = up_color.get();
        let down = down_color.get();
        if let Some(handle) = handle_signal.get_untracked() {
            handle.apply_colors(&up, &down);
        }
    });

    view! { <div node_ref=container_ref class="isolate h-full w-full"></div> }
}
