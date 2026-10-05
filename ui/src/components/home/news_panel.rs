// ---
// Owner: Krinxy <dominic.bechtold@icloud.com>
// Contributors: Krinxy <dominic.bechtold@icloud.com>
// Last modified: 2026-10-05
// ---
use leptos::*;
use leptos_router::*;

use crate::handlers::news_handler::NewsHandler;
use crate::icons::Icon;
use crate::infra::date_format::DateFormat;

#[component]
pub fn NewsPanel() -> impl IntoView {
    let news = create_resource(|| (), |_| async move { NewsHandler::new().get_news_feed().await });

    view! {
        <div class="glass-card flex h-full min-h-0 flex-col rounded-2xl p-3.5">
            <div class="mb-2.5 flex items-center justify-between">
                <span class="text-[11px] font-bold uppercase tracking-wide text-ink-soft">"Newsfeed"</span>
                <A href="/newsfeed" class="flex items-center gap-1 text-[11px] font-medium text-ink-soft hover:text-ink">
                    "view all"
                    <Icon kind="chevron-right" size=11/>
                </A>
            </div>
            <div class="flex min-h-0 grow flex-col gap-2 overflow-y-auto">
                {move || news.get().unwrap_or_default().into_iter().map(|post| view! {
                    <div class="rounded-xl border border-border bg-surface-2 p-2.5">
                        <div class="flex items-center justify-between">
                            <span class="text-[10px] font-bold text-ink-soft">{post.source}</span>
                            <span class="font-mono text-[10px] text-ink-faint">{DateFormat::short_datetime(&post.published_at)}</span>
                        </div>
                        <div class="mt-1 text-[12px] leading-snug">{post.summary}</div>
                        <div class="mt-1.5 flex flex-wrap gap-1.5">
                            {post.related_assets.into_iter().map(|asset| view! {
                                <span class="rounded-full bg-surface px-1.5 py-0.5 font-mono text-[9px] text-ink-faint">{asset}</span>
                            }).collect_view()}
                        </div>
                    </div>
                }).collect_view()}
            </div>
        </div>
    }
}
