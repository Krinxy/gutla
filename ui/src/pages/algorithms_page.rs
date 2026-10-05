// ---
// Owner: Krinxy <dominic.bechtold@icloud.com>
// Contributors: Krinxy <dominic.bechtold@icloud.com>
// Last modified: 2026-10-05
// ---
use leptos::*;
use leptos_router::use_query_map;

use crate::components::algorithms::algorithm_card::AlgorithmCard;
use crate::components::algorithms::algorithm_detail_panel::AlgorithmDetailPanel;
use crate::components::layout::page_header::PageHeader;
use crate::handlers::algorithms_handler::{AlgorithmDetail, AlgorithmsHandler};

#[component]
pub fn AlgorithmsPage() -> impl IntoView {
    let summaries = create_resource(|| (), |_| async move { AlgorithmsHandler::new().get_algorithm_summaries().await });
    let query = use_query_map();
    let selected_name = create_rw_signal(query.get_untracked().get("algo").cloned());

    create_effect(move |_| {
        if selected_name.get().is_none() {
            if let Some(first) = summaries.get().and_then(|rows| rows.first().cloned()) {
                selected_name.set(Some(first.name));
            }
        }
    });

    let detail = create_resource(
        move || selected_name.get(),
        |name| async move {
            match name {
                Some(value) => Some(AlgorithmsHandler::new().get_algorithm_detail(&value).await),
                None => None,
            }
        },
    );
    let detail_signal = Signal::derive(move || detail.get().flatten().unwrap_or(AlgorithmDetail {
        name: String::new(),
        category: String::new(),
        status: crate::handlers::algorithms_handler::AlgorithmStatus::Idle,
        metrics: Vec::new(),
        manifest_path: String::new(),
        registry_call: String::new(),
        description: Vec::new(),
        score_history: Vec::new(),
        baseline_history: Vec::new(),
    }));

    view! {
        <div class="flex h-full flex-col gap-3.5 p-4">
            <PageHeader title="algorithms" subtitle="Every registered approach \u{2014} one JSON manifest per algorithm drives this page"/>

            <div class="grid min-h-0 grow grid-cols-[1fr_1.3fr] gap-3.5">
                <div class="flex flex-col gap-2 overflow-y-auto">
                    {move || summaries.get().unwrap_or_default().into_iter().map(|algorithm| {
                        let name = algorithm.name.clone();
                        let name_for_select = name.clone();
                        let is_selected = Signal::derive(move || selected_name.get().as_deref() == Some(name.as_str()));
                        view! {
                            <AlgorithmCard
                                algorithm=algorithm
                                selected=is_selected
                                on_select=Callback::new(move |_| selected_name.set(Some(name_for_select.clone())))
                            />
                        }
                    }).collect_view()}
                </div>
                <AlgorithmDetailPanel detail=detail_signal/>
            </div>
        </div>
    }
}
