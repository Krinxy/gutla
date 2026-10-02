// ---
// Owner: Krinxy <dominic.bechtold@icloud.com>
// Contributors: Krinxy <dominic.bechtold@icloud.com>
// Last modified: 2026-10-02
// ---
use leptos::*;

use crate::components::layout::page_header::PageHeader;
use crate::handlers::algorithms_handler::{AlgorithmAssignment, AlgorithmsHandler, AssignmentScopeKind};

fn weight_color(index: usize) -> String {
    format!("var(--series-{})", index % 5 + 1)
}

fn assignment_card(assignment: AlgorithmAssignment) -> impl IntoView {
    let is_manual = assignment.scope_kind == AssignmentScopeKind::Manual;
    let heading = if is_manual { assignment.scope_label.clone() } else { format!("Category: {}", assignment.scope_label) };
    let components = assignment.components.clone();
    view! {
        <div class="rounded-xl border border-border bg-surface-2 p-3.5">
            <div class="flex items-center justify-between">
                <span class="text-[13px] font-bold capitalize">{heading}</span>
                <span class="text-[10px] text-ink-faint">{format!("{} algorithm(s)", components.len())}</span>
            </div>
            {if is_manual {
                view! {
                    <div class="mt-2 flex flex-wrap gap-1.5">
                        {assignment.symbols.into_iter().map(|symbol| view! {
                            <span class="rounded-full bg-surface px-2 py-0.5 font-mono text-[10px] font-bold">{symbol}</span>
                        }).collect_view()}
                    </div>
                }.into_view()
            } else {
                ().into_view()
            }}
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

    view! {
        <div class="flex h-full flex-col gap-3 p-4">
            <PageHeader title="Algo mapping" subtitle="Which combination of algorithms trades which instruments, and with what weight"/>
            <div class="grid min-h-0 grow grid-cols-2 gap-3">
                <div class="glass-card flex min-h-0 flex-col rounded-2xl p-4">
                    <div class="mb-1 text-[11px] font-bold uppercase tracking-wide text-ink-soft">"By category"</div>
                    <div class="mb-3 text-[11px] text-ink-faint">"Default for every instrument of that asset class"</div>
                    <div class="flex min-h-0 grow flex-col gap-2.5 overflow-y-auto">
                        {move || assignments.get().unwrap_or_default().into_iter()
                            .filter(|assignment| assignment.scope_kind == AssignmentScopeKind::Category)
                            .map(assignment_card).collect_view()}
                    </div>
                </div>
                <div class="glass-card flex min-h-0 flex-col rounded-2xl p-4">
                    <div class="mb-1 text-[11px] font-bold uppercase tracking-wide text-ink-soft">"Manual selection"</div>
                    <div class="mb-3 text-[11px] text-ink-faint">"Hand-picked instruments, these override the category default"</div>
                    <div class="flex min-h-0 grow flex-col gap-2.5 overflow-y-auto">
                        {move || assignments.get().unwrap_or_default().into_iter()
                            .filter(|assignment| assignment.scope_kind == AssignmentScopeKind::Manual)
                            .map(assignment_card).collect_view()}
                    </div>
                </div>
            </div>
        </div>
    }
}
