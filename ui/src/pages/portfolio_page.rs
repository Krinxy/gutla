// ---
// Owner: Krinxy <dominic.bechtold@icloud.com>
// Contributors: Krinxy <dominic.bechtold@icloud.com>
// Last modified: 2026-10-05
// ---
use leptos::*;

use crate::components::algorithms::algo_badge::AlgoBadge;
use crate::components::home::value_history_chart::ValueHistoryChart;
use crate::components::layout::page_header::PageHeader;
use crate::handlers::portfolio_handler::{Holding, PortfolioHandler};
use crate::infra::number_format::NumberFormat;

fn pnl_cell_class(percent: f64) -> &'static str {
    if percent >= 10.0 {
        "bg-up-bg px-3 py-2.5 font-mono font-bold text-up"
    } else if percent >= 0.0 {
        "px-3 py-2.5 font-mono font-bold text-up"
    } else if percent > -5.0 {
        "px-3 py-2.5 font-mono font-bold text-down"
    } else {
        "bg-down-bg px-3 py-2.5 font-mono font-bold text-down"
    }
}

fn day_cell_class(percent: f64) -> &'static str {
    if percent >= 0.0 {
        "px-3 py-2.5 font-mono text-up"
    } else {
        "px-3 py-2.5 font-mono text-down"
    }
}

fn invested(holding: &Holding) -> f64 {
    holding.quantity * holding.avg_entry_price
}

fn day_change_usd(holding: &Holding) -> f64 {
    holding.market_value - holding.market_value / (1.0 + holding.day_change_percent / 100.0)
}

fn kpi(label: &'static str, value: String, color: &'static str) -> impl IntoView {
    view! {
        <div class="glass-card rounded-2xl p-3.5">
            <div class="text-[10px] uppercase tracking-wide text-ink-faint">{label}</div>
            <div class=format!("mt-1 font-mono text-xl font-extrabold {color}")>{value}</div>
        </div>
    }
}

