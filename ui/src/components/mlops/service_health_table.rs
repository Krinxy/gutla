// ---
// Owner: Krinxy <dominic.bechtold@icloud.com>
// Contributors: Krinxy <dominic.bechtold@icloud.com>
// Last modified: 2026-09-26
// ---
use leptos::*;

use crate::handlers::mlops_handler::{ServiceHealthRow, ServiceStatus};

fn cell_class(status: &ServiceStatus) -> &'static str {
    match status {
        ServiceStatus::Up => "h-[22px] rounded bg-up",
        ServiceStatus::Degraded => "h-[22px] rounded bg-[#e0a72e]",
        ServiceStatus::Down => "h-[22px] rounded bg-down",
        ServiceStatus::NotBuilt => "h-[22px] rounded bg-border",
    }
}

fn status_label(status: &ServiceStatus) -> &'static str {
    match status {
        ServiceStatus::Up => "up",
        ServiceStatus::Degraded => "degraded",
        ServiceStatus::Down => "down",
        ServiceStatus::NotBuilt => "not built",
    }
}

#[component]
pub fn ServiceHealthTable(#[prop(into)] rows: Signal<Vec<ServiceHealthRow>>) -> impl IntoView {
    view! {
        <div class="flex h-full flex-col overflow-hidden rounded-2xl border border-border bg-surface p-5">
            {move || rows.get().into_iter().map(|row| view! {
                <div class="flex items-center gap-5 border-b border-border py-3.5 last:border-b-0">
                    <div class="w-[190px] shrink-0">
                        <span class="font-mono text-[13px] font-bold">{row.name.clone()}</span>
                        <div class="mt-1.5 inline-block rounded-full bg-surface-2 px-2.5 py-0.5 text-[10px] font-bold text-ink-soft">
                            {row.deployment.clone()}
                        </div>
                    </div>
                    <div class="grid grow grid-cols-[repeat(28,1fr)] gap-[3px]">
                        {row.history_cells.iter().map(|cell| view! { <div class=cell_class(cell)></div> }).collect_view()}
                    </div>
                    <div class="w-[70px] shrink-0 text-right font-mono text-[13px] font-bold">
                        {row.uptime_percent.clone().unwrap_or_else(|| "\u{2014}".to_string())}
                    </div>
                    <div class="w-[80px] shrink-0 text-right text-xs font-bold text-ink-faint">
                        {status_label(&row.status)}
                    </div>
                </div>
            }).collect_view()}
        </div>
    }
}
