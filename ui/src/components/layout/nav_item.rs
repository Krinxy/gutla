// ---
// Owner: Krinxy <dominic.bechtold@icloud.com>
// Contributors: Krinxy <dominic.bechtold@icloud.com>
// Last modified: 2026-09-26
// ---
use leptos::*;
use leptos_router::*;

use crate::icons::Icon;

#[component]
pub fn NavItem(
    #[prop(into)] to: String,
    #[prop(into)] label: String,
    #[prop(into)] icon_kind: String,
) -> impl IntoView {
    let location = use_location();
    let to_for_class = to.clone();
    let class = move || {
        if location.pathname.get() == to_for_class {
            "flex items-center gap-2.5 rounded-lg px-2.5 py-2 text-[13px] font-medium bg-surface-2 text-ink [&>svg]:stroke-accent"
        } else {
            "flex items-center gap-2.5 rounded-lg px-2.5 py-2 text-[13px] font-medium text-ink-soft"
        }
    };
    view! {
        <A href=to class=class>
            <Icon kind=icon_kind/>
            {label}
        </A>
    }
}
