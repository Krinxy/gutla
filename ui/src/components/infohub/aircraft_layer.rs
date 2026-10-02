// ---
// Owner: Krinxy <dominic.bechtold@icloud.com>
// Contributors: Krinxy <dominic.bechtold@icloud.com>
// Last modified: 2026-10-02
// ---
use leptos::*;

use crate::components::infohub::aircraft_kind_style::AircraftKindStyle;
use crate::components::infohub::map_projection::MapProjection;
use crate::handlers::flights_handler::Aircraft;

#[component]
pub fn AircraftLayer(
    #[prop(into)] aircraft: Signal<Vec<Aircraft>>,
    selected: RwSignal<Option<String>>,
) -> impl IntoView {
    view! {
        <g>
            {move || aircraft.get().into_iter().map(|entry| {
                let color = AircraftKindStyle::color(&entry.kind);
                let points = entry
                    .trail
                    .iter()
                    .map(|point| {
                        let (x, y) = MapProjection::project(point.lat, point.lng);
                        format!("{x:.1},{y:.1}")
                    })
                    .collect::<Vec<_>>()
                    .join(" ");
                let (x, y) = MapProjection::project(entry.lat, entry.lng);
                let transform = format!("translate({x:.1} {y:.1}) rotate({:.0})", entry.heading_degrees);
                let id = entry.icao24.clone();
                let id_for_click = entry.icao24.clone();
                let id_for_ring = entry.icao24.clone();
                let label = if entry.label.is_empty() { entry.callsign.clone() } else { entry.label.clone() };
                let show_label = entry.kind == "private_jet" || entry.kind == "business_jet";
                view! {
                    <g>
                        <polyline points=points fill="none" stroke=color stroke-width=1.4 stroke-dasharray="4 3" stroke-opacity=0.8></polyline>
                        <g class="cursor-pointer" transform=transform on:click=move |_| selected.set(Some(id_for_click.clone()))>
                            <circle
                                r=9
                                fill="none"
                                stroke="white"
                                stroke-width=1
                                stroke-opacity=move || if selected.get().as_deref() == Some(id_for_ring.as_str()) { 0.9 } else { 0.0 }
                            ></circle>
                            <polygon points="0,-6 4.5,5 0,2.5 -4.5,5" fill=color stroke="rgba(0,0,0,0.5)" stroke-width=0.8></polygon>
                        </g>
                        {show_label.then(|| view! {
                            <text x=x + 9.0 y=y + 3.0 fill="#e7e7ea" font-size=9 font-family="monospace" data-id=id>{label}</text>
                        })}
                    </g>
                }
            }).collect_view()}
        </g>
    }
}
