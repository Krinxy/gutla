// ---
// Owner: Krinxy <dominic.bechtold@icloud.com>
// Contributors: Krinxy <dominic.bechtold@icloud.com>
// Last modified: 2026-10-05
// ---
use leptos::*;

use crate::components::algorithms::category_assignment_card::CategoryAssignmentCard;
use crate::components::layout::page_header::PageHeader;
use crate::handlers::algorithms_handler::{AlgorithmAssignment, AlgorithmPerformance, AlgorithmsHandler, AssignmentScopeKind};
use crate::infra::number_format::NumberFormat;

fn weight_color(index: usize) -> String {
    format!("var(--series-{})", index % 5 + 1)
}

fn manual_assignment_card(assignment: AlgorithmAssignment, performance: &[AlgorithmPerformance]) -> impl IntoView {
    let components = assignment.components.clone();
    let ensemble_return = AlgorithmsHandler::ensemble_return_percent(&components, performance);
    let return_color = if ensemble_return >= 0.0 { "text-up" } else { "text-down" };
    view! {
        <div class="rounded-xl border border-border bg-surface-2 p-3.5">
            <div class="flex items-center justify-between">
                <span class="text-[13px] font-bold capitalize">{assignment.scope_label.clone()}</span>
                <span class="text-[10px] text-ink-faint">{format!("{} algorithm(s)", components.len())}</span>
            </div>
            <div class="mt-1 flex items-baseline gap-1.5">
                <span class=format!("font-mono text-base font-extrabold {return_color}")>{NumberFormat::signed_percent(ensemble_return)}</span>
                <span class="text-[10px] text-ink-faint">"blended ensemble return (weight \u{d7} each algo's return)"</span>
            </div>
            <div class="mt-2 flex flex-wrap gap-1.5">
                {assignment.symbols.into_iter().map(|symbol| view! {
                    <span class="rounded-full bg-surface px-2 py-0.5 font-mono text-[10px] font-bold">{symbol}</span>
                }).collect_view()}
            </div>
            <div class="mt-3 flex h-2.5 gap-0.5 overflow-hidden rounded-full">
                {components.iter().enumerate().map(|(index, component)| view! {
                    <div class="h-full" style=format!("width: {:.1}%; background: {}", component.weight * 100.0, weight_color(index))></div>
                }).collect_view()}
            </div>
            <div class="mt-2 flex flex-wrap gap-x-4 gap-y-1">
                {components.into_iter().enumerate().map(|(index, component)| view! {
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

#[component]
pub fn AlgoMappingPage() -> impl IntoView {
    let assignments = create_resource(|| (), |_| async move { AlgorithmsHandler::new().get_algorithm_assignments().await });
    let performance = create_resource(|| (), |_| async move { AlgorithmsHandler::new().get_algorithm_performance().await });
    let performance_signal = Signal::derive(move || performance.get().unwrap_or_default());

    view! {
        <div class="flex h-full flex-col gap-3 p-4">
            <PageHeader title="algo mapping" subtitle="Which combination of algorithms trades which instruments, and with what weight"/>
            <div class="grid min-h-0 grow grid-cols-2 gap-3">
                <div class="glass-card flex min-h-0 flex-col rounded-2xl p-4">
                    <div class="mb-1 text-[11px] font-bold uppercase tracking-wide text-ink-soft">"By category \u{2014} the base rule"</div>
                    <div class="mb-3 text-[11px] text-ink-faint">"The \"Grundregel\": every instrument of that asset class defaults to this ensemble unless a manual pick overrides it. Pick an alternate preset per category \u{2014} kept on this device."</div>
                    <div class="flex min-h-0 grow flex-col gap-2.5 overflow-y-auto">
                        {move || assignments.get().unwrap_or_default().into_iter()
                            .filter(|assignment| assignment.scope_kind == AssignmentScopeKind::Category)
                            .map(|assignment| view! { <CategoryAssignmentCard assignment=assignment performance=performance_signal/> })
                            .collect_view()}
                    </div>
                </div>
                <div class="glass-card flex min-h-0 flex-col rounded-2xl p-4">
                    <div class="mb-1 text-[11px] font-bold uppercase tracking-wide text-ink-soft">"Manual selection"</div>
                    <div class="mb-3 text-[11px] text-ink-faint">"Hand-picked instruments, chosen by you, these override the category base rule above"</div>
                    <div class="flex min-h-0 grow flex-col gap-2.5 overflow-y-auto">
                        {move || {
                            let perf = performance.get().unwrap_or_default();
                            assignments.get().unwrap_or_default().into_iter()
                                .filter(|assignment| assignment.scope_kind == AssignmentScopeKind::Manual)
                                .map(|assignment| manual_assignment_card(assignment, &perf)).collect_view()
                        }}
                    </div>
                </div>
            </div>
        </div>
    }
}
