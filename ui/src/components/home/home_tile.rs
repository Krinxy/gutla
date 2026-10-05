// ---
// Owner: Krinxy <dominic.bechtold@icloud.com>
// Contributors: Krinxy <dominic.bechtold@icloud.com>
// Last modified: 2026-10-05
// ---
use leptos::*;
use leptos_router::*;

use crate::icons::Icon;

#[component]
pub fn HomeTile(
    #[prop(into)] href: String,
    #[prop(into)] title: String,
    #[prop(into)] icon_kind: String,
    children: Children,
) -> impl IntoView {
    view! {
        <A href=href class="glass-card group flex h-full min-h-0 flex-col rounded-2xl p-3.5 transition-transform hover:-translate-y-0.5">
            <div class="flex items-center gap-2 text-ink-soft">
                <Icon kind=icon_kind size=15/>
                <span class="grow text-[11px] font-bold uppercase tracking-wide">{title}</span>
                <span class="flex h-5 w-5 items-center justify-center rounded-full bg-surface-2 text-ink-soft transition-colors group-hover:bg-accent group-hover:text-accent-ink">
                    <Icon kind="chevron-right" size=12/>
                </span>
            </div>
            <div class="mt-2.5 flex min-h-0 grow flex-col gap-1.5 overflow-hidden">{children()}</div>
        </A>
    }
}
