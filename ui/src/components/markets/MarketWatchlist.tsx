// ---
// Owner: Krinxy <dominic.bechtold@icloud.com>
// Contributors: Krinxy <dominic.bechtold@icloud.com>
// Last modified: 2026-09-23
// ---
import { useEffect, useState } from "react";
import { Search, Star } from "lucide-react";
import { cn } from "@/lib/utils";
import { searchMarketInstruments, type MarketInstrument } from "@/data/markets";
import { getFavorites, toggleFavorite } from "@/data/favorites";

type MarketWatchlistProps = {
  selectedSymbol: string;
  onSelectSymbol: (symbol: string) => void;
};

export function MarketWatchlist({ selectedSymbol, onSelectSymbol }: MarketWatchlistProps) {
  const [query, setQuery] = useState("");
  const [category, setCategory] = useState<string | null>(null);
  const [categories, setCategories] = useState<string[]>([]);
  const [instruments, setInstruments] = useState<MarketInstrument[]>([]);
  const [favorites, setFavorites] = useState<string[]>([]);
  const [favoritesOnly, setFavoritesOnly] = useState(false);

  useEffect(() => {
    setFavorites(getFavorites());
  }, []);

  useEffect(() => {
    let cancelled = false;
    searchMarketInstruments(query || undefined, category ?? undefined).then((data) => {
      if (cancelled) return;
      setInstruments(data.results);
      setCategories(data.categories);
    });
    return () => {
      cancelled = true;
    };
  }, [query, category]);

  const visibleInstruments = favoritesOnly
    ? instruments.filter((instrument) => favorites.includes(instrument.symbol))
    : instruments;

  const handleToggleFavorite = (symbol: string) => {
    setFavorites(toggleFavorite(symbol));
  };

  return (
    <div className="flex h-full w-[280px] shrink-0 flex-col rounded-xl border border-border bg-surface p-2.5">
      <div className="mb-2 flex items-center gap-1.5 rounded-lg border border-border bg-surface-2 px-2 py-1.5">
        <Search size={13} className="text-ink-faint" />
        <input
          value={query}
          onChange={(event) => setQuery(event.target.value)}
          placeholder="Search symbol or name"
          className="w-full bg-transparent text-[12px] text-ink outline-none placeholder:text-ink-faint"
        />
      </div>

      <div className="mb-2 flex flex-wrap gap-1">
        <button
          type="button"
          onClick={() => setCategory(null)}
          className={cn(
            "rounded-full px-2 py-0.5 text-[10px] font-bold capitalize",
            category === null ? "bg-accent text-accent-ink" : "bg-surface-2 text-ink-soft",
          )}
        >
          All
        </button>
        {categories.map((entry) => (
          <button
            key={entry}
            type="button"
            onClick={() => setCategory(entry)}
            className={cn(
              "rounded-full px-2 py-0.5 text-[10px] font-bold capitalize",
              category === entry ? "bg-accent text-accent-ink" : "bg-surface-2 text-ink-soft",
            )}
          >
            {entry}
          </button>
        ))}
        <button
          type="button"
          onClick={() => setFavoritesOnly((current) => !current)}
          className={cn(
            "ml-auto flex items-center gap-1 rounded-full px-2 py-0.5 text-[10px] font-bold",
            favoritesOnly ? "bg-accent text-accent-ink" : "bg-surface-2 text-ink-soft",
          )}
        >
          <Star size={10} strokeWidth={2} fill={favoritesOnly ? "currentColor" : "none"} />
          Favorites
        </button>
      </div>

      <div className="flex min-h-0 grow flex-col gap-0.5 overflow-y-auto">
        {visibleInstruments.map((instrument) => (
          <div
            key={instrument.symbol}
            className={cn(
              "flex items-center gap-1.5 rounded-lg px-2 py-1.5",
              selectedSymbol === instrument.symbol ? "bg-surface-2" : "hover:bg-surface-2",
            )}
          >
            <button
              type="button"
              aria-label={`Toggle favorite ${instrument.symbol}`}
              onClick={() => handleToggleFavorite(instrument.symbol)}
              className="text-ink-faint hover:text-accent"
            >
              <Star size={12} strokeWidth={2} fill={favorites.includes(instrument.symbol) ? "currentColor" : "none"} />
            </button>
            <button type="button" onClick={() => onSelectSymbol(instrument.symbol)} className="min-w-0 grow text-left">
              <div className="truncate font-mono text-[12px] font-bold">{instrument.symbol}</div>
              <div className="truncate text-[10px] text-ink-faint">{instrument.name}</div>
            </button>
          </div>
        ))}
        {visibleInstruments.length === 0 && <div className="px-2 py-4 text-center text-[11px] text-ink-faint">No matches</div>}
      </div>
    </div>
  );
}
