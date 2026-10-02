// ---
// Owner: Krinxy <dominic.bechtold@icloud.com>
// Contributors: Krinxy <dominic.bechtold@icloud.com>
// Last modified: 2026-10-02
// ---
use std::time::Duration;

use leptos::*;

use crate::components::infohub::aircraft_detail_card::AircraftDetailCard;
use crate::components::infohub::flight_cluster_map::FlightClusterMap;
use crate::components::infohub::kind_multi_select::KindMultiSelect;
use crate::handlers::flights_handler::{AircraftSnapshot, FlightsHandler};
use crate::icons::Icon;
use crate::infra::date_format::DateFormat;

#[component]
pub fn InfoHubPage() -> impl IntoView {
    let clusters = create_resource(|| (), |_| async move { FlightsHandler::new().get_flight_clusters().await });
    let clusters_signal = Signal::derive(move || clusters.get().unwrap_or_default());

    let live = create_rw_signal(false);
    let hours = create_rw_signal(6_u32);
    let selected_kinds = create_rw_signal(vec!["private_jet".to_string(), "business_jet".to_string()]);
    let selected_aircraft = create_rw_signal(Option::<String>::None);
    let snapshot = create_rw_signal(AircraftSnapshot::default());
    let status = create_rw_signal(String::new());

    let reload = move || {
        let kinds = selected_kinds.get_untracked();
        let hours_value = hours.get_untracked();
        spawn_local(async move {
            snapshot.set(FlightsHandler::new().get_aircraft_snapshot(&kinds, hours_value).await);
        });
    };

    create_effect(move |_| {
        live.get();
        selected_kinds.get();
        hours.get();
        if live.get_untracked() {
            reload();
        } else {
            snapshot.set(AircraftSnapshot::default());
        }
    });

    create_effect(move |_| {
        if !live.get() {
            return;
        }
        spawn_local(async move {
            status.set(FlightsHandler::new().add_flight_tick().await);
            reload();
        });
        let handle = set_interval_with_handle(reload, Duration::from_secs(60)).ok();
        on_cleanup(move || {
            if let Some(handle) = handle {
                handle.clear();
            }
        });
    });

    let aircraft_signal = Signal::derive(move || snapshot.get().aircraft);
    let kinds_signal = Signal::derive(move || {
        let known = snapshot.get().kinds;
        if known.is_empty() { FlightsHandler::get_default_kinds() } else { known }
    });
    let selected_detail = Signal::derive(move || {
        let id = selected_aircraft.get()?;
        snapshot.get().aircraft.into_iter().find(|entry| entry.icao24 == id)
    });

    view! {
        <div class="flex h-full flex-col gap-2.5 p-4">
            <div class="flex items-center gap-3 px-1">
                <span class="text-[15px] font-extrabold">"gutla / info hub"</span>
                <span class="text-[11px] text-ink-faint">
                    {move || match snapshot.get().fetched_at {
                        Some(time) => format!("{} aircraft \u{b7} last tick {}", snapshot.get().aircraft.len(), DateFormat::short_datetime(&time)),
                        None if live.get() => "no recorded tick yet".to_string(),
                        None => "live ticker off".to_string(),
                    }}
                </span>
                <span class="text-[11px] text-ink-faint">{move || status.get()}</span>
                <div class="grow"></div>
                <select
                    class="glass-card rounded-xl bg-transparent px-2.5 py-1.5 text-[12px] font-medium outline-none"
                    on:change=move |event| hours.set(event_target_value(&event).parse().unwrap_or(6))
                >
                    <option value="3">"last 3 h"</option>
                    <option value="6" selected=true>"last 6 h"</option>
                    <option value="12">"last 12 h"</option>
                    <option value="24">"last 24 h"</option>
                </select>
                <KindMultiSelect kinds=kinds_signal selected=selected_kinds/>
                <button
                    type="button"
                    class=move || if live.get() {
                        "flex items-center gap-2 rounded-xl bg-accent px-3 py-1.5 text-[12px] font-bold text-accent-ink"
                    } else {
                        "glass-card flex items-center gap-2 rounded-xl px-3 py-1.5 text-[12px] font-medium"
                    }
                    on:click=move |_| live.update(|value| *value = !*value)
                >
                    <Icon kind="plane" size=14/>
                    {move || if live.get() { "Live ticker on" } else { "Live ticker" }}
                </button>
            </div>

            <div class="grid min-h-0 grow grid-cols-[1.6fr_1fr] gap-2.5">
                <div class="rounded-xl border border-border bg-surface p-3">
                    <FlightClusterMap clusters=clusters_signal aircraft=aircraft_signal selected=selected_aircraft/>
                </div>

                <div class="flex min-h-0 flex-col gap-2 rounded-xl border border-border bg-surface p-2.5">
                    <AircraftDetailCard aircraft=selected_detail/>
                    <div class="text-[10px] text-ink-faint">"Detected clusters"</div>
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
