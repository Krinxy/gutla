// ---
// Owner: Krinxy <dominic.bechtold@icloud.com>
// Contributors: Krinxy <dominic.bechtold@icloud.com>
// Last modified: 2026-09-26
// ---
use leptos::*;

use crate::handlers::favorites_handler::FavoritesHandler;
use crate::handlers::markets_handler::{MarketInstrument, MarketsHandler};
use crate::icons::Icon;

#[component]
pub fn MarketWatchlist(
    #[prop(into)] selected_symbol: Signal<String>,
    on_select_symbol: Callback<String>,
) -> impl IntoView {
    let query = create_rw_signal(String::new());
    let category = create_rw_signal(Option::<String>::None);
    let categories = create_rw_signal(Vec::<String>::new());
    let instruments = create_rw_signal(Vec::<MarketInstrument>::new());
    let favorites = create_rw_signal(FavoritesHandler::new().get_favorites());
    let favorites_only = create_rw_signal(false);

    create_effect(move |_| {
        let query_value = query.get();
        let category_value = category.get();
        spawn_local(async move {
            let result = MarketsHandler::new()
                .search_market_instruments(
                    if query_value.is_empty() { None } else { Some(query_value.as_str()) },
                    category_value.as_deref(),
                )
                .await;
            instruments.set(result.results);
            categories.set(result.categories);
        });
    });

    let visible_instruments = move || {
        let all = instruments.get();
        if favorites_only.get() {
            let favorite_set = favorites.get();
            all.into_iter().filter(|instrument| favorite_set.contains(&instrument.symbol)).collect::<Vec<_>>()
        } else {
            all
        }
    };

    view! {
        <div class="flex h-full w-[280px] shrink-0 flex-col rounded-xl border border-border bg-surface p-2.5">
            <div class="mb-2 flex items-center gap-1.5 rounded-lg border border-border bg-surface-2 px-2 py-1.5">
                <Icon kind="search" size=13 class="text-ink-faint".to_string()/>
                <input
                    type="text"
                    placeholder="Search symbol or name"
                    class="w-full bg-transparent text-[12px] text-ink outline-none placeholder:text-ink-faint"
                    prop:value=move || query.get()
                    on:input=move |event| query.set(event_target_value(&event))
                />
            </div>

            <div class="mb-2 flex flex-wrap gap-1">
                <button
                    type="button"
                    class=move || if category.get().is_none() {
                        "rounded-full px-2 py-0.5 text-[10px] font-bold capitalize bg-accent text-accent-ink"
                    } else {
                        "rounded-full px-2 py-0.5 text-[10px] font-bold capitalize bg-surface-2 text-ink-soft"
                    }
                    on:click=move |_| category.set(None)
                >
                    "All"
                </button>
                {move || categories.get().into_iter().map(|entry| {
                    let entry_for_click = entry.clone();
                    let entry_for_class = entry.clone();
                    let class = move || if category.get().as_deref() == Some(entry_for_class.as_str()) {
                        "rounded-full px-2 py-0.5 text-[10px] font-bold capitalize bg-accent text-accent-ink"
                    } else {
                        "rounded-full px-2 py-0.5 text-[10px] font-bold capitalize bg-surface-2 text-ink-soft"
                    };
                    view! {
                        <button type="button" class=class on:click=move |_| category.set(Some(entry_for_click.clone()))>
                            {entry}
                        </button>
                    }
                }).collect_view()}
                <button
                    type="button"
                    class=move || if favorites_only.get() {
                        "ml-auto flex items-center gap-1 rounded-full px-2 py-0.5 text-[10px] font-bold bg-accent text-accent-ink"
                    } else {
                        "ml-auto flex items-center gap-1 rounded-full px-2 py-0.5 text-[10px] font-bold bg-surface-2 text-ink-soft"
                    }
                    on:click=move |_| favorites_only.update(|value| *value = !*value)
                >
                    {move || if favorites_only.get() {
                        view! { <Icon kind="star-filled" size=10/> }
                    } else {
                        view! { <Icon kind="star" size=10/> }
                    }}
                    "Favorites"
                </button>
            </div>

            <div class="flex min-h-0 grow flex-col gap-0.5 overflow-y-auto">
                {move || {
                    let visible = visible_instruments();
                    if visible.is_empty() {
                        view! { <div class="px-2 py-4 text-center text-[11px] text-ink-faint">"No matches"</div> }.into_view()
                    } else {
                        visible.into_iter().map(|instrument| {
                            let row_symbol = instrument.symbol.clone();
                            let fav_symbol = instrument.symbol.clone();
                            let select_symbol = instrument.symbol.clone();
                            let is_selected = move || selected_symbol.get() == row_symbol;
                            let is_favorite = move || favorites.get().contains(&fav_symbol);
                            view! {
                                <div class=move || if is_selected() {
                                    "flex items-center gap-1.5 rounded-lg px-2 py-1.5 bg-surface-2"
                                } else {
                                    "flex items-center gap-1.5 rounded-lg px-2 py-1.5 hover:bg-surface-2"
                                }>
                                    <button
                                        type="button"
                                        aria-label="Toggle favorite"
                                        class="text-ink-faint hover:text-accent"
                                        on:click={
                                            let symbol = instrument.symbol.clone();
                                            move |_| favorites.set(FavoritesHandler::new().toggle_favorite(&symbol))
                                        }
                                    >
                                        {move || if is_favorite() {
                                            view! { <Icon kind="star-filled" size=12/> }
                                        } else {
                                            view! { <Icon kind="star" size=12/> }
                                        }}
                                    </button>
                                    <button
                                        type="button"
                                        class="min-w-0 grow text-left"
                                        on:click=move |_| on_select_symbol.call(select_symbol.clone())
                                    >
                                        <div class="truncate font-mono text-[12px] font-bold">{instrument.symbol.clone()}</div>
                                        <div class="truncate text-[10px] text-ink-faint">{instrument.name.clone()}</div>
                                    </button>
                                </div>
                            }
                        }).collect_view()
                    }
                }}
            </div>
        </div>
    }
}
