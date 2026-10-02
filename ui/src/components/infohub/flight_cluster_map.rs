// ---
// Owner: Krinxy <dominic.bechtold@icloud.com>
// Contributors: Krinxy <dominic.bechtold@icloud.com>
// Last modified: 2026-10-02
// ---
use leptos::*;

use crate::components::infohub::aircraft_layer::AircraftLayer;
use crate::components::infohub::map_projection::MapProjection;
use crate::handlers::flights_handler::{Aircraft, FlightClusterSignal};

fn heading_point(x: f64, y: f64, heading_degrees: f64, length: f64) -> (f64, f64) {
    let radians = heading_degrees * std::f64::consts::PI / 180.0;
    (x + radians.sin() * length, y - radians.cos() * length)
}

#[component]
pub fn FlightClusterMap(
    #[prop(into)] clusters: Signal<Vec<FlightClusterSignal>>,
    #[prop(into)] aircraft: Signal<Vec<Aircraft>>,
    selected: RwSignal<Option<String>>,
) -> impl IntoView {
    let grid_verticals: Vec<f64> = (0..6).map(|index| MapProjection::VIEW_WIDTH / 6.0 * index as f64).collect();
    let grid_horizontals: Vec<f64> = (0..5).map(|index| MapProjection::VIEW_HEIGHT / 5.0 * index as f64).collect();

    view! {
        <svg viewBox=format!("0 0 {} {}", MapProjection::VIEW_WIDTH, MapProjection::VIEW_HEIGHT) class="h-full w-full">
            <rect x=0 y=0 width=MapProjection::VIEW_WIDTH height=MapProjection::VIEW_HEIGHT fill="rgba(255,255,255,0.06)" rx=12></rect>
            {grid_verticals.into_iter().map(|x| view! {
                <line x1=x y1=0 x2=x y2=MapProjection::VIEW_HEIGHT stroke="#232329" stroke-width=1></line>
            }).collect_view()}
            {grid_horizontals.into_iter().map(|y| view! {
                <line x1=0 y1=y x2=MapProjection::VIEW_WIDTH y2=y stroke="#232329" stroke-width=1></line>
            }).collect_view()}
            {move || clusters.get().into_iter().map(|cluster| {
                let (x, y) = MapProjection::project(cluster.lat, cluster.lng);
                let (tip_x, tip_y) = heading_point(x, y, cluster.heading_degrees, 16.0);
                let radius = 4.0 + (cluster.aircraft_count as f64).min(12.0);
                let label = format!("{} \u{b7} {}", cluster.location, cluster.aircraft_count);
                view! {
                    <g>
                        <circle cx=x cy=y r=radius fill="#6c8cff" fill-opacity=0.18 stroke="#6c8cff" stroke-width=1></circle>
                        <line x1=x y1=y x2=tip_x y2=tip_y stroke="#6c8cff" stroke-width=2></line>
                        <circle cx=x cy=y r=2.5 fill="#6c8cff"></circle>
                        <text x=x + radius + 6.0 y=y + 3.0 fill="#ababb4" font-size=10 font-family="monospace">{label}</text>
                    </g>
                }
            }).collect_view()}
            <AircraftLayer aircraft=aircraft selected=selected/>
        </svg>
    }
}
