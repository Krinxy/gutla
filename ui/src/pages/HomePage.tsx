// ---
// Owner: Krinxy <dominic.bechtold@icloud.com>
// Contributors: Krinxy <dominic.bechtold@icloud.com>
// Last modified: 2026-09-23
// ---
import { useEffect, useState } from "react";
import { Link } from "react-router-dom";
import { getDashboardSummary, type DashboardSummary } from "@/data/portfolio";
import { getTopPerformers, type MarketMover } from "@/data/markets";
import { getNewsFeed, type NewsPostAnalysis } from "@/data/news";

function formatPublishedAt(iso: string): string {
  return new Date(iso).toLocaleString(undefined, { month: "short", day: "numeric", hour: "2-digit", minute: "2-digit" });
}

export function HomePage() {
  const [summary, setSummary] = useState<DashboardSummary | null>(null);
  const [movers, setMovers] = useState<MarketMover[]>([]);
  const [news, setNews] = useState<NewsPostAnalysis[]>([]);

  useEffect(() => {
    let cancelled = false;
    Promise.all([getDashboardSummary(), getTopPerformers(), getNewsFeed()]).then(([summaryData, moversData, newsData]) => {
      if (cancelled) return;
      setSummary(summaryData);
      setMovers(moversData);
      setNews(newsData);
    });
    return () => {
      cancelled = true;
    };
  }, []);

  return (
    <div className="flex h-full flex-col gap-2.5 p-4">
      <div className="flex items-center gap-6 px-1">
        <span className="text-[15px] font-extrabold">gutla / home</span>
        {summary && (
          <>
            <span className="font-mono text-xl font-extrabold">${summary.portfolioValue.toLocaleString()}</span>
            <span className="font-mono text-[13px] font-bold text-up">&#9650; +{summary.changePercent}%</span>
          </>
        )}
        <div className="grow" />
        <Link to="/dashboard" className="text-[11px] font-medium text-ink-soft hover:text-ink">
          open trading dashboard &rarr;
        </Link>
      </div>

      <div className="grid min-h-0 grow grid-cols-[1fr_1.3fr] gap-2.5">
        <div className="flex min-h-0 flex-col rounded-xl border border-border bg-surface p-3">
          <div className="mb-2 text-[10px] text-ink-faint">Top performers</div>
          <div className="flex flex-col gap-1">
            {movers.map((mover) => (
              <Link
                key={mover.symbol}
                to="/markets"
                className="flex items-center justify-between rounded-lg px-2 py-2 hover:bg-surface-2"
              >
                <div>
                  <div className="font-mono text-[13px] font-bold">{mover.symbol}</div>
                  <div className="text-[10px] text-ink-faint">{mover.name}</div>
                </div>
                <span className={`font-mono text-[13px] font-bold ${mover.positive ? "text-up" : "text-down"}`}>
                  {mover.positive ? "+" : ""}
                  {mover.changePercent.toFixed(2)}%
                </span>
              </Link>
            ))}
          </div>
        </div>

        <div className="flex min-h-0 flex-col rounded-xl border border-border bg-surface p-3">
          <div className="mb-2 flex items-center justify-between">
            <span className="text-[10px] text-ink-faint">Newsfeed</span>
            <Link to="/newsfeed" className="text-[10px] font-medium text-ink-soft hover:text-ink">
              view all &rarr;
            </Link>
          </div>
          <div className="flex min-h-0 grow flex-col gap-1.5 overflow-y-auto">
            {news.slice(0, 4).map((post) => (
              <div key={post.postId} className="rounded-lg border border-border bg-surface-2 p-2.5">
                <div className="flex items-center justify-between">
                  <span className="text-[10px] font-bold text-ink-soft">{post.source}</span>
                  <span className="font-mono text-[10px] text-ink-faint">{formatPublishedAt(post.publishedAt)}</span>
                </div>
                <div className="mt-1 text-[12px] leading-snug">{post.summary}</div>
                <div className="mt-1.5 flex gap-1.5">
                  {post.relatedAssets.map((asset) => (
                    <span key={asset} className="rounded-full bg-surface px-1.5 py-0.5 font-mono text-[9px] text-ink-faint">
                      {asset}
                    </span>
                  ))}
                </div>
              </div>
            ))}
          </div>
        </div>
      </div>
    </div>
  );
}
