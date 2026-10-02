// ---
// Owner: Krinxy <dominic.bechtold@icloud.com>
// Contributors: Krinxy <dominic.bechtold@icloud.com>
// Last modified: 2026-10-02
// ---
use leptos::*;
use leptos_router::*;

use crate::components::layout::page_header::PageHeader;
use crate::handlers::algorithms_handler::{AlgorithmStatus, AlgorithmsHandler};
use crate::infra::number_format::NumberFormat;

#[component]
pub fn AlgoPerformancePage() -> impl IntoView {
    let performance = create_resource(|| (), |_| async move { AlgorithmsHandler::new().get_algorithm_performance().await });

    view! {
        <div class="flex h-full flex-col gap-3 p-4">
            <PageHeader title="Algo performance" subtitle="Return, hit rate and Sharpe per algorithm \u{2014} codes are what orders and signals refer to"/>
            <div class="glass-card min-h-0 grow overflow-y-auto rounded-2xl p-4">
                <table class="w-full text-left text-[12px]">
                    <thead>
                        <tr class="border-b border-border text-[10px] uppercase tracking-wide text-ink-faint">
                            <th class="px-3 py-2.5 font-medium">"Code"</th>
                            <th class="px-3 py-2.5 font-medium">"Algorithm"</th>
                            <th class="px-3 py-2.5 font-medium">"Category"</th>
                            <th class="px-3 py-2.5 font-medium">"Status"</th>
                            <th class="w-[260px] px-3 py-2.5 font-medium">"Return"</th>
                            <th class="px-3 py-2.5 font-medium">"Hit rate"</th>
                            <th class="px-3 py-2.5 font-medium">"Sharpe"</th>
                            <th class="px-3 py-2.5 font-medium">"Trades"</th>
                        </tr>
                    </thead>
                    <tbody>
                        {move || {
                            let rows = performance.get().unwrap_or_default();
                            let max = rows.iter().map(|row| row.return_percent.abs()).fold(1.0, f64::max);
                            rows.into_iter().map(|row| {
                                let positive = row.return_percent >= 0.0;
                                let text_color = if positive { "text-up" } else { "text-down" };
                                let bar_color = if positive { "bg-up" } else { "bg-down" };
                                let width = format!("width: {:.1}%", row.return_percent.abs() / max * 100.0);
                                let status = match row.status {
                                    AlgorithmStatus::Active => ("active", "text-up"),
                                    AlgorithmStatus::Idle => ("idle", "text-ink-faint"),
                                    AlgorithmStatus::Failed => ("failed", "text-down"),
                                };
                                view! {
                                    <tr class="border-b border-border last:border-0">
                                        <td class="px-3 py-3 font-mono font-bold">{row.code}</td>
                                        <td class="px-3 py-3 font-mono text-ink-soft">{row.name}</td>
                                        <td class="px-3 py-3">{row.category}</td>
                                        <td class=format!("px-3 py-3 font-bold {}", status.1)>{status.0}</td>
                                        <td class="px-3 py-3">
                                            <div class="flex items-center gap-2">
                                                <div class="h-1.5 w-[150px] overflow-hidden rounded-full bg-surface-2">
                                                    <div class=format!("h-full rounded-full {bar_color}") style=width></div>
                                                </div>
                                                <span class=format!("font-mono font-bold {text_color}")>{NumberFormat::signed_percent(row.return_percent)}</span>
                                            </div>
                                        </td>
                                        <td class="px-3 py-3 font-mono">{format!("{:.0}%", row.hit_rate_percent)}</td>
                                        <td class="px-3 py-3 font-mono">{format!("{:.1}", row.sharpe)}</td>
                                        <td class="px-3 py-3 font-mono">{row.trades}</td>
                                    </tr>
                                }
                            }).collect_view()
                        }}
                    </tbody>
                </table>
                <div class="mt-4 flex gap-4 text-[11px]">
                    <A href="/algorithms" class="font-medium text-ink-soft hover:text-ink">"algorithm manifests \u{2192}"</A>
                    <A href="/algo-mapping" class="font-medium text-ink-soft hover:text-ink">"which algo trades what \u{2192}"</A>
                </div>
            </div>
        </div>
    }
}
