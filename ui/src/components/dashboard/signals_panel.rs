// ---
// Owner: Krinxy <dominic.bechtold@icloud.com>
// Contributors: Krinxy <dominic.bechtold@icloud.com>
// Last modified: 2026-09-26
// ---
use leptos::*;

use crate::handlers::signals_handler::SignalsHandler;

#[component]
pub fn SignalsPanel() -> impl IntoView {
    let signals = create_resource(|| (), |_| async move { SignalsHandler::new().get_signals().await });

    view! {
        <div class="flex h-full flex-col rounded-xl border border-border bg-surface p-2.5">
            <div class="mb-1.5 text-[10px] text-ink-faint">"Signals"</div>
            <div class="flex flex-col gap-0.5">
                {move || signals.get().unwrap_or_default().into_iter().map(|signal| {
                    let color = if signal.positive { "text-up" } else { "text-down" };
                    view! {
                        <div class="flex justify-between text-[11px]">
                            <span class=format!("font-mono font-extrabold {color}")>{format!("{} {}", signal.action, signal.symbol)}</span>
                            <span class="font-mono text-ink-faint">{format!("{:.2}", signal.confidence)}</span>
                        </div>
                    }
                }).collect_view()}
            </div>
        </div>
    }
}
