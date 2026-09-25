// ---
// Owner: Krinxy <dominic.bechtold@icloud.com>
// Contributors: Krinxy <dominic.bechtold@icloud.com>
// Last modified: 2026-09-26
// ---
use leptos::*;

use crate::components::dashboard::order_book_panel::OrderBookPanel;
use crate::components::dashboard::positions_panel::PositionsPanel;
use crate::components::dashboard::price_chart::PriceChart;
use crate::components::dashboard::signals_panel::SignalsPanel;
use crate::components::dashboard::uptime_panel::UptimePanel;
use crate::handlers::portfolio_handler::PortfolioHandler;

fn format_compact_usd(value: f64) -> String {
    format!("${:.1}M", value / 1_000_000.0)
}

#[component]
pub fn DashboardPage() -> impl IntoView {
    let summary = create_resource(|| (), |_| async move { PortfolioHandler::new().get_dashboard_summary().await });

    view! {
        <div class="flex h-full flex-col gap-2.5 p-4">
            <div class="flex items-center gap-6 px-1">
                <span class="text-[15px] font-extrabold">"gutla / dashboard"</span>
                {move || summary.get().map(|value| view! {
                    <span class="font-mono text-xl font-extrabold">{format!("${:.2}", value.portfolio_value)}</span>
                    <span class="font-mono text-[13px] font-bold text-up">{format!("\u{25b2} +{}%", value.change_percent)}</span>
                    <span class="font-mono text-xs text-ink-faint">{format!("24h vol {}", format_compact_usd(value.volume_24h))}</span>
                    <span class="font-mono text-xs text-ink-faint">{format!("positions {}", value.open_positions_count)}</span>
                    <span class="font-mono text-xs text-ink-faint">{format!("win rate {}%", value.win_rate_percent)}</span>
                })}
                <div class="grow"></div>
                <span class="flex items-center gap-1.5 text-[11px] text-up">
                    <span class="h-1.5 w-1.5 rounded-full bg-up"></span>
                    "java up"
                </span>
            </div>

            <div class="grid min-h-0 grow grid-cols-[2fr_1fr_1fr] grid-rows-[1fr_1fr_0.9fr] gap-2">
                <div class="col-span-2 row-span-2 rounded-xl border border-border bg-surface p-3">
                    <PriceChart symbol=Signal::derive(|| "BTCUSDT".to_string())/>
                </div>
                <div class="col-start-3 row-span-2">
                    <OrderBookPanel/>
                </div>
                <div class="col-start-1 row-start-3">
                    <PositionsPanel/>
                </div>
                <div class="col-start-2 row-start-3">
                    <SignalsPanel/>
                </div>
                <div class="col-start-3 row-start-3">
                    <UptimePanel/>
                </div>
            </div>
        </div>
    }
}
