// ---
// Owner: Krinxy <dominic.bechtold@icloud.com>
// Contributors: Krinxy <dominic.bechtold@icloud.com>
// Last modified: 2026-09-26
// ---
use leptos::*;

use crate::components::layout::nav_item::NavItem;

#[component]
pub fn Sidebar() -> impl IntoView {
    view! {
        <nav class="flex w-[220px] shrink-0 flex-col border-r border-border bg-surface p-2.5">
            <div class="flex items-center gap-2.5 px-2 pb-4 pt-1.5">
                <div class="flex h-7 w-7 shrink-0 items-center justify-center rounded-lg bg-accent">
                    <span class="text-sm font-extrabold text-accent-ink">"g"</span>
                </div>
                <div>
                    <div class="text-[13px] font-bold">"gutla"</div>
                    <div class="text-[10px] text-ink-faint">"Trading bot"</div>
                </div>
            </div>

            <div class="px-2.5 pb-1.5 pt-3.5 text-[11px] font-bold uppercase tracking-wide text-ink-faint">"General"</div>
            <NavItem to="/" label="Home" icon_kind="home"/>
            <NavItem to="/dashboard" label="Dashboard" icon_kind="dashboard"/>
            <NavItem to="/markets" label="Markets" icon_kind="line-chart"/>
            <NavItem to="/portfolio" label="Portfolio" icon_kind="wallet"/>
            <NavItem to="/newsfeed" label="Newsfeed" icon_kind="newspaper"/>
            <NavItem to="/info-hub" label="Info Hub" icon_kind="radar"/>
            <NavItem to="/algorithms" label="Algorithms" icon_kind="share"/>
            <NavItem to="/mlops" label="MLOps" icon_kind="activity"/>

            <div class="px-2.5 pb-1.5 pt-3.5 text-[11px] font-bold uppercase tracking-wide text-ink-faint">"Account"</div>
            <NavItem to="/settings" label="Settings" icon_kind="settings"/>

            <div class="grow"></div>
        </nav>
    }
}
