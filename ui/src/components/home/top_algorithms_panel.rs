// ---
// Owner: Krinxy <dominic.bechtold@icloud.com>
// Contributors: Krinxy <dominic.bechtold@icloud.com>
// Last modified: 2026-10-05
// ---
use leptos::*;

use crate::handlers::algorithms_handler::{AlgorithmPerformance, AlgorithmsHandler};
use crate::handlers::portfolio_handler::Holding;
use crate::infra::number_format::NumberFormat;

#[component]
pub fn TopAlgorithmsPanel(#[prop(into)] performance: Signal<Vec<AlgorithmPerformance>>, #[prop(into)] holdings: Signal<Vec<Holding>>) -> impl IntoView {
    let ranked = move || AlgorithmsHandler::rank_by_managed_value(performance.get(), &holdings.get());

    view! {
        <div class="glass-card flex min-h-0 flex-col rounded-2xl p-3.5">
            <span class="mb-2.5 text-[11px] font-bold uppercase tracking-wide text-ink-soft">"Top algorithms"</span>
            <div class="flex min-h-0 grow flex-col gap-1.5 overflow-y-auto">
                {move || ranked().into_iter().enumerate().map(|(index, row)| {
                    let color = if row.performance.return_percent >= 0.0 { "text-up" } else { "text-down" };
                    view! {
                        <div class="flex items-center gap-2 rounded-xl border border-border bg-surface-2 px-2.5 py-2">
                            <span class="w-3.5 shrink-0 font-mono text-[10px] font-bold text-ink-faint">{format!("{}", index + 1)}</span>
                            <div class="flex min-w-0 grow flex-col">
                                <span class="truncate text-[12px] font-bold">{row.performance.name}</span>
                                <span class="font-mono text-[10px] text-ink-faint">{row.performance.code}</span>
                            </div>
                            <div class="flex shrink-0 flex-col items-end">
                                <span class=format!("font-mono text-[12px] font-bold {color}")>{NumberFormat::signed_percent(row.performance.return_percent)}</span>
                                <span class="font-mono text-[10px] text-ink-faint">{format!("manages {}", NumberFormat::compact_usd(row.managed_value))}</span>
                            </div>
                        </div>
                    }
                }).collect_view()}
            </div>
        </div>
    }
}
