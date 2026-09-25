// ---
// Owner: Krinxy <dominic.bechtold@icloud.com>
// Contributors: Krinxy <dominic.bechtold@icloud.com>
// Last modified: 2026-09-26
// ---
use leptos::*;

use crate::handlers::favorites_handler::FavoritesHandler;
use crate::handlers::news_handler::NewsHandler;
use crate::infra::date_format::DateFormat;

#[component]
pub fn NewsfeedPage() -> impl IntoView {
    let news = create_resource(|| (), |_| async move {
        let mut posts = NewsHandler::new().get_news_feed().await;
        posts.sort_by(|a, b| b.market_relevance_score.partial_cmp(&a.market_relevance_score).unwrap());
        posts
    });
    let favorites_only = create_rw_signal(false);
    let favorites = FavoritesHandler::new().get_favorites();

    view! {
        <div class="flex h-full flex-col gap-2.5 p-4">
            <div class="flex items-center gap-3 px-1">
                <span class="text-[15px] font-extrabold">"gutla / newsfeed"</span>
                <div class="grow"></div>
                <button
                    type="button"
                    class=move || if favorites_only.get() {
                        "rounded-full px-2.5 py-1 text-[11px] font-bold bg-accent text-accent-ink"
                    } else {
                        "rounded-full px-2.5 py-1 text-[11px] font-bold bg-surface-2 text-ink-soft"
                    }
                    on:click=move |_| favorites_only.update(|value| *value = !*value)
                >
                    "My interests only"
                </button>
            </div>

            <div class="flex min-h-0 grow flex-col gap-1.5 overflow-y-auto rounded-xl border border-border bg-surface p-2.5">
                {move || {
                    let all_news = news.get().unwrap_or_default();
                    let visible: Vec<_> = if favorites_only.get() {
                        all_news.into_iter().filter(|post| post.related_assets.iter().any(|asset| favorites.contains(asset))).collect()
                    } else {
                        all_news
                    };
                    if visible.is_empty() {
                        view! { <div class="p-6 text-center text-[12px] text-ink-faint">"No matching news"</div> }.into_view()
                    } else {
                        visible.into_iter().map(|post| view! {
                            <div class="rounded-lg border border-border bg-surface-2 p-3">
                                <div class="flex items-center justify-between">
                                    <span class="text-[11px] font-bold text-ink-soft">{post.source}</span>
                                    <div class="flex items-center gap-2">
                                        <span class="font-mono text-[10px] text-ink-faint">{format!("relevance {:.0}%", post.market_relevance_score * 100.0)}</span>
                                        <span class="font-mono text-[10px] text-ink-faint">{DateFormat::short_datetime(&post.published_at)}</span>
                                    </div>
                                </div>
                                <div class="mt-1.5 text-[13px] leading-snug">{post.summary}</div>
                                <div class="mt-2 flex gap-1.5">
                                    {post.related_assets.into_iter().map(|asset| view! {
                                        <span class="rounded-full bg-surface px-2 py-0.5 font-mono text-[10px] text-ink-faint">{asset}</span>
                                    }).collect_view()}
                                </div>
                            </div>
                        }).collect_view()
                    }
                }}
            </div>
        </div>
    }
}
