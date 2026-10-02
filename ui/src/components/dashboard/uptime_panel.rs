// ---
// Owner: Krinxy <dominic.bechtold@icloud.com>
// Contributors: Krinxy <dominic.bechtold@icloud.com>
// Last modified: 2026-10-02
// ---
use leptos::*;

use crate::handlers::uptime_handler::UptimeHandler;

#[component]
pub fn UptimePanel(#[prop(default = "java".to_string(), into)] service: String) -> impl IntoView {
    let uptime = create_resource(move || service.clone(), |service| async move { UptimeHandler::new().get_service_uptime(&service).await });

    view! {
        <div class="flex h-full flex-col rounded-xl border border-border bg-surface p-2.5">
            <div class="mb-1.5 flex items-center justify-between text-[10px] text-ink-faint">
                <span>{move || format!("Uptime \u{b7} {}", uptime.get().map(|status| status.service_name).unwrap_or_else(|| "java".to_string()))}</span>
                {move || uptime.get().map(|status| {
                    let color = if status.currently_up { "text-up" } else { "text-down" };
                    let label = if status.currently_up { "up" } else { "down" };
                    view! { <span class=color>{label}</span> }
                })}
            </div>
            <div class="grid grid-cols-[repeat(20,minmax(0,1fr))] gap-0.5">
                {move || {
                    let cells = uptime.get().map(|status| status.history_cells).unwrap_or_else(|| vec![true; 20]);
                    cells.into_iter().map(|healthy| {
                        let class = if healthy { "aspect-square rounded-sm bg-up" } else { "aspect-square rounded-sm bg-[#1b5a3e]" };
                        view! { <div class=class></div> }
                    }).collect_view()
                }}
            </div>
        </div>
    }
}
