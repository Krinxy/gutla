// ---
// Owner: Krinxy <dominic.bechtold@icloud.com>
// Contributors: Krinxy <dominic.bechtold@icloud.com>
// Last modified: 2026-10-02
// ---
use leptos::*;

use crate::handlers::flights_handler::Aircraft;
use crate::infra::date_format::DateFormat;

#[component]
pub fn AircraftDetailCard(#[prop(into)] aircraft: Signal<Option<Aircraft>>) -> impl IntoView {
    view! {
        {move || aircraft.get().map(|entry| {
            let title = if entry.label.is_empty() { entry.callsign.clone() } else { format!("{} ({})", entry.label, entry.callsign) };
            let first = entry.trail.first().map(|point| DateFormat::short_datetime(&point.time)).unwrap_or_default();
            view! {
                <div class="rounded-lg border border-border bg-surface-2 p-2.5">
                    <div class="flex items-center justify-between">
                        <span class="text-[12px] font-bold">{title}</span>
                        <span class="font-mono text-[10px] text-ink-faint">{entry.icao24.clone()}</span>
                    </div>
                    <div class="mt-1 grid grid-cols-2 gap-x-3 gap-y-0.5 font-mono text-[11px] text-ink-soft">
                        <span>{format!("country {}", entry.country)}</span>
                        <span>{format!("alt {:.0} m", entry.altitude_m)}</span>
                        <span>{format!("speed {:.0} km/h", entry.velocity_ms * 3.6)}</span>
                        <span>{format!("heading {:.0}\u{b0}", entry.heading_degrees)}</span>
                    </div>
                    <div class="mt-1 text-[10px] text-ink-faint">{format!("{} trail points, since {}", entry.trail.len(), first)}</div>
                </div>
            }
        })}
    }
}
