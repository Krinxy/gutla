// ---
// Owner: Krinxy <dominic.bechtold@icloud.com>
// Contributors: Krinxy <dominic.bechtold@icloud.com>
// Last modified: 2026-10-05
// ---
use std::time::Duration;

use leptos::html::Div;
use leptos::*;
use leptos_router::*;
use wasm_bindgen::JsCast;

use crate::components::layout::expand_panel::ExpandPanel;
use crate::components::layout::intro_splash::IntroSplash;
use crate::components::layout::nav_dock::NavDock;
use crate::infra::chart_color_preference::ChartColorPreference;
use crate::infra::transparency_preference::TransparencyPreference;
use crate::infra::window_capture_reporter::WindowCaptureReporter;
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

#[derive(Clone, Copy)]
pub struct TransparentModeSignal(pub RwSignal<bool>);

#[derive(Clone, Copy)]
pub struct ChartColorSignal(pub RwSignal<String>, pub RwSignal<String>);

#[derive(Clone, Copy)]
pub struct ProfileDropdownSignal(pub RwSignal<bool>, pub NodeRef<Div>);

#[component]
pub fn App() -> impl IntoView {
    let intro_done = create_rw_signal(false);
    let dock_visible = create_rw_signal(false);
    let dock_instant = create_rw_signal(true);
    let expanded = create_rw_signal(false);
    let active_route = create_rw_signal(String::from("/"));
    let transparent_mode = create_rw_signal(TransparencyPreference::new().get_enabled());
    provide_context(TransparentModeSignal(transparent_mode));

    let chart_up_color = create_rw_signal(ChartColorPreference::new().get_up_color());
    let chart_down_color = create_rw_signal(ChartColorPreference::new().get_down_color());
    provide_context(ChartColorSignal(chart_up_color, chart_down_color));

    let profile_dropdown_open = create_rw_signal(false);
    let profile_dropdown_ref = create_node_ref::<Div>();
    provide_context(ProfileDropdownSignal(profile_dropdown_open, profile_dropdown_ref));

    window_event_listener(ev::mousedown, move |event| {
        if !profile_dropdown_open.get_untracked() {
            return;
        }
        let Some(container) = profile_dropdown_ref.get_untracked() else {
            return;
        };
        if let Some(target) = event.target().and_then(|target| target.dyn_into::<web_sys::Node>().ok()) {
            if container.contains(Some(&target)) {
                return;
            }
        }
        profile_dropdown_open.set(false);
    });

    create_effect(move |_| {
        let enabled = transparent_mode.get();
        if let Some(root) = web_sys::window().and_then(|window| window.document()).and_then(|document| document.document_element()) {
            let _ = root.set_attribute("data-transparent", if enabled { "true" } else { "false" });
        }
    });

    window_event_listener(ev::keydown, move |event| {
        if event.ctrl_key() && event.alt_key() && event.code() == "Space" {
            event.prevent_default();
            if dock_instant.get_untracked() {
                return;
            }
            dock_visible.update(|visible| *visible = !*visible);
            if !dock_visible.get_untracked() {
                expanded.set(false);
            }
        } else if event.key() == "Escape" {
            if profile_dropdown_open.get_untracked() {
                profile_dropdown_open.set(false);
            } else {
                expanded.set(false);
            }
        } else if event.key() == "F5" {
            event.prevent_default();
            if let Some(window) = web_sys::window() {
                let _ = window.location().reload();
            }
        }
    });

    let report_capture_region = move |capture_all: bool, dock_is_visible: bool| {
        let selector = if dock_is_visible { ".glass-dock" } else { ".dock-hover-strip" };
        WindowCaptureReporter::new().report(capture_all, selector);
    };

    create_effect(move |_| {
        let capture_all = expanded.get() || !intro_done.get();
        let dock_is_visible = dock_visible.get();
        report_capture_region(capture_all, dock_is_visible);
    });

    window_event_listener(ev::resize, move |_| {
        let capture_all = expanded.get_untracked() || !intro_done.get_untracked();
        let dock_is_visible = dock_visible.get_untracked();
        report_capture_region(capture_all, dock_is_visible);
    });

    view! {
        <Router>
            <ExpandPanel expanded=expanded>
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
            </ExpandPanel>
            <NavDock visible=dock_visible expanded=expanded active_route=active_route instant=dock_instant/>
            <Show when=move || !intro_done.get()>
                <IntroSplash on_done=move |_| {
                    intro_done.set(true);
                    dock_visible.set(true);
                    set_timeout(move || dock_instant.set(false), Duration::from_millis(50));
                }/>
            </Show>
        </Router>
    }
}
