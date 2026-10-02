// ---
// Owner: Krinxy <dominic.bechtold@icloud.com>
// Contributors: Krinxy <dominic.bechtold@icloud.com>
// Last modified: 2026-10-02
// ---
use leptos::*;

use crate::components::layout::nav_dock_item::NavDockItem;

#[component]
pub fn NavDock(visible: RwSignal<bool>) -> impl IntoView {
    let dock_class = move || {
        if visible.get() {
            "glass-dock fixed bottom-5 left-1/2 z-50 flex -translate-x-1/2 items-center gap-2 rounded-[28px] p-2 opacity-100 transition-all duration-300"
        } else {
            "glass-dock pointer-events-none fixed bottom-5 left-1/2 z-50 flex -translate-x-1/2 translate-y-24 items-center gap-2 rounded-[28px] p-2 opacity-0 transition-all duration-300"
        }
    };

    view! {
        <div class="fixed inset-x-0 bottom-0 z-40 h-5" on:mouseenter=move |_| visible.set(true)></div>
        <nav class=dock_class>
            <NavDockItem to="/" label="Home" icon_kind="home"/>
            <NavDockItem to="/dashboard" label="Dashboard" icon_kind="dashboard"/>
            <NavDockItem to="/markets" label="Markets" icon_kind="line-chart"/>
            <NavDockItem to="/orders" label="Orders" icon_kind="list"/>
            <NavDockItem to="/portfolio" label="Portfolio" icon_kind="wallet"/>
            <NavDockItem to="/newsfeed" label="Newsfeed" icon_kind="newspaper"/>
            <NavDockItem to="/info-hub" label="Info Hub" icon_kind="radar"/>
            <NavDockItem to="/algorithms" label="Algorithms" icon_kind="share"/>
            <NavDockItem to="/mlops" label="MLOps" icon_kind="activity"/>
            <div class="mx-1 h-7 w-px bg-border"></div>
            <NavDockItem to="/settings" label="Settings" icon_kind="settings"/>
        </nav>
    }
}
