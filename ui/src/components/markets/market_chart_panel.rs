// ---
// Owner: Krinxy <dominic.bechtold@icloud.com>
// Contributors: Krinxy <dominic.bechtold@icloud.com>
// Last modified: 2026-09-26
// ---
use leptos::*;

use crate::components::dashboard::price_chart::PriceChart;
use crate::components::markets::drawing_canvas::DrawingCanvas;
use crate::components::markets::drawing_toolbar::{DrawingTool, DrawingToolbar};

#[component]
pub fn MarketChartPanel(#[prop(into)] symbol: Signal<String>) -> impl IntoView {
    let tool = create_rw_signal(DrawingTool::Cursor);

    view! {
        <div class="flex h-full rounded-xl border border-border bg-surface p-2.5">
            <DrawingToolbar tool=tool/>
            <div class="relative min-w-0 grow">
                <PriceChart symbol=symbol/>
                <DrawingCanvas tool=tool/>
            </div>
        </div>
    }
}
