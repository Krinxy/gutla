// ---
// Owner: Krinxy <dominic.bechtold@icloud.com>
// Contributors: Krinxy <dominic.bechtold@icloud.com>
// Last modified: 2026-09-26
// ---
use leptos::*;
use leptos_router::*;

use crate::handlers::markets_handler::MarketsHandler;
use crate::handlers::news_handler::NewsHandler;
use crate::handlers::portfolio_handler::PortfolioHandler;
use crate::infra::date_format::DateFormat;

#[component]
pub fn HomePage() -> impl IntoView {
    let summary = create_resource(|| (), |_| async move { PortfolioHandler::new().get_dashboard_summary().await });
    let movers = create_resource(|| (), |_| async move { MarketsHandler::new().get_top_performers().await });
    let news = create_resource(|| (), |_| async move { NewsHandler::new().get_news_feed().await });

    view! {
        <div class="flex h-full flex-col gap-2.5 p-4">
            <div class="flex items-center gap-6 px-1">
                <span class="text-[15px] font-extrabold">"gutla / home"</span>
                {move || summary.get().map(|value| view! {
                    <span class="font-mono text-xl font-extrabold">{format!("${:.2}", value.portfolio_value)}</span>
                    <span class="font-mono text-[13px] font-bold text-up">{format!("\u{25b2} +{}%", value.change_percent)}</span>
                })}
                <div class="grow"></div>
                <A href="/dashboard" class="text-[11px] font-medium text-ink-soft hover:text-ink">
                    "open trading dashboard \u{2192}"
                </A>
            </div>

            <div class="grid min-h-0 grow grid-cols-[1fr_1.3fr] gap-2.5">
                <div class="flex min-h-0 flex-col rounded-xl border border-border bg-surface p-3">
                    <div class="mb-2 text-[10px] text-ink-faint">"Top performers"</div>
                    <div class="flex flex-col gap-1">
                        {move || movers.get().unwrap_or_default().into_iter().map(|mover| {
                            let color = if mover.positive { "text-up" } else { "text-down" };
                            let sign = if mover.positive { "+" } else { "" };
                            view! {
                                <A href="/markets" class="flex items-center justify-between rounded-lg px-2 py-2 hover:bg-surface-2">
                                    <div>
                                        <div class="font-mono text-[13px] font-bold">{mover.symbol}</div>
                                        <div class="text-[10px] text-ink-faint">{mover.name}</div>
                                    </div>
                                    <span class=format!("font-mono text-[13px] font-bold {color}")>{format!("{sign}{:.2}%", mover.change_percent)}</span>
                                </A>
                            }
                        }).collect_view()}
                    </div>
                </div>

                <div class="flex min-h-0 flex-col rounded-xl border border-border bg-surface p-3">
                    <div class="mb-2 flex items-center justify-between">
                        <span class="text-[10px] text-ink-faint">"Newsfeed"</span>
                        <A href="/newsfeed" class="text-[10px] font-medium text-ink-soft hover:text-ink">"view all \u{2192}"</A>
                    </div>
                    <div class="flex min-h-0 grow flex-col gap-1.5 overflow-y-auto">
                        {move || news.get().unwrap_or_default().into_iter().take(4).map(|post| view! {
                            <div class="rounded-lg border border-border bg-surface-2 p-2.5">
                                <div class="flex items-center justify-between">
                                    <span class="text-[10px] font-bold text-ink-soft">{post.source}</span>
                                    <span class="font-mono text-[10px] text-ink-faint">{DateFormat::short_datetime(&post.published_at)}</span>
                                </div>
                                <div class="mt-1 text-[12px] leading-snug">{post.summary}</div>
                                <div class="mt-1.5 flex gap-1.5">
                                    {post.related_assets.into_iter().map(|asset| view! {
                                        <span class="rounded-full bg-surface px-1.5 py-0.5 font-mono text-[9px] text-ink-faint">{asset}</span>
                                    }).collect_view()}
                                </div>
                            </div>
                        }).collect_view()}
                    </div>
                </div>
            </div>
        </div>
    }
}
