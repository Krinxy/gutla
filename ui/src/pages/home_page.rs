// ---
// Owner: Krinxy <dominic.bechtold@icloud.com>
// Contributors: Krinxy <dominic.bechtold@icloud.com>
// Last modified: 2026-10-05
// ---
use leptos::*;

use crate::components::algorithms::algo_badge::AlgoBadge;
use crate::components::dashboard::uptime_panel::UptimePanel;
use crate::components::home::algo_distribution_panel::AlgoDistributionPanel;
use crate::components::home::allocation_donut::AllocationDonut;
use crate::components::home::home_tile::HomeTile;
use crate::components::home::top_algorithms_panel::TopAlgorithmsPanel;
use crate::components::home::value_history_chart::ValueHistoryChart;
use crate::components::layout::page_header::PageHeader;
use crate::handlers::algorithms_handler::AlgorithmsHandler;
use crate::handlers::orders_handler::OrdersHandler;
use crate::handlers::portfolio_handler::PortfolioHandler;
use crate::handlers::signals_handler::SignalsHandler;
use crate::infra::date_format::DateFormat;
use crate::infra::number_format::NumberFormat;

#[component]
pub fn HomePage() -> impl IntoView {
    let summary = create_resource(|| (), |_| async move { PortfolioHandler::new().get_dashboard_summary().await });
    let history = create_resource(|| (), |_| async move { PortfolioHandler::new().get_value_history().await });
    let holdings = create_resource(|| (), |_| async move { PortfolioHandler::new().get_holdings().await });
    let allocation = create_resource(|| (), |_| async move { PortfolioHandler::new().get_allocation().await });
    let performance = create_resource(|| (), |_| async move { AlgorithmsHandler::new().get_algorithm_performance().await });
    let assignments = create_resource(|| (), |_| async move { AlgorithmsHandler::new().get_algorithm_assignments().await });
    let orders = create_resource(|| (), |_| async move { OrdersHandler::new().get_orders().await });
    let ensemble = create_resource(|| (), |_| async move { SignalsHandler::new().get_ensemble_signals().await });

    let history_signal = Signal::derive(move || history.get().unwrap_or_default());
    let holdings_signal = Signal::derive(move || holdings.get().unwrap_or_default());
    let allocation_signal = Signal::derive(move || allocation.get().unwrap_or_default());
    let performance_signal = Signal::derive(move || performance.get().unwrap_or_default());
    let assignments_signal = Signal::derive(move || assignments.get().unwrap_or_default());

    view! {
        <div class="grid h-full grid-cols-[1fr_340px] gap-3 p-4">
            <div class="flex min-h-0 min-w-0 flex-col gap-3">
                <PageHeader title="home">
                    {move || summary.get().map(|value| view! {
                        <span class="font-mono text-xl font-extrabold">{NumberFormat::usd(value.portfolio_value)}</span>
                        <span class="font-mono text-[13px] font-bold text-up">{format!("\u{25b2} {}", NumberFormat::signed_percent(value.change_percent))}</span>
                    })}
                </PageHeader>

                <div class="grid min-h-0 grow basis-0 grid-cols-[1.5fr_1fr] gap-3">
                    <div class="glass-card flex min-h-0 flex-col rounded-2xl p-3.5">
                        <div class="mb-2 text-[11px] font-bold uppercase tracking-wide text-ink-soft">"Portfolio value over time"</div>
                        <div class="min-h-0 grow"><ValueHistoryChart points=history_signal/></div>
                    </div>
                    <div class="glass-card flex min-h-0 flex-col rounded-2xl p-3.5">
                        <div class="mb-2 text-[11px] font-bold uppercase tracking-wide text-ink-soft">"Allocation by asset class"</div>
                        <div class="min-h-0 grow"><AllocationDonut slices=allocation_signal holdings=holdings_signal/></div>
                    </div>
                </div>

                <div class="grid h-[200px] shrink-0 grid-cols-4 gap-3">
                    <HomeTile href="/algo-performance" title="Algo performance" icon_kind="activity">
                        {move || performance.get().unwrap_or_default().into_iter().take(4).map(|row| {
                            let color = if row.return_percent >= 0.0 { "text-up" } else { "text-down" };
                            view! {
                                <div class="flex items-center justify-between">
                                    <span class="font-mono text-[12px] font-bold">{row.code}</span>
                                    <span class=format!("font-mono text-[12px] font-bold {color}")>{NumberFormat::signed_percent(row.return_percent)}</span>
                                </div>
                            }
                        }).collect_view()}
                    </HomeTile>
                    <HomeTile href="/algo-mapping" title="Algo mapping" icon_kind="layers">
                        {move || assignments.get().unwrap_or_default().into_iter().take(4).map(|assignment| {
                            let code = assignment.components.iter().map(|component| component.code.as_str()).collect::<Vec<_>>().join("+");
                            view! {
                                <div class="flex flex-col gap-0.5">
                                    <span class="text-[10px] capitalize text-ink-faint">{assignment.scope_label}</span>
                                    <AlgoBadge code=code/>
                                </div>
                            }
                        }).collect_view()}
                    </HomeTile>
                    <HomeTile href="/orders" title="Orders" icon_kind="list">
                        {move || orders.get().unwrap_or_default().into_iter().take(3).map(|order| {
                            let is_buy = order.side == "BUY";
                            let side_class = if is_buy { "rounded-md bg-up-bg px-1.5 py-0.5 text-[9px] font-bold text-up" } else { "rounded-md bg-down-bg px-1.5 py-0.5 text-[9px] font-bold text-down" };
                            view! {
                                <div class="flex items-center justify-between gap-2 border-b border-border pb-1.5 last:border-0 last:pb-0">
                                    <div class="flex min-w-0 flex-col gap-0.5">
                                        <div class="flex items-center gap-1.5">
                                            <span class="truncate font-mono text-[12px] font-bold">{order.symbol}</span>
                                            <span class=side_class>{order.side}</span>
                                        </div>
                                        <span class="font-mono text-[10px] text-ink-faint">{format!("{} @ {}", order.quantity, NumberFormat::usd(order.price))}</span>
                                    </div>
                                    <div class="flex shrink-0 flex-col items-end gap-0.5">
                                        <span class="font-mono text-[10px] text-ink-faint">{DateFormat::short_datetime(&order.time)}</span>
                                        <AlgoBadge code=order.algo_code/>
                                    </div>
                                </div>
                            }
                        }).collect_view()}
                    </HomeTile>
                    <HomeTile href="/uncertain-signals" title="Unsure signals" icon_kind="alert">
                        {move || {
                            let all = ensemble.get().unwrap_or_default();
                            let uncertain: Vec<_> = all.iter().filter(|signal| signal.combined_confidence() < SignalsHandler::UNCERTAIN_THRESHOLD).cloned().collect();
                            let count = uncertain.len();
                            let total = all.len();
                            view! {
                                <div class="font-mono text-[26px] font-extrabold leading-none">{count}<span class="text-[13px] text-ink-faint">{format!(" / {total}")}</span></div>
                                <div class="text-[10px] text-ink-faint">{format!("below {:.0}% combined confidence", SignalsHandler::UNCERTAIN_THRESHOLD * 100.0)}</div>
                                {uncertain.into_iter().take(2).map(|signal| view! {
                                    <div class="flex items-center justify-between">
                                        <span class="font-mono text-[11px] font-bold">{signal.symbol.clone()}</span>
                                        <span class="font-mono text-[11px] text-ink-faint">{format!("{:.0}%", signal.combined_confidence() * 100.0)}</span>
                                    </div>
                                }).collect_view()}
                            }
                        }}
                    </HomeTile>
                </div>

                <div class="grid h-[72px] shrink-0 grid-cols-2 gap-3">
                    <UptimePanel service="java"/>
                    <UptimePanel service="python"/>
                </div>
            </div>

            <div class="flex h-full min-h-0 flex-col gap-3">
                <TopAlgorithmsPanel performance=performance_signal holdings=holdings_signal/>
                <AlgoDistributionPanel assignments=assignments_signal/>
            </div>
        </div>
    }
}
