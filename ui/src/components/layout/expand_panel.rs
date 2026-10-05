// ---
// Owner: Krinxy <dominic.bechtold@icloud.com>
// Contributors: Krinxy <dominic.bechtold@icloud.com>
// Last modified: 2026-10-05
// ---
use leptos::*;

#[component]
pub fn ExpandPanel(expanded: RwSignal<bool>, children: Children) -> impl IntoView {
    let panel_class = move || {
        if expanded.get() {
            "glass-panel fixed left-6 right-6 top-6 bottom-28 z-30 overflow-hidden rounded-[32px] opacity-100 scale-100 transition-all duration-300 ease-out"
        } else {
            "glass-panel pointer-events-none fixed left-6 right-6 top-6 bottom-28 z-30 overflow-hidden rounded-[32px] opacity-0 scale-[0.97] transition-all duration-300 ease-out"
        }
    };

    view! {
        <div class=panel_class>
            <div class="h-full w-full overflow-y-auto">{children()}</div>
        </div>
    }
}
