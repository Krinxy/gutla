// ---
// Owner: Krinxy <dominic.bechtold@icloud.com>
// Contributors: Krinxy <dominic.bechtold@icloud.com>
// Last modified: 2026-10-05
// ---
use leptos::*;

use crate::components::layout::page_header::PageHeader;
use crate::components::mlops::service_health_table::ServiceHealthTable;
use crate::handlers::mlops_handler::MlopsHandler;

#[component]
pub fn MlopsPage() -> impl IntoView {
    let rows = create_resource(|| (), |_| async move { MlopsHandler::new().get_service_health_rows().await });
    let summary = create_resource(|| (), |_| async move { MlopsHandler::new().get_mlops_summary().await });
    let rows_signal = Signal::derive(move || rows.get().unwrap_or_default());

    view! {
        <div class="flex h-full flex-col gap-3.5 p-4">
            <PageHeader title="mlops" subtitle="Service uptime & deployment shape, per service"/>

            <div class="min-h-0 grow">
                <ServiceHealthTable rows=rows_signal/>
            </div>

            {move || summary.get().map(|value| view! {
                <div class="grid grid-cols-3 gap-3.5">
                    <div class="rounded-xl border border-border bg-surface p-4">
                        <div class="mb-1.5 text-xs text-ink-faint">"Active strategy"</div>
                        <div class="font-mono text-base font-extrabold">{value.active_strategy}</div>
                    </div>
                    <div class="rounded-xl border border-border bg-surface p-4">
                        <div class="mb-1.5 text-xs text-ink-faint">"LLM hierarchy"</div>
                        <div class="font-mono text-base font-extrabold">{value.llm_hierarchy}</div>
                    </div>
                    <div class="rounded-xl border border-border bg-surface p-4">
                        <div class="mb-1.5 text-xs text-ink-faint">"Mode"</div>
                        <div class="font-mono text-base font-extrabold">{value.mode}</div>
                    </div>
                </div>
            })}
        </div>
    }
}
