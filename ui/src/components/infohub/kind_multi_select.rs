// ---
// Owner: Krinxy <dominic.bechtold@icloud.com>
// Contributors: Krinxy <dominic.bechtold@icloud.com>
// Last modified: 2026-10-02
// ---
use leptos::*;

use crate::components::infohub::aircraft_kind_style::AircraftKindStyle;
use crate::handlers::flights_handler::AircraftKind;
use crate::icons::Icon;

#[component]
pub fn KindMultiSelect(
    #[prop(into)] kinds: Signal<Vec<AircraftKind>>,
    selected: RwSignal<Vec<String>>,
) -> impl IntoView {
    let open = create_rw_signal(false);

    let toggle = move |kind: String| {
        selected.update(|current| {
            if current.contains(&kind) {
                current.retain(|entry| entry != &kind);
            } else {
                current.push(kind);
            }
        });
    };

    view! {
        <div class="relative">
            <button
                type="button"
                class="glass-card flex items-center gap-2 rounded-xl px-3 py-1.5 text-[12px] font-medium"
                on:click=move |_| open.update(|value| *value = !*value)
            >
                {move || format!("Aircraft types ({})", selected.get().len())}
                <Icon kind="chevron-down" size=13/>
            </button>
            <Show when=move || open.get()>
                <div class="fixed inset-0 z-30" on:click=move |_| open.set(false)></div>
                <div class="glass-card absolute right-0 z-40 mt-1.5 flex w-[260px] flex-col gap-0.5 rounded-xl p-1.5">
                    {move || kinds.get().into_iter().map(|entry| {
                        let kind_for_toggle = entry.kind.clone();
                        let kind_for_check = entry.kind.clone();
                        let color = AircraftKindStyle::color(&entry.kind);
                        view! {
                            <button
                                type="button"
                                class="flex items-center gap-2 rounded-lg px-2 py-1.5 text-left text-[12px] hover:bg-surface-2"
                                on:click=move |_| toggle(kind_for_toggle.clone())
                            >
                                <span class="flex h-4 w-4 items-center justify-center rounded border border-border">
                                    {move || selected.get().contains(&kind_for_check).then(|| view! { <Icon kind="check" size=11/> })}
                                </span>
                                <span class="h-2.5 w-2.5 shrink-0 rounded-sm" style=format!("background: {color}")></span>
                                <span class="grow">{entry.label}</span>
                                <span class="font-mono text-[11px] text-ink-faint">{entry.count}</span>
                            </button>
                        }
                    }).collect_view()}
                </div>
            </Show>
        </div>
    }
}
