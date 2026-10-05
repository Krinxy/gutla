// ---
// Owner: Krinxy <dominic.bechtold@icloud.com>
// Contributors: Krinxy <dominic.bechtold@icloud.com>
// Last modified: 2026-10-05
// ---
use leptos::*;
use leptos_router::*;

use crate::app::ProfileDropdownSignal;
use crate::icons::Icon;

#[component]
pub fn PageHeader(
    #[prop(into)] title: String,
    #[prop(into, optional)] subtitle: String,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    let ProfileDropdownSignal(dropdown_open, dropdown_ref) =
        use_context::<ProfileDropdownSignal>().expect("ProfileDropdownSignal provided by App");

    view! {
        <div class="relative z-30 flex flex-col gap-0.5 px-1">
            <div class="flex h-9 items-center justify-between gap-3">
                <div class="flex min-w-0 items-center gap-3">
                    <A href="/" class="shrink-0">
                        <img src="media/logo-white.png" alt="gutla" class="h-5 w-5 object-contain" />
                    </A>
                    <h1 class="shrink-0 truncate text-[15px] font-extrabold">{title}</h1>
                    {children.map(|children| view! {
                        <div class="flex min-w-0 items-center gap-3">{children()}</div>
                    })}
                </div>
                <div class="relative shrink-0" node_ref=dropdown_ref>
                    <button
                        type="button"
                        class="glass-card flex h-8 w-8 items-center justify-center rounded-full text-ink-soft hover:text-ink"
                        on:click=move |_| dropdown_open.update(|open| *open = !*open)
                    >
                        <Icon kind="user" size=16/>
                    </button>
                    <Show when=move || dropdown_open.get()>
                        <div class="glass-panel absolute right-0 top-10 z-40 w-48 overflow-hidden rounded-xl p-1.5">
                            <A
                                href="/settings"
                                class="block rounded-lg px-3 py-2 text-[12px] font-medium text-ink-soft hover:bg-surface-2 hover:text-ink"
                                on:click=move |_| dropdown_open.set(false)
                            >
                                "Settings"
                            </A>
                            <A
                                href="/settings"
                                class="block rounded-lg px-3 py-2 text-[12px] font-medium text-ink-soft hover:bg-surface-2 hover:text-ink"
                                on:click=move |_| dropdown_open.set(false)
                            >
                                "Chart colors"
                            </A>
                            <div class="flex items-center justify-between rounded-lg px-3 py-2 text-[12px] font-medium text-ink-faint">
                                "API keys"
                                <span class="rounded-full bg-surface-2 px-1.5 py-0.5 text-[9px] uppercase text-ink-faint">"soon"</span>
                            </div>
                        </div>
                    </Show>
                </div>
            </div>
            {(!subtitle.is_empty()).then(|| view! {
                <div class="text-xs text-ink-faint">{subtitle}</div>
            })}
        </div>
    }
}
