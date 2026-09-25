// ---
// Owner: Krinxy <dominic.bechtold@icloud.com>
// Contributors: Krinxy <dominic.bechtold@icloud.com>
// Last modified: 2026-09-26
// ---
use leptos::*;

use crate::handlers::portfolio_handler::PortfolioHandler;

fn format_usd(value: f64) -> String {
    format!("${value:.2}")
}

#[component]
pub fn PortfolioPage() -> impl IntoView {
    let summary = create_resource(|| (), |_| async move { PortfolioHandler::new().get_dashboard_summary().await });
    let holdings = create_resource(|| (), |_| async move { PortfolioHandler::new().get_holdings().await });

    view! {
        <div class="flex h-full flex-col gap-2.5 p-4">
            <div class="flex items-center gap-6 px-1">
                <span class="text-[15px] font-extrabold">"gutla / portfolio"</span>
                {move || summary.get().map(|value| {
                    let count = holdings.get().map(|rows| rows.len()).unwrap_or(0);
                    view! {
                        <span class="font-mono text-xl font-extrabold">{format!("${:.2}", value.portfolio_value)}</span>
                        <span class="font-mono text-[13px] font-bold text-up">{format!("\u{25b2} +{}%", value.change_percent)}</span>
                        <span class="font-mono text-xs text-ink-faint">{format!("{count} holdings")}</span>
                    }
                })}
            </div>

            <div class="min-h-0 grow overflow-y-auto rounded-xl border border-border bg-surface">
                <table class="w-full text-left text-[12px]">
                    <thead>
                        <tr class="border-b border-border text-[10px] uppercase tracking-wide text-ink-faint">
                            <th class="px-3 py-2.5 font-medium">"Asset"</th>
                            <th class="px-3 py-2.5 font-medium">"Quantity"</th>
                            <th class="px-3 py-2.5 font-medium">"Avg entry"</th>
                            <th class="px-3 py-2.5 font-medium">"Current price"</th>
                            <th class="px-3 py-2.5 font-medium">"Market value"</th>
                            <th class="px-3 py-2.5 font-medium">"Unrealized PnL"</th>
                            <th class="px-3 py-2.5 font-medium">"Allocation"</th>
                        </tr>
                    </thead>
                    <tbody>
                        {move || holdings.get().unwrap_or_default().into_iter().map(|holding| {
                            let pnl_color = if holding.unrealized_pnl_percent >= 0.0 { "text-up" } else { "text-down" };
                            let pnl_sign = if holding.unrealized_pnl_percent >= 0.0 { "+" } else { "" };
                            let width = format!("width: {}%", holding.allocation_percent);
                            view! {
                                <tr class="border-b border-border last:border-0">
                                    <td class="px-3 py-2.5">
                                        <div class="font-mono font-bold">{holding.symbol}</div>
                                        <div class="text-[10px] text-ink-faint">{holding.name}</div>
                                    </td>
                                    <td class="px-3 py-2.5 font-mono">{holding.quantity}</td>
                                    <td class="px-3 py-2.5 font-mono">{format_usd(holding.avg_entry_price)}</td>
                                    <td class="px-3 py-2.5 font-mono">{format_usd(holding.current_price)}</td>
                                    <td class="px-3 py-2.5 font-mono font-bold">{format_usd(holding.market_value)}</td>
                                    <td class=format!("px-3 py-2.5 font-mono font-bold {pnl_color}")>
                                        {format!("{pnl_sign}{:.2}%", holding.unrealized_pnl_percent)}
                                    </td>
                                    <td class="px-3 py-2.5">
                                        <div class="flex items-center gap-1.5">
                                            <div class="h-1.5 w-16 overflow-hidden rounded-full bg-surface-2">
                                                <div class="h-full rounded-full bg-accent" style=width></div>
                                            </div>
                                            <span class="font-mono text-ink-faint">{format!("{}%", holding.allocation_percent)}</span>
                                        </div>
                                    </td>
                                </tr>
                            }
                        }).collect_view()}
                    </tbody>
                </table>
            </div>
        </div>
    }
}
