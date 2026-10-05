// ---
// Owner: Krinxy <dominic.bechtold@icloud.com>
// Contributors: Krinxy <dominic.bechtold@icloud.com>
// Last modified: 2026-10-05
// ---
use leptos::*;

use crate::app::{ChartColorSignal, TransparentModeSignal};
use crate::components::layout::page_header::PageHeader;
use crate::handlers::settings_handler::SettingsHandler;
use crate::handlers::window_size_handler::WindowSizeHandler;
use crate::icons::Icon;
use crate::infra::chart_color_preference::ChartColorPreference;
use crate::infra::transparency_preference::TransparencyPreference;

const WINDOW_SIZE_PRESETS: &[(u32, u32, &str)] = &[
    (1920, 1080, "1920 \u{d7} 1080 \u{b7} Full HD"),
    (1600, 900, "1600 \u{d7} 900"),
    (1366, 768, "1366 \u{d7} 768"),
    (1280, 720, "1280 \u{d7} 720"),
    (1080, 1920, "1080 \u{d7} 1920 \u{b7} portrait"),
    (900, 1600, "900 \u{d7} 1600 \u{b7} portrait"),
];

#[component]
pub fn SettingsPage() -> impl IntoView {
    let settings = create_resource(|| (), |_| async move { SettingsHandler::new().get_user_settings().await });
    let transparent_mode = use_context::<TransparentModeSignal>().expect("TransparentModeSignal provided by App").0;

    let window_size = create_resource(|| (), |_| async move { WindowSizeHandler::new().get_size().await });
    let on_window_size_change = move |event: ev::Event| {
        let value = event_target_value(&event);
        let Some((width, height)) = value.split_once('x').and_then(|(w, h)| Some((w.parse().ok()?, h.parse().ok()?))) else {
            return;
        };
        wasm_bindgen_futures::spawn_local(async move {
            WindowSizeHandler::new().set_size(width, height).await;
        });
    };

    let toggle_transparent_mode = move |_| {
        let enabled = !transparent_mode.get_untracked();
        transparent_mode.set(enabled);
        TransparencyPreference::new().set_enabled(enabled);
    };

    let transparent_toggle_class = move || {
        if transparent_mode.get() {
            "flex h-[22px] w-[38px] items-center justify-end rounded-full bg-accent p-[3px]"
        } else {
            "flex h-[22px] w-[38px] items-center justify-start rounded-full bg-surface-2 p-[3px]"
        }
    };

    let ChartColorSignal(chart_up_color, chart_down_color) = use_context::<ChartColorSignal>().expect("ChartColorSignal provided by App");

    let on_up_color_change = move |event: ev::Event| {
        let value = event_target_value(&event);
        chart_up_color.set(value.clone());
        ChartColorPreference::new().set_colors(&value, &chart_down_color.get_untracked());
    };
    let on_down_color_change = move |event: ev::Event| {
        let value = event_target_value(&event);
        chart_down_color.set(value.clone());
        ChartColorPreference::new().set_colors(&chart_up_color.get_untracked(), &value);
    };

    view! {
        <div class="flex h-full flex-col gap-4 p-4">
            <PageHeader title="settings"/>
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
                    <div class="flex min-h-0 grow gap-6">
                        <div class="flex w-[230px] shrink-0 flex-col items-start gap-3">
                            <div class="h-[60px] w-[60px] rounded-full bg-surface"></div>
                            <div>
                                <h2 class="text-base font-bold">{value.display_name}</h2>
                                <div class="mt-0.5 text-xs text-ink-faint">{value.role}</div>
                            </div>
                        </div>

                        <div class="flex min-w-0 max-w-[640px] grow flex-col gap-4">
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
                                <h2 class="mb-2 text-[11px] font-bold uppercase tracking-wide text-ink-faint">"Appearance"</h2>
                                <div class="rounded-xl border border-border bg-surface px-4">
                                    <div class="flex items-center justify-between py-3.5">
                                        <div>
                                            <span class="text-[13px] font-medium">"Transparent mode"</span>
                                            <div class="mt-0.5 text-xs text-ink-faint">"Dock and panel show the desktop through them"</div>
                                        </div>
                                        <button type="button" class=transparent_toggle_class on:click=toggle_transparent_mode>
                                            <span class="h-[16px] w-[16px] rounded-full bg-accent-ink"></span>
                                        </button>
                                    </div>
                                    <div class="flex items-center justify-between border-b border-border py-3.5">
                                        <div>
                                            <span class="text-[13px] font-medium">"Window size"</span>
                                            <div class="mt-0.5 text-xs text-ink-faint">"Applies immediately, kept on this machine"</div>
                                        </div>
                                        <select
                                            class="glass-card rounded-xl bg-transparent px-2.5 py-1.5 text-[12px] font-medium outline-none"
                                            on:change=on_window_size_change
                                        >
                                            {move || {
                                                let current = window_size.get().flatten();
                                                WINDOW_SIZE_PRESETS.iter().map(|(width, height, label)| {
                                                    let value = format!("{width}x{height}");
                                                    let selected = current.map(|size| size.width == *width && size.height == *height).unwrap_or(false);
                                                    view! { <option value=value.clone() selected=selected>{*label}</option> }
                                                }).collect_view()
                                            }}
                                        </select>
                                    </div>
                                    <div class="flex items-center justify-between py-3.5">
                                        <span class="text-[13px] font-medium">"Chart colors"</span>
                                        <div class="flex items-center gap-3">
                                            <label class="flex items-center gap-1.5 text-[11px] text-ink-faint">
                                                "up"
                                                <input
                                                    type="color"
                                                    class="h-6 w-8 cursor-pointer rounded border border-border bg-transparent"
                                                    prop:value=move || chart_up_color.get()
                                                    on:input=on_up_color_change
                                                />
                                            </label>
                                            <label class="flex items-center gap-1.5 text-[11px] text-ink-faint">
                                                "down"
                                                <input
                                                    type="color"
                                                    class="h-6 w-8 cursor-pointer rounded border border-border bg-transparent"
                                                    prop:value=move || chart_down_color.get()
                                                    on:input=on_down_color_change
                                                />
                                            </label>
                                        </div>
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
