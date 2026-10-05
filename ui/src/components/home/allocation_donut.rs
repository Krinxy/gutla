// ---
// Owner: Krinxy <dominic.bechtold@icloud.com>
// Contributors: Krinxy <dominic.bechtold@icloud.com>
// Last modified: 2026-10-05
// ---
use leptos::*;

use crate::handlers::portfolio_handler::{AllocationSlice, Holding, PortfolioHandler};
use crate::infra::number_format::NumberFormat;
use crate::infra::series_palette::SeriesPalette;

#[component]
pub fn AllocationDonut(#[prop(into)] slices: Signal<Vec<AllocationSlice>>, #[prop(into)] holdings: Signal<Vec<Holding>>) -> impl IntoView {
    let hover = create_rw_signal(Option::<usize>::None);
    let selected = create_rw_signal(Option::<String>::None);
    let radius = 46.0_f64;
    let circumference = 2.0 * std::f64::consts::PI * radius;

    let toggle_category = move |category: String| {
        selected.update(|current| {
            *current = if current.as_deref() == Some(category.as_str()) { None } else { Some(category) };
        });
    };

    let total = move || slices.get().iter().map(|slice| slice.value).sum::<f64>();

    let arcs = move || {
        let current = slices.get();
        let sum: f64 = current.iter().map(|slice| slice.value).sum();
        let mut offset = 0.0;
        current
            .iter()
            .enumerate()
            .map(|(index, slice)| {
                let length = if sum > 0.0 { slice.value / sum * circumference } else { 0.0 };
                let visible = (length - 2.0).max(0.0);
                let dash = format!("{visible:.2} {:.2}", circumference - visible);
                let dash_offset = format!("{:.2}", -offset);
                offset += length;
                let click_category = slice.category.clone();
                view! {
                    <circle
                        cx="60"
                        cy="60"
                        r=radius
                        fill="none"
                        stroke=SeriesPalette::index_color(index)
                        stroke-width=move || if hover.get() == Some(index) { "20" } else { "16" }
                        stroke-dasharray=dash
                        stroke-dashoffset=dash_offset
                        class="cursor-pointer transition-all"
                        on:mouseenter=move |_| hover.set(Some(index))
                        on:mouseleave=move |_| hover.set(None)
                        on:click=move |_| toggle_category(click_category.clone())
                    ></circle>
                }
            })
            .collect_view()
    };

    let center = move || {
        let current = slices.get();
        match hover.get().and_then(|index| current.get(index).cloned()) {
            Some(slice) => (slice.label, NumberFormat::usd(slice.value.round())),
            None => ("Total".to_string(), NumberFormat::usd(total().round())),
        }
    };

    let top_holdings = move || {
        selected.get().map(|category| {
            let label = slices.get().into_iter().find(|slice| slice.category == category).map(|slice| slice.label).unwrap_or_else(|| category.clone());
            (label, PortfolioHandler::top_holdings_in_category(&category, &holdings.get()))
        })
    };

    view! {
        <div class="flex h-full min-h-0 flex-col gap-2">
            <div class="flex min-h-0 grow items-center gap-4">
                <div class="relative aspect-square h-full max-h-[190px] shrink-0">
                    <svg viewBox="0 0 120 120" class="h-full w-full -rotate-90">{arcs}</svg>
                    <div class="pointer-events-none absolute inset-0 flex flex-col items-center justify-center">
                        <span class="text-[10px] text-ink-faint">{move || center().0}</span>
                        <span class="font-mono text-[14px] font-extrabold">{move || center().1}</span>
                    </div>
                </div>
                <div class="flex min-w-0 grow flex-col gap-1">
                    {move || slices.get().into_iter().enumerate().map(|(index, slice)| {
                        let click_category = slice.category.clone();
                        view! {
                            <div
                                class="flex cursor-pointer items-center gap-2 rounded-lg px-2 py-1.5 hover:bg-surface-2"
                                on:mouseenter=move |_| hover.set(Some(index))
                                on:mouseleave=move |_| hover.set(None)
                                on:click=move |_| toggle_category(click_category.clone())
                            >
                                <span class="h-2.5 w-2.5 shrink-0 rounded-sm" style=format!("background: {}", SeriesPalette::index_color(index))></span>
                                <span class="grow text-[12px] font-medium">{slice.label.clone()}</span>
                                <span class="font-mono text-[12px] font-bold">{format!("{:.1}%", slice.percent)}</span>
                                <span class="w-[78px] text-right font-mono text-[11px] text-ink-faint">{NumberFormat::usd(slice.value.round())}</span>
                            </div>
                        }
                    }).collect_view()}
                </div>
            </div>
            <div class=move || if selected.get().is_some() { "grid grid-rows-[1fr] opacity-100 transition-all duration-300" } else { "grid grid-rows-[0fr] opacity-0 transition-all duration-300" }>
                <div class="min-h-0 overflow-hidden">
                    {move || top_holdings().map(|(label, rows)| view! {
                        <div class="mt-1 flex flex-col gap-1 border-t border-border pt-2">
                            <span class="text-[10px] font-bold uppercase tracking-wide text-ink-faint">{format!("Top positions \u{b7} {label}")}</span>
                            {rows.into_iter().map(|holding| {
                                let color = if holding.unrealized_pnl_percent >= 0.0 { "text-up" } else { "text-down" };
                                view! {
                                    <div class="flex items-center justify-between">
                                        <span class="font-mono text-[11px] font-bold">{holding.symbol}</span>
                                        <span class="font-mono text-[11px] text-ink-faint">{NumberFormat::compact_usd(holding.market_value)}</span>
                                        <span class=format!("font-mono text-[11px] font-bold {color}")>{NumberFormat::signed_percent(holding.unrealized_pnl_percent)}</span>
                                    </div>
                                }
                            }).collect_view()}
                        </div>
                    })}
                </div>
            </div>
        </div>
    }
}
