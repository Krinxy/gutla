// ---
// Owner: Krinxy <dominic.bechtold@icloud.com>
// Contributors: Krinxy <dominic.bechtold@icloud.com>
// Last modified: 2026-09-26
// ---
use leptos::*;

use crate::handlers::algorithms_handler::{AlgorithmStatus, AlgorithmSummary};

fn status_dot_class(status: &AlgorithmStatus) -> &'static str {
    match status {
        AlgorithmStatus::Active => "bg-up",
        AlgorithmStatus::Idle => "bg-ink-faint",
        AlgorithmStatus::Failed => "bg-down",
    }
}

#[component]
pub fn AlgorithmCard(
    algorithm: AlgorithmSummary,
    #[prop(into)] selected: Signal<bool>,
    on_select: Callback<()>,
) -> impl IntoView {
    let dot_class = status_dot_class(&algorithm.status);
    let metrics = algorithm.metrics.clone();
    let has_metrics = !metrics.is_empty();

    view! {
        <button
            type="button"
            on:click=move |_| on_select.call(())
            class=move || if selected.get() {
                "rounded-xl border border-accent bg-surface p-3.5 text-left"
            } else {
                "rounded-xl border border-border bg-surface p-3.5 text-left"
            }
        >
            <div class="mb-2 flex items-center justify-between">
                <span class="font-mono text-[13px] font-bold">{algorithm.name.clone()}</span>
                <span class=format!("h-1.5 w-1.5 rounded-full {dot_class}")></span>
            </div>
            <span
                class=move || if selected.get() {
                    "rounded-full px-2 py-0.5 text-[10px] font-bold bg-accent text-accent-ink"
                } else {
                    "rounded-full px-2 py-0.5 text-[10px] font-bold bg-surface-2 text-ink-soft"
                }
            >
                {algorithm.category.clone()}
            </span>
            <div class="mt-2.5 flex gap-3.5">
                {if has_metrics {
                    metrics.into_iter().map(|(label, value)| view! {
                        <div>
                            <div class="font-mono text-sm font-extrabold">{value}</div>
                            <div class="text-[10px] text-ink-faint">{label}</div>
                        </div>
                    }).collect_view()
                } else {
                    view! { <div class="font-mono text-sm font-extrabold text-ink-faint">"failed run"</div> }.into_view()
                }}
            </div>
        </button>
    }
}
