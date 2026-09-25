// ---
// Owner: Krinxy <dominic.bechtold@icloud.com>
// Contributors: Krinxy <dominic.bechtold@icloud.com>
// Last modified: 2026-09-26
// ---
use leptos::*;

use crate::components::infohub::flight_cluster_map::FlightClusterMap;
use crate::handlers::flights_handler::FlightsHandler;
use crate::infra::date_format::DateFormat;

#[component]
pub fn InfoHubPage() -> impl IntoView {
    let clusters = create_resource(|| (), |_| async move { FlightsHandler::new().get_flight_clusters().await });
    let clusters_signal = Signal::derive(move || clusters.get().unwrap_or_default());

    view! {
        <div class="flex h-full flex-col gap-2.5 p-4">
            <div class="flex items-center gap-2 px-1">
                <span class="text-[15px] font-extrabold">"gutla / info hub"</span>
                <span class="text-[11px] text-ink-faint">"private-jet clusters over Europe \u{b7} mock data, no live feed wired yet"</span>
            </div>

            <div class="grid min-h-0 grow grid-cols-[1.6fr_1fr] gap-2.5">
                <div class="rounded-xl border border-border bg-surface p-3">
                    <FlightClusterMap clusters=clusters_signal/>
                </div>

                <div class="flex min-h-0 flex-col rounded-xl border border-border bg-surface p-2.5">
                    <div class="mb-1.5 text-[10px] text-ink-faint">"Detected clusters"</div>
                    <div class="flex min-h-0 grow flex-col gap-1.5 overflow-y-auto">
                        {move || {
                            let list = clusters.get().unwrap_or_default();
                            if list.is_empty() {
                                view! { <div class="p-4 text-center text-[11px] text-ink-faint">"No clusters detected"</div> }.into_view()
                            } else {
                                list.into_iter().map(|cluster| view! {
                                    <div class="rounded-lg border border-border bg-surface-2 p-2.5">
                                        <div class="flex items-center justify-between">
                                            <span class="text-[12px] font-bold">{cluster.location}</span>
                                            <span class="font-mono text-[10px] text-ink-faint">{DateFormat::short_datetime(&cluster.detected_at)}</span>
                                        </div>
                                        <div class="mt-1 flex gap-4 text-[11px] text-ink-soft">
                                            <span>{format!("{} aircraft", cluster.aircraft_count)}</span>
                                            <span>{format!("~{} notable passengers", cluster.notable_passenger_estimate)}</span>
                                        </div>
                                        <div class="mt-1 text-[10px] text-ink-faint">{format!("source: {}", cluster.source)}</div>
                                    </div>
                                }).collect_view()
                            }
                        }}
                    </div>
                </div>
            </div>
        </div>
    }
}
