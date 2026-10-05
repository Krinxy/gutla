// ---
// Owner: Krinxy <dominic.bechtold@icloud.com>
// Contributors: Krinxy <dominic.bechtold@icloud.com>
// Last modified: 2026-10-05
// ---
use leptos::*;
use leptos_router::*;

use crate::app::TransparentModeSignal;
use crate::components::layout::nav_dock_item::NavDockItem;
use crate::infra::transparency_preference::TransparencyPreference;

#[component]
pub fn NavDock(
    visible: RwSignal<bool>,
    expanded: RwSignal<bool>,
    active_route: RwSignal<String>,
    instant: RwSignal<bool>,
) -> impl IntoView {
    let location = use_location();
    create_effect(move |_| {
        active_route.set(location.pathname.get());
    });

    let transparent_mode = use_context::<TransparentModeSignal>().expect("TransparentModeSignal provided by App").0;
    let on_context_menu = move |event: ev::MouseEvent| {
        event.prevent_default();
        let enabled = !transparent_mode.get_untracked();
        transparent_mode.set(enabled);
        TransparencyPreference::new().set_enabled(enabled);
    };

    let dock_class = move || {
        let transition = if instant.get() { "" } else { "transition-opacity duration-300" };
        if visible.get() {
            format!("glass-dock fixed bottom-5 left-1/2 z-50 flex -translate-x-1/2 items-center gap-2 rounded-[28px] p-2 opacity-100 {transition}")
        } else {
            format!("glass-dock pointer-events-none fixed bottom-5 left-1/2 z-50 flex -translate-x-1/2 items-center gap-2 rounded-[28px] p-2 opacity-0 {transition}")
        }
    };

    view! {
        <div
            class="dock-hover-strip fixed inset-x-0 bottom-0 z-40 h-5"
            on:mouseenter=move |_| {
                if !instant.get_untracked() {
                    visible.set(true);
                }
            }
        ></div>
        <nav class=dock_class data-tauri-drag-region="true" on:contextmenu=on_context_menu>
            <div class="mr-1 h-7 w-1.5 shrink-0 cursor-move rounded-full bg-border" data-tauri-drag-region="true"></div>
            <NavDockItem to="/" label="Home" icon_kind="home" expanded=expanded active_route=active_route/>
            <NavDockItem to="/dashboard" label="Dashboard" icon_kind="dashboard" expanded=expanded active_route=active_route/>
            <NavDockItem to="/markets" label="Markets" icon_kind="line-chart" expanded=expanded active_route=active_route/>
            <NavDockItem to="/orders" label="Orders" icon_kind="list" expanded=expanded active_route=active_route/>
            <NavDockItem to="/portfolio" label="Portfolio" icon_kind="wallet" expanded=expanded active_route=active_route/>
            <NavDockItem to="/newsfeed" label="Newsfeed" icon_kind="newspaper" expanded=expanded active_route=active_route/>
            <NavDockItem to="/info-hub" label="Info Hub" icon_kind="radar" expanded=expanded active_route=active_route/>
            <NavDockItem to="/algorithms" label="Algorithms" icon_kind="share" expanded=expanded active_route=active_route/>
            <NavDockItem to="/mlops" label="MLOps" icon_kind="activity" expanded=expanded active_route=active_route/>
            <div class="mx-1 h-7 w-px bg-border"></div>
            <NavDockItem to="/settings" label="Settings" icon_kind="settings" expanded=expanded active_route=active_route/>
        </nav>
    }
}
