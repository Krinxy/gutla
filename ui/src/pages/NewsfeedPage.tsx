// ---
// Owner: Krinxy <dominic.bechtold@icloud.com>
// Contributors: Krinxy <dominic.bechtold@icloud.com>
// Last modified: 2026-09-23
// ---
import { useEffect, useState } from "react";
import { getNewsFeed, type NewsPostAnalysis } from "@/data/news";
import { getFavorites } from "@/data/favorites";

function formatPublishedAt(iso: string): string {
  return new Date(iso).toLocaleString(undefined, { month: "short", day: "numeric", hour: "2-digit", minute: "2-digit" });
}

export function NewsfeedPage() {
  const [news, setNews] = useState<NewsPostAnalysis[]>([]);
  const [favoritesOnly, setFavoritesOnly] = useState(false);
  const [favorites, setFavorites] = useState<string[]>([]);

  useEffect(() => {
    let cancelled = false;
    getNewsFeed().then((data) => {
      if (!cancelled) setNews([...data].sort((a, b) => b.marketRelevanceScore - a.marketRelevanceScore));
    });
    setFavorites(getFavorites());
    return () => {
      cancelled = true;
    };
  }, []);

  const visibleNews = favoritesOnly
    ? news.filter((post) => post.relatedAssets.some((asset) => favorites.includes(asset)))
    : news;

  return (
    <div className="flex h-full flex-col gap-2.5 p-4">
      <div className="flex items-center gap-3 px-1">
        <span className="text-[15px] font-extrabold">gutla / newsfeed</span>
        <div className="grow" />
        <button
          type="button"
          onClick={() => setFavoritesOnly((current) => !current)}
          className={`rounded-full px-2.5 py-1 text-[11px] font-bold ${
            favoritesOnly ? "bg-accent text-accent-ink" : "bg-surface-2 text-ink-soft"
          }`}
        >
          My interests only
        </button>
      </div>

      <div className="flex min-h-0 grow flex-col gap-1.5 overflow-y-auto rounded-xl border border-border bg-surface p-2.5">
        {visibleNews.map((post) => (
          <div key={post.postId} className="rounded-lg border border-border bg-surface-2 p-3">
            <div className="flex items-center justify-between">
              <span className="text-[11px] font-bold text-ink-soft">{post.source}</span>
              <div className="flex items-center gap-2">
                <span className="font-mono text-[10px] text-ink-faint">relevance {(post.marketRelevanceScore * 100).toFixed(0)}%</span>
                <span className="font-mono text-[10px] text-ink-faint">{formatPublishedAt(post.publishedAt)}</span>
              </div>
            </div>
            <div className="mt-1.5 text-[13px] leading-snug">{post.summary}</div>
            <div className="mt-2 flex gap-1.5">
              {post.relatedAssets.map((asset) => (
                <span key={asset} className="rounded-full bg-surface px-2 py-0.5 font-mono text-[10px] text-ink-faint">
                  {asset}
                </span>
              ))}
            </div>
          </div>
        ))}
        {visibleNews.length === 0 && <div className="p-6 text-center text-[12px] text-ink-faint">No matching news</div>}
      </div>
    </div>
  );
}
