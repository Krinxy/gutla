// ---
// Owner: Krinxy <dominic.bechtold@icloud.com>
// Contributors: Krinxy <dominic.bechtold@icloud.com>
// Last modified: 2026-10-05
// ---
use leptos::*;

use crate::components::layout::page_header::PageHeader;
use crate::handlers::signals_handler::SignalsHandler;
use crate::infra::date_format::DateFormat;

#[component]
pub fn UncertainSignalsPage() -> impl IntoView {
    let signals = create_resource(|| (), |_| async move { SignalsHandler::new().get_uncertain_signals().await });
    let threshold_percent = SignalsHandler::UNCERTAIN_THRESHOLD * 100.0;

    let weakest = move || {
        let mut sums: Vec<(String, f64, u32)> = Vec::new();
        for signal in signals.get().unwrap_or_default() {
            for vote in signal.votes {
                match sums.iter_mut().find(|entry| entry.0 == vote.code) {
                    Some(entry) => {
                        entry.1 += vote.confidence;
                        entry.2 += 1;
                    }
                    None => sums.push((vote.code, vote.confidence, 1)),
                }
            }
        }
        let mut averages: Vec<(String, f64)> = sums.into_iter().map(|(code, sum, count)| (code, sum / count as f64)).collect();
        averages.sort_by(|left, right| left.1.partial_cmp(&right.1).unwrap_or(std::cmp::Ordering::Equal));
        averages
    };

    view! {
        <div class="flex h-full flex-col gap-3 p-4">
            <PageHeader
                title="unsure signals"
                subtitle=format!("Moments where the weighted algo combination stayed below {threshold_percent:.0}% confidence")
            />
            <div class="glass-card flex items-center gap-4 rounded-2xl p-3.5">
                <span class="font-mono text-[13px] font-extrabold">{move || signals.get().unwrap_or_default().len()}</span>
                <span class="text-[11px] font-bold uppercase tracking-wide text-ink-soft">"Weakest algos in these moments"</span>
                {move || weakest().into_iter().map(|(code, average)| view! {
                    <span class="rounded-full bg-surface-2 px-2.5 py-1 font-mono text-[11px]">
                        <span class="font-bold">{code}</span>
                        <span class="text-ink-faint">{format!("  avg {:.0}%", average * 100.0)}</span>
                    </span>
                }).collect_view()}
            </div>
            <div class="grid min-h-0 grow grid-cols-2 content-start gap-3 overflow-y-auto">
                {move || signals.get().unwrap_or_default().into_iter().map(|signal| {
                    let combined = signal.combined_confidence();
                    let disagrees = signal.votes_disagree();
                    let split = signal.action_split();
                    view! {
                        <div class="glass-card rounded-2xl p-4">
                            <div class="flex items-center justify-between">
                                <div class="flex items-center gap-2">
                                    <span class="font-mono text-[14px] font-extrabold">{signal.symbol.clone()}</span>
                                    {disagrees.then(|| view! {
                                        <span class="rounded-full bg-down-bg px-2 py-0.5 text-[9px] font-bold text-down">"votes split"</span>
                                    })}
                                </div>
                                <span class="font-mono text-[10px] text-ink-faint">{DateFormat::short_datetime(&signal.time)}</span>
                            </div>
                            {disagrees.then(|| view! {
                                <div class="mt-1 flex gap-2 text-[10px] text-ink-faint">
                                    {split.into_iter().map(|(action, count)| view! {
                                        <span>{format!("{count}\u{d7} {action}")}</span>
                                    }).collect_view()}
                                </div>
                            })}
                            <div class="relative mt-3 h-2 rounded-full bg-surface-2">
                                <div class="h-full rounded-full bg-accent" style=format!("width: {:.1}%", combined * 100.0)></div>
                                <div class="absolute -top-1 h-4 w-0.5 bg-white/70" style=format!("left: {threshold_percent}%")></div>
                            </div>
                            <div class="mt-1 flex justify-between font-mono text-[10px] text-ink-faint">
                                <span>{format!("combined {:.0}%", combined * 100.0)}</span>
                                <span>{format!("threshold {threshold_percent:.0}%")}</span>
                            </div>
                            <div class="mt-3 flex flex-col gap-1">
                                {signal.votes.into_iter().map(|vote| {
                                    let color = match vote.action.as_str() {
                                        "BUY" => "text-up",
                                        "SELL" => "text-down",
                                        _ => "text-ink-soft",
                                    };
                                    view! {
                                        <div class="grid grid-cols-[60px_50px_1fr_1fr] items-center font-mono text-[11px]">
                                            <span class="font-bold">{vote.code}</span>
                                            <span class=format!("font-bold {color}")>{vote.action}</span>
                                            <span class="text-ink-faint">{format!("conf {:.0}%", vote.confidence * 100.0)}</span>
                                            <span class="text-right text-ink-faint">{format!("weight {:.0}% \u{2192} {:.1}", vote.weight * 100.0, vote.weight * vote.confidence * 100.0)}</span>
                                        </div>
                                    }
                                }).collect_view()}
                            </div>
                        </div>
                    }
                }).collect_view()}
            </div>
        </div>
    }
}
