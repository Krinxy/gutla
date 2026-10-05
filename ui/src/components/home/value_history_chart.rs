// ---
// Owner: Krinxy <dominic.bechtold@icloud.com>
// Contributors: Krinxy <dominic.bechtold@icloud.com>
// Last modified: 2026-10-05
// ---
use leptos::*;

use crate::handlers::portfolio_handler::{ValueMoveAttribution, ValuePoint};
use crate::infra::number_format::NumberFormat;

fn x_of(index: usize, count: usize) -> f64 {
    if count > 1 {
        index as f64 / (count - 1) as f64 * 100.0
    } else {
        0.0
    }
}

#[component]
pub fn ValueHistoryChart(
    #[prop(into)] points: Signal<Vec<ValuePoint>>,
    #[prop(optional, into)] attribution: Option<Signal<Vec<ValueMoveAttribution>>>,
) -> impl IntoView {
    let hover = create_rw_signal(Option::<usize>::None);
    let selected = create_rw_signal(Option::<usize>::None);

    let bounds = move || {
        let values: Vec<f64> = points.get().iter().map(|point| point.value).collect();
        let min = values.iter().cloned().fold(f64::INFINITY, f64::min);
        let max = values.iter().cloned().fold(f64::NEG_INFINITY, f64::max);
        if !min.is_finite() || !max.is_finite() {
            return (0.0, 1.0);
        }
        let range = (max - min).max(1.0);
        (min - range * 0.15, max + range * 0.1)
    };
    let y_of = move |value: f64| {
        let (low, high) = bounds();
        100.0 - (value - low) / (high - low) * 100.0
    };

    let line_path = move || {
        let current = points.get();
        let count = current.len();
        current
            .iter()
            .enumerate()
            .map(|(index, point)| format!("{}{:.2} {:.2}", if index == 0 { "M" } else { "L" }, x_of(index, count), y_of(point.value)))
            .collect::<Vec<_>>()
            .join(" ")
    };
    let area_path = move || format!("{} L 100 100 L 0 100 Z", line_path());

    let on_move = move |event: ev::MouseEvent| {
        let count = points.with(|current| current.len());
        if count < 2 {
            return;
        }
        let target = event_target::<web_sys::HtmlElement>(&event);
        let width = target.offset_width() as f64;
        if width <= 0.0 {
            return;
        }
        let ratio = (event.offset_x() as f64 / width).clamp(0.0, 1.0);
        hover.set(Some((ratio * (count - 1) as f64).round() as usize));
    };

    let on_click = move |_: ev::MouseEvent| {
        let Some(index) = hover.get_untracked() else {
            return;
        };
        selected.update(|current| {
            *current = if *current == Some(index) { None } else { Some(index) };
        });
    };

    let selected_attribution = move || {
        let index = selected.get()?;
        let label = points.get().get(index)?.label.clone();
        attribution.and_then(|signal| signal.get().into_iter().find(|row| row.label == label))
    };

    let axis_labels = move || {
        let (low, high) = bounds();
        let middle = (low + high) / 2.0;
        [high, middle, low].into_iter().map(|value| view! { <span>{NumberFormat::usd(value.round())}</span> }).collect_view()
    };

    view! {
        <div class="flex h-full flex-col">
            <div class="flex min-h-0 grow gap-2">
                <div class="flex w-16 shrink-0 flex-col justify-between text-right font-mono text-[10px] text-ink-faint">{axis_labels}</div>
                <div class="relative min-h-0 grow cursor-crosshair" on:mousemove=on_move on:mouseleave=move |_| hover.set(None) on:click=on_click>
                    <svg class="pointer-events-none absolute inset-0 h-full w-full" viewBox="0 0 100 100" preserveAspectRatio="none">
                        <line x1="0" x2="100" y1="0" y2="0" stroke="rgba(255,255,255,0.10)" stroke-width="1" vector-effect="non-scaling-stroke"></line>
                        <line x1="0" x2="100" y1="50" y2="50" stroke="rgba(255,255,255,0.10)" stroke-width="1" vector-effect="non-scaling-stroke"></line>
                        <line x1="0" x2="100" y1="100" y2="100" stroke="rgba(255,255,255,0.10)" stroke-width="1" vector-effect="non-scaling-stroke"></line>
                        <path d=area_path fill="var(--color-accent)" fill-opacity="0.16"></path>
                        <path
                            d=line_path
                            fill="none"
                            stroke="var(--color-accent)"
                            stroke-width="2"
                            stroke-linejoin="round"
                            stroke-linecap="round"
                            vector-effect="non-scaling-stroke"
                        ></path>
                    </svg>
                    {move || hover.get().and_then(|index| {
                        let current = points.get();
                        let count = current.len();
                        current.get(index).cloned().map(|point| {
                            let left = x_of(index, count);
                            let top = y_of(point.value);
                            let tooltip_shift = if left > 70.0 { "-translate-x-full" } else { "translate-x-0" };
                            view! {
                                <div class="pointer-events-none absolute inset-y-0 w-px bg-white/25" style=format!("left: {left}%")></div>
                                <div
                                    class="pointer-events-none absolute h-2.5 w-2.5 -translate-x-1/2 -translate-y-1/2 rounded-full border-2 border-black/60 bg-accent"
                                    style=format!("left: {left}%; top: {top}%")
                                ></div>
                                <div class=format!("glass-card pointer-events-none absolute top-1 rounded-lg px-2.5 py-1.5 {tooltip_shift}") style=format!("left: {left}%")>
                                    <div class="text-[10px] text-ink-faint">{point.label}</div>
                                    <div class="font-mono text-[12px] font-bold">{NumberFormat::usd(point.value)}</div>
                                </div>
                            }
                        })
                    })}
                </div>
            </div>
            <div class="ml-[72px] mt-1.5 flex justify-between font-mono text-[10px] text-ink-faint">
                {move || points.get().into_iter().map(|point| view! { <span>{point.label}</span> }).collect_view()}
            </div>
            {move || selected_attribution().map(|row| {
                let has_deposit = row.deposit_usd.abs() > 0.5;
                let trade_color = if row.trade_pnl_usd >= 0.0 { "text-up" } else { "text-down" };
                let trade_reason = if row.trade_pnl_usd >= 0.0 { "trade gains" } else { "trade losses" };
                view! {
                    <div class="ml-[72px] mt-2 flex items-center gap-4 rounded-lg bg-surface-2 px-2.5 py-1.5 text-[11px]">
                        <span class="font-bold text-ink-soft">{format!("{} move", row.label)}</span>
                        {has_deposit.then(|| view! {
                            <span class="text-ink-faint">{format!("deposit {}", NumberFormat::signed_usd(row.deposit_usd))}</span>
                        })}
                        <span class=trade_color>{format!("{} {}", trade_reason, NumberFormat::signed_usd(row.trade_pnl_usd))}</span>
                    </div>
                }
            })}
        </div>
    }
}
