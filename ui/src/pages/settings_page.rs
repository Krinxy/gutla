// ---
// Owner: Krinxy <dominic.bechtold@icloud.com>
// Contributors: Krinxy <dominic.bechtold@icloud.com>
// Last modified: 2026-09-26
// ---
use leptos::*;

use crate::handlers::settings_handler::SettingsHandler;
use crate::icons::Icon;

#[component]
pub fn SettingsPage() -> impl IntoView {
    let settings = create_resource(|| (), |_| async move { SettingsHandler::new().get_user_settings().await });

    view! {
        <div class="h-full p-4">
            {move || settings.get().map(|value| {
                let toggle_class = if value.notifications_enabled {
                    "flex h-[22px] w-[38px] items-center justify-end rounded-full bg-accent p-[3px]"
                } else {
                    "flex h-[22px] w-[38px] items-center justify-start rounded-full bg-surface-2 p-[3px]"
                };
                let dev_class = if value.environment == "dev" { "rounded-md bg-bg px-2.5 py-1 font-mono text-[11px] font-bold" } else { "rounded-md px-2.5 py-1 font-mono text-[11px] font-bold text-ink-faint" };
                let prod_class = if value.environment == "prod" { "rounded-md bg-bg px-2.5 py-1 font-mono text-[11px] font-bold" } else { "rounded-md px-2.5 py-1 font-mono text-[11px] font-bold text-ink-faint" };
                let mock_class = if value.mode == "mock" { "rounded-md bg-bg px-2.5 py-1 font-mono text-[11px] font-bold" } else { "rounded-md px-2.5 py-1 font-mono text-[11px] font-bold text-ink-faint" };
                let live_class = if value.mode == "live" { "rounded-md bg-bg px-2.5 py-1 font-mono text-[11px] font-bold" } else { "rounded-md px-2.5 py-1 font-mono text-[11px] font-bold text-ink-faint" };
                view! {
                    <div class="flex h-full gap-6">
                        <div class="flex w-[230px] shrink-0 flex-col items-start gap-3">
                            <div class="h-[60px] w-[60px] rounded-full bg-surface"></div>
                            <div>
                                <h2 class="text-base font-bold">{value.display_name}</h2>
                                <div class="mt-0.5 text-xs text-ink-faint">{value.role}</div>
                            </div>
                        </div>

                        <div class="flex min-w-0 max-w-[640px] grow flex-col gap-4">
                            <h1 class="text-[19px] font-bold">"Settings"</h1>

                            <div>
                                <h2 class="mb-2 text-[11px] font-bold uppercase tracking-wide text-ink-faint">"General"</h2>
                                <div class="rounded-xl border border-border bg-surface px-4">
                                    <div class="flex items-center justify-between border-b border-border py-3.5">
                                        <span class="text-[13px] font-medium">"Notifications"</span>
                                        <span class=toggle_class>
                                            <span class="h-[16px] w-[16px] rounded-full bg-accent-ink"></span>
                                        </span>
                                    </div>
                                    <div class="flex items-center justify-between border-b border-border py-3.5">
                                        <span class="text-[13px] font-medium">"Broker"</span>
                                        <span class="rounded-full bg-surface-2 px-2.5 py-1 text-[11px] font-bold text-ink-soft">{value.broker}</span>
                                    </div>
                                    <div class="flex items-center justify-between py-3.5">
                                        <span class="text-[13px] font-medium">"Theme"</span>
                                        <span class="rounded-full bg-surface-2 px-2.5 py-1 text-[11px] font-bold capitalize text-ink-soft">{value.theme}</span>
                                    </div>
                                </div>
                            </div>

                            <div>
                                <h2 class="mb-2 text-[11px] font-bold uppercase tracking-wide text-ink-faint">"Runtime \u{b7} config/config.yaml"</h2>
                                <div class="rounded-xl border border-border bg-surface px-4">
                                    <div class="flex items-center justify-between border-b border-border py-3.5">
                                        <span class="text-[13px] font-medium">"Environment"</span>
                                        <div class="flex gap-1.5 rounded-lg bg-surface-2 p-[3px]">
                                            <span class=dev_class>"dev"</span>
                                            <span class=prod_class>"prod"</span>
                                        </div>
                                    </div>
                                    <div class="flex items-center justify-between border-b border-border py-3.5">
                                        <span class="text-[13px] font-medium">"Mode"</span>
                                        <div class="flex gap-1.5 rounded-lg bg-surface-2 p-[3px]">
                                            <span class=mock_class>"mock"</span>
                                            <span class=live_class>"live"</span>
                                        </div>
                                    </div>
                                    <div class="flex items-center justify-between py-3.5">
                                        <span class="text-[13px] font-medium">"LLM hierarchy"</span>
                                        <span class="font-mono text-xs text-ink-soft">{value.llm_hierarchy}</span>
                                    </div>
                                </div>
                            </div>

                            <button type="button" class="flex items-center gap-2 self-start rounded-lg bg-accent px-5 py-2.5 text-[13px] font-bold text-accent-ink">
                                <Icon kind="check" size=16/>
                                "Save changes"
                            </button>
                        </div>
                    </div>
                }
            })}
        </div>
    }
}
