// ---
// Owner: Krinxy <dominic.bechtold@icloud.com>
// Contributors: Krinxy <dominic.bechtold@icloud.com>
// Last modified: 2026-10-05
// ---
use leptos::*;

use crate::handlers::algorithms_handler::{AlgorithmDetail, AlgorithmStatus};

fn status_color(status: &AlgorithmStatus) -> &'static str {
    match status {
        AlgorithmStatus::Active => "text-up",
        AlgorithmStatus::Idle => "text-ink-faint",
        AlgorithmStatus::Failed => "text-down",
    }
}

fn to_polyline_points(values: &[f64], width: f64, height: f64) -> String {
    let max = values.iter().cloned().fold(1.0_f64, f64::max);
    let step = width / (values.len() as f64 - 1.0);
    values
        .iter()
        .enumerate()
        .map(|(index, value)| format!("{},{}", index as f64 * step, height - (value / max) * height))
        .collect::<Vec<_>>()
        .join(" ")
}

#[component]
pub fn AlgorithmDetailPanel(#[prop(into)] detail: Signal<AlgorithmDetail>) -> impl IntoView {
    view! {
        <div class="flex h-full flex-col overflow-hidden rounded-2xl border border-border bg-surface p-6">
            {move || {
                let detail = detail.get();
                let score_points = to_polyline_points(&detail.score_history, 700.0, 100.0);
                let baseline_points = to_polyline_points(&detail.baseline_history, 700.0, 100.0);
                view! {
                    <div class="mb-1 flex items-center justify-between">
                        <div class="flex items-center gap-2">
                            <h2 class="text-lg font-bold">{detail.name.clone()}</h2>
                            <span class="rounded-full bg-accent px-2 py-0.5 text-[10px] font-bold text-accent-ink">{detail.category.clone()}</span>
                            <span class=format!("rounded-full border border-border bg-surface-2 px-2 py-0.5 text-[10px] font-bold {}", status_color(&detail.status))>
                                {format!("{:?}", detail.status).to_lowercase()}
                            </span>
                        </div>
                        <span class="font-mono text-[11px] text-ink-faint">{detail.manifest_path.clone()}</span>
                    </div>
                    <div class="mb-4 text-xs text-ink-faint">{detail.registry_call.clone()}</div>

                    <div class="mb-4 rounded-xl border border-border bg-bg p-4">
                        <svg width="100%" height="120" viewBox="0 0 700 120" preserveAspectRatio="none">
                            <polyline points=score_points fill="none" stroke="#6c8cff" stroke-width=3 stroke-linecap="round" stroke-linejoin="round"></polyline>
                            <polyline points=baseline_points fill="none" stroke="#3a3a40" stroke-width=2 stroke-dasharray="5 5" stroke-linecap="round"></polyline>
                        </svg>
                    </div>

                    <div class="mb-4 grid grid-cols-4 gap-2.5">
                        {detail.metrics.clone().into_iter().map(|(label, value)| view! {
                            <div class="rounded-lg border border-border bg-bg px-3 py-2.5">
                                <div class="font-mono text-base font-extrabold">{value}</div>
                                <div class="text-[10px] text-ink-faint">{label}</div>
                            </div>
                        }).collect_view()}
                    </div>

                    <div class="flex flex-col gap-2.5 overflow-hidden text-[13px] leading-relaxed text-ink-soft">
                        {detail.description.clone().into_iter().map(|paragraph| view! { <p>{paragraph}</p> }).collect_view()}
                    </div>
                }
            }}
        </div>
    }
}
