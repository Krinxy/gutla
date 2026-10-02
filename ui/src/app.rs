// ---
// Owner: Krinxy <dominic.bechtold@icloud.com>
// Contributors: Krinxy <dominic.bechtold@icloud.com>
// Last modified: 2026-10-02
// ---
use leptos::*;
use leptos_router::*;

use crate::components::layout::intro_splash::IntroSplash;
use crate::components::layout::nav_dock::NavDock;
use crate::pages::algo_mapping_page::AlgoMappingPage;
use crate::pages::algo_performance_page::AlgoPerformancePage;
use crate::pages::algorithms_page::AlgorithmsPage;
use crate::pages::dashboard_page::DashboardPage;
use crate::pages::home_page::HomePage;
use crate::pages::info_hub_page::InfoHubPage;
use crate::pages::markets_page::MarketsPage;
use crate::pages::mlops_page::MlopsPage;
use crate::pages::newsfeed_page::NewsfeedPage;
use crate::pages::orders_page::OrdersPage;
use crate::pages::portfolio_page::PortfolioPage;
use crate::pages::settings_page::SettingsPage;
use crate::pages::uncertain_signals_page::UncertainSignalsPage;

#[component]
pub fn App() -> impl IntoView {
    let intro_done = create_rw_signal(false);
    let dock_visible = create_rw_signal(true);

    window_event_listener(ev::keydown, move |event| {
        if event.ctrl_key() && event.alt_key() && event.code() == "Space" {
            event.prevent_default();
            dock_visible.update(|visible| *visible = !*visible);
        } else if event.key() == "Escape" {
            dock_visible.set(false);
        }
    });

    let main_class = move || {
        if dock_visible.get() {
            "min-w-0 grow overflow-hidden pb-24 transition-[padding] duration-300"
        } else {
            "min-w-0 grow overflow-hidden pb-0 transition-[padding] duration-300"
        }
    };

    view! {
        <Router>
            <div class="flex h-screen w-screen overflow-hidden text-ink">
                <main class=main_class>
                    <Routes>
                        <Route path="/" view=HomePage/>
                        <Route path="/dashboard" view=DashboardPage/>
                        <Route path="/markets" view=MarketsPage/>
                        <Route path="/portfolio" view=PortfolioPage/>
                        <Route path="/newsfeed" view=NewsfeedPage/>
                        <Route path="/info-hub" view=InfoHubPage/>
                        <Route path="/algorithms" view=AlgorithmsPage/>
                        <Route path="/algo-performance" view=AlgoPerformancePage/>
                        <Route path="/algo-mapping" view=AlgoMappingPage/>
                        <Route path="/orders" view=OrdersPage/>
                        <Route path="/uncertain-signals" view=UncertainSignalsPage/>
                        <Route path="/mlops" view=MlopsPage/>
                        <Route path="/settings" view=SettingsPage/>
                    </Routes>
                </main>
            </div>
            <NavDock visible=dock_visible/>
            <Show when=move || !intro_done.get()>
                <IntroSplash on_done=move |_| intro_done.set(true)/>
            </Show>
        </Router>
    }
}
