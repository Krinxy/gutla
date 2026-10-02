// ---
// Owner: Krinxy <dominic.bechtold@icloud.com>
// Contributors: Krinxy <dominic.bechtold@icloud.com>
// Last modified: 2026-10-02
// ---
use leptos::*;

#[component]
pub fn AlgoBadge(#[prop(into)] code: String) -> impl IntoView {
    view! {
        <span class="inline-flex flex-wrap items-center gap-1">
            {code.split('+').map(|part| view! {
                <span class="rounded-md bg-surface-2 px-1.5 py-0.5 font-mono text-[10px] font-bold text-ink-soft">{part.to_string()}</span>
            }).collect_view()}
        </span>
    }
}
