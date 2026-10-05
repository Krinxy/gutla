// ---
// Owner: Krinxy <dominic.bechtold@icloud.com>
// Contributors: Krinxy <dominic.bechtold@icloud.com>
// Last modified: 2026-10-05
// ---
use leptos::*;
use leptos_router::*;

use crate::components::algorithms::algo_performance_card::AlgoPerformanceCard;
use crate::components::layout::page_header::PageHeader;
use crate::handlers::algorithms_handler::AlgorithmsHandler;
use crate::handlers::portfolio_handler::PortfolioHandler;
use crate::icons::Icon;

#[component]
pub fn AlgoPerformancePage() -> impl IntoView {
    let performance = create_resource(|| (), |_| async move { AlgorithmsHandler::new().get_algorithm_performance().await });
    let holdings = create_resource(|| (), |_| async move { PortfolioHandler::new().get_holdings().await });
    let ranked = move || AlgorithmsHandler::with_managed_value(performance.get().unwrap_or_default(), &holdings.get().unwrap_or_default());

    view! {
        <div class="flex h-full flex-col gap-3 p-4">
            <PageHeader title="algo performance" subtitle="Risk-adjusted return, P&L, drawdown and confidence per algorithm \u{2014} click a name or details for the full explanation"/>
            <div class="min-h-0 grow overflow-y-auto">
                <div class="grid grid-cols-2 gap-3.5">
                    {move || ranked().into_iter().map(|row| view! {
                        <AlgoPerformanceCard ranked=row/>
                    }).collect_view()}
                </div>
                <div class="mt-4 flex gap-4 text-[11px]">
                    <A href="/algorithms" class="flex items-center gap-1 font-medium text-ink-soft hover:text-ink">
                        "algorithm manifests"
                        <Icon kind="chevron-right" size=11/>
                    </A>
                    <A href="/algo-mapping" class="flex items-center gap-1 font-medium text-ink-soft hover:text-ink">
                        "which algo trades what"
                        <Icon kind="chevron-right" size=11/>
                    </A>
                </div>
            </div>
        </div>
    }
}
