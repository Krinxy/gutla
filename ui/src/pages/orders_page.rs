// ---
// Owner: Krinxy <dominic.bechtold@icloud.com>
// Contributors: Krinxy <dominic.bechtold@icloud.com>
// Last modified: 2026-10-02
// ---
use leptos::*;

use crate::components::algorithms::algo_badge::AlgoBadge;
use crate::components::layout::page_header::PageHeader;
use crate::handlers::orders_handler::OrdersHandler;
use crate::infra::date_format::DateFormat;
use crate::infra::number_format::NumberFormat;

#[component]
pub fn OrdersPage() -> impl IntoView {
    let orders = create_resource(|| (), |_| async move { OrdersHandler::new().get_orders().await });

    let count_status = move |status: &'static str| orders.get().unwrap_or_default().iter().filter(|order| order.status == status).count();

    let per_algo = move || {
        let mut counts: Vec<(String, usize)> = Vec::new();
        for order in orders.get().unwrap_or_default() {
            match counts.iter_mut().find(|entry| entry.0 == order.algo_code) {
                Some(entry) => entry.1 += 1,
                None => counts.push((order.algo_code, 1)),
            }
        }
        counts.sort_by(|left, right| right.1.cmp(&left.1));
        counts
    };

    view! {
        <div class="flex h-full flex-col gap-3 p-4">
            <PageHeader title="Orders" subtitle="Every order with the algorithm combination that placed it"/>
            <div class="grid grid-cols-[repeat(3,minmax(0,1fr))_2fr] gap-3">
                <div class="glass-card rounded-2xl p-3.5">
                    <div class="text-[10px] uppercase tracking-wide text-ink-faint">"Filled"</div>
                    <div class="font-mono text-2xl font-extrabold text-up">{move || count_status("filled")}</div>
                </div>
                <div class="glass-card rounded-2xl p-3.5">
                    <div class="text-[10px] uppercase tracking-wide text-ink-faint">"Open"</div>
                    <div class="font-mono text-2xl font-extrabold">{move || count_status("open")}</div>
                </div>
                <div class="glass-card rounded-2xl p-3.5">
                    <div class="text-[10px] uppercase tracking-wide text-ink-faint">"Cancelled"</div>
                    <div class="font-mono text-2xl font-extrabold text-down">{move || count_status("cancelled")}</div>
                </div>
                <div class="glass-card rounded-2xl p-3.5">
                    <div class="mb-1.5 text-[10px] uppercase tracking-wide text-ink-faint">"Orders per algo"</div>
                    <div class="flex flex-col gap-1">
                        {move || {
                            let counts = per_algo();
                            let max = counts.iter().map(|entry| entry.1).max().unwrap_or(1) as f64;
                            counts.into_iter().map(|(code, count)| view! {
                                <div class="flex items-center gap-2">
                                    <div class="w-[110px] shrink-0"><AlgoBadge code=code/></div>
                                    <div class="h-1.5 grow overflow-hidden rounded-full bg-surface-2">
                                        <div class="h-full rounded-full bg-accent" style=format!("width: {:.0}%", count as f64 / max * 100.0)></div>
                                    </div>
                                    <span class="w-4 text-right font-mono text-[11px]">{count}</span>
                                </div>
                            }).collect_view()
                        }}
                    </div>
                </div>
            </div>
            <div class="glass-card min-h-0 grow overflow-y-auto rounded-2xl p-4">
                <table class="w-full text-left text-[12px]">
                    <thead>
                        <tr class="border-b border-border text-[10px] uppercase tracking-wide text-ink-faint">
                            <th class="px-3 py-2.5 font-medium">"Time"</th>
                            <th class="px-3 py-2.5 font-medium">"Instrument"</th>
                            <th class="px-3 py-2.5 font-medium">"Side"</th>
                            <th class="px-3 py-2.5 font-medium">"Quantity"</th>
                            <th class="px-3 py-2.5 font-medium">"Price"</th>
                            <th class="px-3 py-2.5 font-medium">"Algo"</th>
                            <th class="px-3 py-2.5 font-medium">"Status"</th>
                        </tr>
                    </thead>
                    <tbody>
                        {move || orders.get().unwrap_or_default().into_iter().map(|order| {
                            let side_color = if order.side == "BUY" { "text-up" } else { "text-down" };
                            let status_color = match order.status.as_str() {
                                "filled" => "text-up",
                                "cancelled" => "text-down",
                                _ => "text-ink-soft",
                            };
                            view! {
                                <tr class="border-b border-border last:border-0">
                                    <td class="px-3 py-2.5 font-mono text-ink-faint">{DateFormat::short_datetime(&order.time)}</td>
                                    <td class="px-3 py-2.5 font-mono font-bold">{order.symbol}</td>
                                    <td class=format!("px-3 py-2.5 font-mono font-bold {side_color}")>{order.side}</td>
                                    <td class="px-3 py-2.5 font-mono">{order.quantity}</td>
                                    <td class="px-3 py-2.5 font-mono">{NumberFormat::grouped(order.price, 2)}</td>
                                    <td class="px-3 py-2.5"><AlgoBadge code=order.algo_code/></td>
                                    <td class=format!("px-3 py-2.5 font-bold {status_color}")>{order.status}</td>
                                </tr>
                            }
                        }).collect_view()}
                    </tbody>
                </table>
            </div>
        </div>
    }
}
