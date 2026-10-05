// ---
// Owner: Krinxy <dominic.bechtold@icloud.com>
// Contributors: Krinxy <dominic.bechtold@icloud.com>
// Last modified: 2026-10-05
// ---
use leptos::*;

use crate::handlers::algorithms_handler::{AlgorithmAssignment, AlgorithmPerformance, AlgorithmsHandler, MappingPreset};
use crate::infra::algo_mapping_preference::AlgoMappingPreference;
use crate::infra::number_format::NumberFormat;

fn weight_color(index: usize) -> String {
    format!("var(--series-{})", index % 5 + 1)
}

#[component]
pub fn CategoryAssignmentCard(assignment: AlgorithmAssignment, #[prop(into)] performance: Signal<Vec<AlgorithmPerformance>>) -> impl IntoView {
    let category = assignment.scope_label.clone();
    let preset = create_rw_signal(AlgoMappingPreference::new().get_preset(&category));

    let select_preset = {
        let category = category.clone();
        move |next: MappingPreset| {
            preset.set(next);
            AlgoMappingPreference::new().set_preset(&category, next);
        }
    };

    let components = create_memo(move |_| AlgorithmsHandler::components_for_preset(&assignment, preset.get(), &performance.get()));
    let ensemble_return = create_memo(move |_| AlgorithmsHandler::ensemble_return_percent(&components.get(), &performance.get()));

    view! {
        <div class="rounded-xl border border-border bg-surface-2 p-3.5">
            <div class="flex items-center justify-between">
                <span class="text-[13px] font-bold capitalize">{format!("Category: {category}")}</span>
                <span class="text-[10px] text-ink-faint">{move || format!("{} algorithm(s)", components.get().len())}</span>
            </div>

            <div class="mt-2 flex gap-1.5">
                {MappingPreset::ALL.iter().map(|option| {
                    let option = *option;
                    let select_preset = select_preset.clone();
                    view! {
                        <button
                            type="button"
                            on:click=move |_| select_preset(option)
                            class=move || if preset.get() == option {
                                "rounded-full bg-accent px-2.5 py-1 text-[10px] font-bold text-accent-ink"
                            } else {
                                "rounded-full bg-surface px-2.5 py-1 text-[10px] font-bold text-ink-soft hover:text-ink"
                            }
                        >
                            {option.label()}
                        </button>
                    }
                }).collect_view()}
            </div>

            <div class="mt-2 flex items-baseline gap-1.5">
                <span class=move || format!("font-mono text-base font-extrabold {}", if ensemble_return.get() >= 0.0 { "text-up" } else { "text-down" })>
                    {move || NumberFormat::signed_percent(ensemble_return.get())}
                </span>
                <span class="text-[10px] text-ink-faint">"blended ensemble return (weight \u{d7} each algo's return)"</span>
            </div>

            <div class="mt-3 flex h-2.5 gap-0.5 overflow-hidden rounded-full">
                {move || components.get().iter().enumerate().map(|(index, component)| {
                    let width = format!("width: {:.1}%; background: {}", component.weight * 100.0, weight_color(index));
                    view! { <div class="h-full" style=width></div> }
                }).collect_view()}
            </div>
            <div class="mt-2 flex flex-wrap gap-x-4 gap-y-1">
                {move || components.get().into_iter().enumerate().map(|(index, component)| view! {
                    <span class="flex items-center gap-1.5 text-[11px]">
                        <span class="h-2 w-2 rounded-sm" style=format!("background: {}", weight_color(index))></span>
                        <span class="font-mono font-bold">{component.code}</span>
                        <span class="font-mono text-ink-faint">{format!("{:.0}%", component.weight * 100.0)}</span>
                    </span>
                }).collect_view()}
            </div>
        </div>
    }
}
