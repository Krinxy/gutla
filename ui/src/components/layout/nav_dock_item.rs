// ---
// Owner: Krinxy <dominic.bechtold@icloud.com>
// Contributors: Krinxy <dominic.bechtold@icloud.com>
// Last modified: 2026-10-02
// ---
use leptos::*;
use leptos_router::*;

use crate::icons::Icon;

#[component]
pub fn NavDockItem(
    #[prop(into)] to: String,
    #[prop(into)] label: String,
    #[prop(into)] icon_kind: String,
) -> impl IntoView {
    let location = use_location();
    let target = to.clone();
    let is_active = create_memo(move |_| location.pathname.get() == target);

    let class = move || {
        if is_active.get() {
            "glass-dock-item glass-dock-item-active group relative flex h-11 w-11 items-center justify-center rounded-2xl text-accent"
        } else {
            "glass-dock-item group relative flex h-11 w-11 items-center justify-center rounded-2xl text-ink-soft hover:text-ink"
        }
    };
    let dot_class = move || {
        if is_active.get() {
            "absolute -bottom-1.5 h-1 w-1 rounded-full bg-accent"
        } else {
            "hidden"
        }
    };

    view! {
        <A href=to class=class>
            <Icon kind=icon_kind size=20/>
            <span class="glass-card pointer-events-none absolute -top-10 whitespace-nowrap rounded-lg px-2.5 py-1 text-[11px] font-medium opacity-0 transition-opacity group-hover:opacity-100">
                {label}
            </span>
            <span class=dot_class></span>
        </A>
    }
}
