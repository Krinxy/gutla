// ---
// Owner: Krinxy <dominic.bechtold@icloud.com>
// Contributors: Krinxy <dominic.bechtold@icloud.com>
// Last modified: 2026-10-05
// ---
use leptos::*;

use crate::handlers::algorithms_handler::{AlgorithmAssignment, AlgorithmsHandler};
use crate::handlers::portfolio_handler::PortfolioHandler;
use crate::infra::series_palette::SeriesPalette;

#[component]
pub fn AlgoDistributionPanel(#[prop(into)] assignments: Signal<Vec<AlgorithmAssignment>>) -> impl IntoView {
    let categories = move || AlgorithmsHandler::category_assignments(assignments.get());

    let colors = move || {
        let all_codes: Vec<String> = categories().iter().flat_map(|assignment| assignment.components.iter().map(|component| component.code.clone())).collect();
        SeriesPalette::code_colors(&all_codes)
    };

    view! {
        <div class="glass-card flex min-h-0 flex-col rounded-2xl p-3.5">
            <span class="mb-2.5 text-[11px] font-bold uppercase tracking-wide text-ink-soft">"Algo distribution by asset class"</span>
            <div class="flex min-h-0 grow flex-col gap-2.5 overflow-y-auto">
                {move || {
                    let colors = colors();
                    categories().into_iter().map(|assignment| {
                        let components = assignment.components.clone();
                        let colors = colors.clone();
                        let bar_colors = colors.clone();
                        view! {
                            <div class="flex flex-col gap-1">
                                <span class="text-[11px] font-bold capitalize">{PortfolioHandler::category_label(&assignment.scope_label)}</span>
                                <div class="flex h-2 w-full overflow-hidden rounded-full bg-surface-2">
                                    {components.iter().map(|component| {
                                        let width = format!("{}%", component.weight * 100.0);
                                        let color = bar_colors.get(&component.code).cloned().unwrap_or_else(|| "var(--series-1)".to_string());
                                        view! { <span class="h-full" style=format!("width: {width}; background: {color}")></span> }
                                    }).collect_view()}
                                </div>
                                <div class="flex flex-wrap gap-2">
                                    {components.into_iter().map(|component| {
                                        let color = colors.get(&component.code).cloned().unwrap_or_else(|| "var(--series-1)".to_string());
                                        view! {
                                            <span class="flex items-center gap-1 font-mono text-[10px] text-ink-faint">
                                                <span class="h-1.5 w-1.5 shrink-0 rounded-sm" style=format!("background: {color}")></span>
                                                {component.code}
                                                {format!(" {:.0}%", component.weight * 100.0)}
                                            </span>
                                        }
                                    }).collect_view()}
                                </div>
                            </div>
                        }
                    }).collect_view()
                }}
            </div>
        </div>
    }
}
