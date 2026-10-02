// ---
// Owner: Krinxy <dominic.bechtold@icloud.com>
// Contributors: Krinxy <dominic.bechtold@icloud.com>
// Last modified: 2026-10-02
// ---
use leptos::*;
use leptos_router::*;

#[component]
pub fn PageHeader(#[prop(into)] title: String, #[prop(into)] subtitle: String) -> impl IntoView {
    view! {
        <div class="flex items-end justify-between px-1">
            <div>
                <h1 class="text-[19px] font-bold">{title}</h1>
                <div class="mt-0.5 text-xs text-ink-faint">{subtitle}</div>
            </div>
            <A href="/" class="text-[11px] font-medium text-ink-soft hover:text-ink">"\u{2190} Home"</A>
        </div>
    }
}
