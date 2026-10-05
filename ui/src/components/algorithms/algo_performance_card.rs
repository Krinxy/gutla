// ---
// Owner: Krinxy <dominic.bechtold@icloud.com>
// Contributors: Krinxy <dominic.bechtold@icloud.com>
// Last modified: 2026-10-05
// ---
use leptos::*;
use leptos_router::*;

use crate::handlers::algorithms_handler::{AlgorithmStatus, AlgorithmsHandler, RankedAlgorithm};
use crate::icons::Icon;
use crate::infra::number_format::NumberFormat;

fn status_badge(status: &AlgorithmStatus) -> (&'static str, &'static str) {
    match status {
        AlgorithmStatus::Active => ("active", "bg-up-bg text-up"),
        AlgorithmStatus::Idle => ("idle", "bg-surface-2 text-ink-faint"),
        AlgorithmStatus::Failed => ("failed", "bg-down-bg text-down"),
    }
}

#[component]
pub fn AlgoPerformanceCard(ranked: RankedAlgorithm) -> impl IntoView {
    let row = ranked.performance.clone();
    let positive = row.return_percent >= 0.0;
    let return_color = if positive { "text-up" } else { "text-down" };
    let (status_label, status_class) = status_badge(&row.status);
    let elevated_risk = AlgorithmsHandler::is_elevated_risk(&row);
    let detail_href = format!("/algorithms?algo={}", row.name);
    let pnl_usd = ranked.pnl_usd();

    view! {
        <div class="flex flex-col gap-3 rounded-2xl border border-border bg-surface p-4">
            <div class="flex items-start justify-between">
                <div>
                    <div class="flex items-center gap-2">
                        <span class="font-mono text-[13px] font-bold">{row.code.clone()}</span>
                        <span class=format!("rounded-full px-2 py-0.5 text-[10px] font-bold {status_class}")>{status_label}</span>
                    </div>
                    <A href=detail_href.clone() class="mt-0.5 block text-[11px] text-ink-faint hover:text-ink hover:underline">{row.name.clone()}</A>
                </div>
                <span class="rounded-full bg-surface-2 px-2 py-0.5 text-[10px] font-bold text-ink-soft">{row.category.clone()}</span>
            </div>

            <div class="flex items-baseline gap-3">
                <div class="flex items-baseline gap-2">
                    <span class=format!("font-mono text-2xl font-extrabold {return_color}")>{NumberFormat::signed_percent(row.return_percent)}</span>
                    <span class="text-[11px] text-ink-faint">"total return"</span>
                </div>
                {if ranked.managed_value.abs() > 0.5 {
                    view! {
                        <div class="flex items-baseline gap-1.5">
                            <span class=format!("font-mono text-[13px] font-bold {return_color}")>{NumberFormat::signed_compact_usd(pnl_usd)}</span>
                            <span class="text-[10px] text-ink-faint">"est. P&L"</span>
                        </div>
                    }.into_view()
                } else {
                    view! { <span class="text-[11px] text-ink-faint">"no live capital assigned"</span> }.into_view()
                }}
            </div>

            <div class="grid grid-cols-3 gap-y-2.5 rounded-xl bg-surface-2 p-3">
                <div>
                    <div class="font-mono text-[13px] font-bold">{format!("{:.1}", row.sharpe)}</div>
                    <div class="text-[9px] uppercase tracking-wide text-ink-faint">"sharpe"</div>
                </div>
                <div>
                    <div class="font-mono text-[13px] font-bold">{format!("{:.1}", row.sortino)}</div>
                    <div class="text-[9px] uppercase tracking-wide text-ink-faint">"sortino"</div>
                </div>
                <div>
                    <div class="font-mono text-[13px] font-bold">{format!("{:.1}x", row.profit_factor)}</div>
                    <div class="text-[9px] uppercase tracking-wide text-ink-faint">"profit factor"</div>
                </div>
                <div>
                    <div class="font-mono text-[13px] font-bold text-down">{format!("-{:.1}%", row.max_drawdown_percent)}</div>
                    <div class="text-[9px] uppercase tracking-wide text-ink-faint">"max drawdown"</div>
                </div>
                <div>
                    <div class="font-mono text-[13px] font-bold">{format!("{:.0}%", row.hit_rate_percent)}</div>
                    <div class="text-[9px] uppercase tracking-wide text-ink-faint">"win rate"</div>
                </div>
                <div>
                    <div class="font-mono text-[13px] font-bold">{row.trades}</div>
                    <div class="text-[9px] uppercase tracking-wide text-ink-faint">"trades"</div>
                </div>
            </div>

            <div class="flex items-center justify-between text-[11px]">
                <div class="flex items-center gap-3">
                    <span class="text-ink-faint">{format!("avg confidence {:.0}%", row.avg_confidence_percent)}</span>
                    <span class="text-ink-faint">{format!("{} outliers", row.outlier_trades)}</span>
                </div>
                {elevated_risk.then(|| view! {
                    <span class="rounded-full bg-down-bg px-2 py-0.5 text-[10px] font-bold text-down">"elevated risk"</span>
                })}
            </div>

            <A href=detail_href class="flex items-center gap-1 self-start text-[11px] font-medium text-ink-soft hover:text-ink">
                "details"
                <Icon kind="chevron-right" size=11/>
            </A>
        </div>
    }
}
