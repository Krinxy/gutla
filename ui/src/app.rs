// ---
// Owner: Krinxy <dominic.bechtold@icloud.com>
// Contributors: Krinxy <dominic.bechtold@icloud.com>
// Last modified: 2026-09-26
// ---
use leptos::*;
use leptos_router::*;

use crate::components::layout::sidebar::Sidebar;
use crate::pages::algorithms_page::AlgorithmsPage;
use crate::pages::dashboard_page::DashboardPage;
use crate::pages::home_page::HomePage;
use crate::pages::info_hub_page::InfoHubPage;
use crate::pages::markets_page::MarketsPage;
use crate::pages::mlops_page::MlopsPage;
use crate::pages::newsfeed_page::NewsfeedPage;
use crate::pages::portfolio_page::PortfolioPage;
use crate::pages::settings_page::SettingsPage;

#[component]
pub fn App() -> impl IntoView {
    view! {
        <Router>
            <div class="flex h-screen w-screen overflow-hidden bg-bg text-ink">
                <Sidebar/>
                <main class="min-w-0 grow overflow-hidden">
                    <Routes>
                        <Route path="/" view=HomePage/>
                        <Route path="/dashboard" view=DashboardPage/>
                        <Route path="/markets" view=MarketsPage/>
                        <Route path="/portfolio" view=PortfolioPage/>
                        <Route path="/newsfeed" view=NewsfeedPage/>
                        <Route path="/info-hub" view=InfoHubPage/>
                        <Route path="/algorithms" view=AlgorithmsPage/>
                        <Route path="/mlops" view=MlopsPage/>
                        <Route path="/settings" view=SettingsPage/>
                    </Routes>
                </main>
            </div>
        </Router>
    }
}
