// ---
// Owner: Krinxy <dominic.bechtold@icloud.com>
// Contributors: Krinxy <dominic.bechtold@icloud.com>
// Last modified: 2026-09-26
// ---
use leptos::*;

use crate::components::dashboard::order_book_panel::OrderBookPanel;
use crate::components::markets::market_chart_panel::MarketChartPanel;
use crate::components::markets::market_watchlist::MarketWatchlist;
use crate::handlers::markets_handler::MarketsHandler;

#[component]
pub fn MarketsPage() -> impl IntoView {
    let symbol = create_rw_signal("BTC/USDT".to_string());
    let ticker = create_resource(
        move || symbol.get(),
        |symbol| async move { MarketsHandler::new().get_market_ticker(&symbol).await },
    );

    view! {
        <div class="flex h-full flex-col gap-2.5 p-4">
            {move || ticker.get().map(|value| {
                let color = if value.positive { "text-up" } else { "text-down" };
                view! {
                    <div class="flex items-center gap-6 px-1">
                        <div class="flex items-center gap-2">
                            <div class="h-[22px] w-[22px] rounded-full bg-[#f0b429]"></div>
                            <span class="text-[15px] font-extrabold">{symbol.get()}</span>
                        </div>
                        <span class="font-mono text-xl font-extrabold">{value.price}</span>
                        <span class=format!("font-mono text-[13px] font-bold {color}")>{value.change_percent}</span>
                        <span class="font-mono text-xs text-ink-faint">{format!("24h vol {}", value.volume_24h)}</span>
                        <span class="font-mono text-xs text-ink-faint">{format!("high {}", value.high_24h)}</span>
                        <span class="font-mono text-xs text-ink-faint">{format!("low {}", value.low_24h)}</span>
                    </div>
                }
            })}

            <div class="grid min-h-0 grow grid-cols-[280px_2.4fr_1fr] gap-2">
                <MarketWatchlist selected_symbol=symbol on_select_symbol=Callback::new(move |value| symbol.set(value))/>
                <MarketChartPanel symbol=symbol/>
                <OrderBookPanel symbol=symbol/>
            </div>
        </div>
    }
}
