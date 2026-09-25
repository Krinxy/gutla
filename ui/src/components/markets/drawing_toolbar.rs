// ---
// Owner: Krinxy <dominic.bechtold@icloud.com>
// Contributors: Krinxy <dominic.bechtold@icloud.com>
// Last modified: 2026-09-26
// ---
use leptos::*;

use crate::icons::Icon;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum DrawingTool {
    Cursor,
    Trendline,
    Ray,
    Freehand,
    Fib,
    Eraser,
}

#[component]
pub fn DrawingToolbar(tool: RwSignal<DrawingTool>) -> impl IntoView {
    let tools: Vec<(DrawingTool, &'static str, &'static str)> = vec![
        (DrawingTool::Cursor, "Cursor", "cursor"),
        (DrawingTool::Trendline, "Trendline", "trend-up"),
        (DrawingTool::Ray, "Horizontal ray", "minus"),
        (DrawingTool::Freehand, "Freehand", "pencil"),
        (DrawingTool::Fib, "Fibonacci", "triangle"),
    ];

    view! {
        <div class="mr-2 flex flex-col gap-1 border-r border-border pr-2">
            {tools.into_iter().map(|(candidate, label, icon_kind)| {
                let class = move || if tool.get() == candidate {
                    "flex h-8 w-8 items-center justify-center rounded-lg bg-accent text-accent-ink"
                } else {
                    "flex h-8 w-8 items-center justify-center rounded-lg text-ink-soft"
                };
                view! {
                    <button type="button" aria-label=label class=class on:click=move |_| tool.set(candidate)>
                        <Icon kind=icon_kind size=15/>
                    </button>
                }
            }).collect_view()}
            <div class="grow"></div>
            <button
                type="button"
                aria-label="Erase drawings"
                class="flex h-8 w-8 items-center justify-center rounded-lg text-down"
                on:click=move |_| tool.set(DrawingTool::Eraser)
            >
                <Icon kind="eraser" size=15/>
            </button>
        </div>
    }
}
