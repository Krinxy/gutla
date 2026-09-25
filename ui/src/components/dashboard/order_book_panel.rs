// ---
// Owner: Krinxy <dominic.bechtold@icloud.com>
// Contributors: Krinxy <dominic.bechtold@icloud.com>
// Last modified: 2026-09-26
// ---
use leptos::*;

use crate::handlers::order_book_handler::{OrderBook, OrderBookHandler, OrderBookRow};

#[component]
pub fn OrderBookPanel(
    #[prop(into, default = Signal::derive(|| "BTCUSDT".to_string()))] symbol: Signal<String>,
) -> impl IntoView {
    let order_book = create_resource(
        move || symbol.get(),
        |symbol| async move { OrderBookHandler::new().get_order_book(&symbol).await },
    );

    let render_row = |row: OrderBookRow, side: &'static str| {
        let color = if side == "ask" { "text-down" } else { "text-up" };
        let bar_color = if side == "ask" { "bg-down-bg" } else { "bg-up-bg" };
        let width = format!("width: {}%", row.depth_percent);
        view! {
            <div class="relative flex justify-between px-0.5 py-0.5 text-[11px]">
                <div class=format!("absolute inset-0 {bar_color}") style=width></div>
                <span class=format!("relative font-mono {color}")>{row.price}</span>
                <span class="relative font-mono text-ink-soft">{row.size}</span>
            </div>
        }
    };

    view! {
        <div class="h-full min-h-0 rounded-xl border border-border bg-surface p-2.5">
            {move || match order_book.get() {
                None => view! { <div class="h-full"></div> }.into_view(),
                Some(OrderBook { last_price, asks, bids, watch_rows }) => view! {
                    <div class="flex h-full min-h-0 flex-col">
                        <div class="mb-1 text-[10px] text-ink-faint">"Order book"</div>
                        <div class="flex flex-col-reverse gap-px">
                            {asks.into_iter().map(|row| render_row(row, "ask")).collect_view()}
                        </div>
                        <div class="py-1.5 text-center font-mono text-xs font-extrabold">{last_price}</div>
                        <div class="flex flex-col gap-px">
                            {bids.into_iter().map(|row| render_row(row, "bid")).collect_view()}
                        </div>
                        <div class="grow"></div>
                        <div class="mt-1 flex flex-col gap-0.5 border-t border-border pt-1.5">
                            {watch_rows.into_iter().map(|row| {
                                let color = if row.positive { "text-up" } else { "text-down" };
                                view! {
                                    <div class="flex justify-between text-[11px]">
                                        <span class="text-ink-soft">{row.symbol}</span>
                                        <span class=format!("font-mono {color}")>{row.change_percent}</span>
                                    </div>
                                }
                            }).collect_view()}
                        </div>
                    </div>
                }.into_view(),
            }}
        </div>
    }
}
