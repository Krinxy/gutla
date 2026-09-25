// ---
// Owner: Krinxy <dominic.bechtold@icloud.com>
// Contributors: Krinxy <dominic.bechtold@icloud.com>
// Last modified: 2026-09-26
// ---
use leptos::*;

use crate::handlers::positions_handler::PositionsHandler;

#[component]
pub fn PositionsPanel() -> impl IntoView {
    let positions = create_resource(|| (), |_| async move { PositionsHandler::new().get_positions().await });

    view! {
        <div class="flex h-full flex-col rounded-xl border border-border bg-surface p-2.5">
            <div class="mb-1.5 text-[10px] text-ink-faint">"Positions"</div>
            <div class="flex flex-col gap-0.5">
                {move || positions.get().unwrap_or_default().into_iter().map(|position| {
                    let color = if position.positive { "text-up" } else { "text-down" };
                    view! {
                        <div class="flex justify-between text-[11px]">
                            <span class="font-mono font-bold">{position.symbol}</span>
                            <span class=format!("font-mono {color}")>{format!("{} {}", position.side, position.change_percent)}</span>
                        </div>
                    }
                }).collect_view()}
            </div>
        </div>
    }
}