#[component]
pub fn PortfolioPage() -> impl IntoView {
    let holdings = create_resource(|| (), |_| async move { PortfolioHandler::new().get_holdings().await });
    let history = create_resource(|| (), |_| async move { PortfolioHandler::new().get_value_history().await });
    let attribution = create_resource(|| (), |_| async move { PortfolioHandler::new().get_value_attribution().await });
    let history_signal = Signal::derive(move || history.get().unwrap_or_default());
    let attribution_signal = Signal::derive(move || attribution.get().unwrap_or_default());

    let totals = move || {
        let rows = holdings.get().unwrap_or_default();
        let value: f64 = rows.iter().map(|row| row.market_value).sum();
        let cost: f64 = rows.iter().map(invested).sum();
        let day: f64 = rows.iter().map(day_change_usd).sum();
        (value, cost, day)
    };

    let groups = move || {
        let rows = holdings.get().unwrap_or_default();
        let mut categories: Vec<String> = Vec::new();
        for row in &rows {
            if !categories.contains(&row.category) {
                categories.push(row.category.clone());
            }
        }
        categories
            .into_iter()
            .map(|category| {
                let members: Vec<Holding> = rows.iter().filter(|row| row.category == category).cloned().collect();
                (category, members)
            })
            .collect::<Vec<_>>()
    };

    view! {
        <div class="flex h-full flex-col gap-3 p-4">
            <PageHeader title="portfolio"/>

            <div class="grid grid-cols-4 gap-3">
                {move || {
                    let (value, cost, day) = totals();
                    let pnl = value - cost;
                    let pnl_percent = if cost > 0.0 { pnl / cost * 100.0 } else { 0.0 };
                    let pnl_color = if pnl >= 0.0 { "text-up" } else { "text-down" };
                    let day_color = if day >= 0.0 { "text-up" } else { "text-down" };
                    view! {
                        {kpi("Total value", NumberFormat::usd(value), "")}
                        {kpi("Invested", NumberFormat::usd(cost), "")}
                        {kpi("Unrealized P&L", format!("{} ({})", NumberFormat::signed_usd(pnl), NumberFormat::signed_percent(pnl_percent)), pnl_color)}
                        {kpi("Today", NumberFormat::signed_usd(day), day_color)}
                    }
                }}
            </div>

            <div class="glass-card h-[220px] shrink-0 rounded-2xl p-3.5">
                <div class="mb-2 flex items-center justify-between">
                    <span class="text-[11px] font-bold uppercase tracking-wide text-ink-soft">"Value over time"</span>
                    <span class="text-[10px] text-ink-faint">"click a point to see what moved it"</span>
                </div>
                <div class="h-[160px]"><ValueHistoryChart points=history_signal attribution=attribution_signal/></div>
            </div>

            <div class="glass-card min-h-0 grow overflow-y-auto rounded-2xl p-4">
                <table class="w-full text-left text-[12px]">
                    <thead>
                        <tr class="border-b border-border text-[10px] uppercase tracking-wide text-ink-faint">
                            <th class="px-3 py-2.5 font-medium">"Asset"</th>
                            <th class="px-3 py-2.5 font-medium">"Quantity"</th>
                            <th class="px-3 py-2.5 font-medium">"Invested"</th>
                            <th class="px-3 py-2.5 font-medium">"Value"</th>
                            <th class="px-3 py-2.5 font-medium">"P&L"</th>
                            <th class="px-3 py-2.5 font-medium">"P&L %"</th>
                            <th class="px-3 py-2.5 font-medium">"Today"</th>
                            <th class="px-3 py-2.5 font-medium">"Share"</th>
                            <th class="px-3 py-2.5 font-medium">"Algo"</th>
                        </tr>
                    </thead>
                    <tbody>
                        {move || groups().into_iter().map(|(category, members)| {
                            let group_value: f64 = members.iter().map(|row| row.market_value).sum();
                            let group_cost: f64 = members.iter().map(invested).sum();
                            let group_pnl = group_value - group_cost;
                            let group_percent = if group_cost > 0.0 { group_pnl / group_cost * 100.0 } else { 0.0 };
                            let group_share: f64 = members.iter().map(|row| row.allocation_percent).sum();
                            view! {
                                <tr class="bg-surface-2">
                                    <td class="px-3 py-2 font-bold" colspan="3">{format!("{}  \u{b7}  {} position(s)", PortfolioHandler::category_label(&category), members.len())}</td>
                                    <td class="px-3 py-2 font-mono font-bold">{NumberFormat::usd(group_value)}</td>
                                    <td class="px-3 py-2 font-mono font-bold">{NumberFormat::signed_usd(group_pnl)}</td>
                                    <td class=pnl_cell_class(group_percent)>{NumberFormat::signed_percent(group_percent)}</td>
                                    <td class="px-3 py-2"></td>
                                    <td class="px-3 py-2 font-mono font-bold">{format!("{group_share:.1}%")}</td>
                                    <td class="px-3 py-2"></td>
                                </tr>
                                {members.into_iter().map(|holding| {
                                    let pnl = holding.market_value - invested(&holding);
                                    let share_width = format!("width: {:.1}%", holding.allocation_percent);
                                    view! {
                                        <tr class="border-b border-border last:border-0">
                                            <td class="px-3 py-2.5">
                                                <div class="font-mono font-bold">{holding.symbol.clone()}</div>
                                                <div class="text-[10px] text-ink-faint">{holding.name.clone()}</div>
                                            </td>
                                            <td class="px-3 py-2.5 font-mono">{holding.quantity}</td>
                                            <td class="px-3 py-2.5 font-mono">{NumberFormat::usd(invested(&holding))}</td>
                                            <td class="px-3 py-2.5 font-mono font-bold">{NumberFormat::usd(holding.market_value)}</td>
                                            <td class=day_cell_class(pnl)>{NumberFormat::signed_usd(pnl)}</td>
                                            <td class=pnl_cell_class(holding.unrealized_pnl_percent)>{NumberFormat::signed_percent(holding.unrealized_pnl_percent)}</td>
                                            <td class=day_cell_class(holding.day_change_percent)>{NumberFormat::signed_percent(holding.day_change_percent)}</td>
                                            <td class="px-3 py-2.5">
                                                <div class="flex items-center gap-1.5">
                                                    <div class="h-1.5 w-14 overflow-hidden rounded-full bg-surface-2">
                                                        <div class="h-full rounded-full bg-accent" style=share_width></div>
                                                    </div>
                                                    <span class="font-mono text-ink-faint">{format!("{:.1}%", holding.allocation_percent)}</span>
                                                </div>
                                            </td>
                                            <td class="px-3 py-2.5"><AlgoBadge code=holding.algo_code.clone()/></td>
                                        </tr>
                                    }
                                }).collect_view()}
                            }
                        }).collect_view()}
                    </tbody>
                </table>
            </div>
        </div>
    }
}
