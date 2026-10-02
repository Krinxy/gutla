// ---
// Owner: Krinxy <dominic.bechtold@icloud.com>
// Contributors: Krinxy <dominic.bechtold@icloud.com>
// Last modified: 2026-10-02
// ---
use leptos::*;

use crate::handlers::portfolio_handler::AllocationSlice;
use crate::infra::number_format::NumberFormat;

fn series_color(index: usize) -> String {
    format!("var(--series-{})", index % 5 + 1)
}

#[component]
pub fn AllocationDonut(#[prop(into)] slices: Signal<Vec<AllocationSlice>>) -> impl IntoView {
    let hover = create_rw_signal(Option::<usize>::None);
    let radius = 46.0_f64;
    let circumference = 2.0 * std::f64::consts::PI * radius;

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
                view! {
                    <circle
                        cx="60"
                        cy="60"
                        r=radius
                        fill="none"
                        stroke=series_color(index)
                        stroke-width=move || if hover.get() == Some(index) { "20" } else { "16" }
                        stroke-dasharray=dash
                        stroke-dashoffset=dash_offset
                        class="cursor-pointer transition-all"
                        on:mouseenter=move |_| hover.set(Some(index))
                        on:mouseleave=move |_| hover.set(None)
                    ></circle>
                }
            })
            .collect_view()
    };

    let center = move || {
        let current = slices.get();
        match hover.get().and_then(|index| current.get(index).cloned()) {
            Some(slice) => (slice.label, format!("{:.1}%", slice.percent)),
            None => ("Total".to_string(), NumberFormat::usd(total().round())),
        }
    };

    view! {
        <div class="flex h-full items-center gap-4">
            <div class="relative aspect-square h-full max-h-[190px] shrink-0">
                <svg viewBox="0 0 120 120" class="h-full w-full -rotate-90">{arcs}</svg>
                <div class="pointer-events-none absolute inset-0 flex flex-col items-center justify-center">
                    <span class="text-[10px] text-ink-faint">{move || center().0}</span>
                    <span class="font-mono text-[14px] font-extrabold">{move || center().1}</span>
                </div>
            </div>
            <div class="flex min-w-0 grow flex-col gap-1">
                {move || slices.get().into_iter().enumerate().map(|(index, slice)| view! {
                    <div
                        class="flex items-center gap-2 rounded-lg px-2 py-1.5 hover:bg-surface-2"
                        on:mouseenter=move |_| hover.set(Some(index))
                        on:mouseleave=move |_| hover.set(None)
                    >
                        <span class="h-2.5 w-2.5 shrink-0 rounded-sm" style=format!("background: {}", series_color(index))></span>
                        <span class="grow text-[12px] font-medium">{slice.label.clone()}</span>
                        <span class="font-mono text-[12px] font-bold">{format!("{:.1}%", slice.percent)}</span>
                        <span class="w-[78px] text-right font-mono text-[11px] text-ink-faint">{NumberFormat::usd(slice.value.round())}</span>
                    </div>
                }).collect_view()}
            </div>
        </div>
    }
}
