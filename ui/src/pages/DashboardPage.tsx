// ---
// Owner: Krinxy <dominic.bechtold@icloud.com>
// Contributors: Krinxy <dominic.bechtold@icloud.com>
// Last modified: 2026-09-21
// ---
import { useEffect, useState } from "react";
import { PriceChart } from "@/components/dashboard/PriceChart";
import { OrderBookPanel } from "@/components/dashboard/OrderBookPanel";
import { PositionsPanel } from "@/components/dashboard/PositionsPanel";
import { SignalsPanel } from "@/components/dashboard/SignalsPanel";
import { UptimePanel } from "@/components/dashboard/UptimePanel";
import { getDashboardSummary, type DashboardSummary } from "@/data/portfolio";

function formatCompactUsd(value: number): string {
  return `$${(value / 1_000_000).toFixed(1)}M`;
}

export function DashboardPage() {
  const [summary, setSummary] = useState<DashboardSummary | null>(null);

  useEffect(() => {
    let cancelled = false;
    getDashboardSummary().then((data) => {
      if (!cancelled) setSummary(data);
    });
    return () => {
      cancelled = true;
    };
  }, []);

  return (
    <div className="flex h-full flex-col gap-2.5 p-4">
      <div className="flex items-center gap-6 px-1">
        <span className="text-[15px] font-extrabold">gutla / dashboard</span>
        {summary && (
          <>
            <span className="font-mono text-xl font-extrabold">${summary.portfolioValue.toLocaleString()}</span>
            <span className="font-mono text-[13px] font-bold text-up">&#9650; +{summary.changePercent}%</span>
            <span className="font-mono text-xs text-ink-faint">24h vol {formatCompactUsd(summary.volume24h)}</span>
            <span className="font-mono text-xs text-ink-faint">positions {summary.openPositionsCount}</span>
            <span className="font-mono text-xs text-ink-faint">win rate {summary.winRatePercent}%</span>
          </>
        )}
        <div className="grow" />
        <span className="flex items-center gap-1.5 text-[11px] text-up">
          <span className="h-1.5 w-1.5 rounded-full bg-up" />
          python up
        </span>
      </div>

      <div className="grid min-h-0 grow grid-cols-[2fr_1fr_1fr] grid-rows-[1fr_1fr_0.9fr] gap-2">
        <div className="col-span-2 row-span-2 rounded-xl border border-border bg-surface p-3">
          <PriceChart />
        </div>

        <div className="col-start-3 row-span-2">
          <OrderBookPanel />
        </div>

        <div className="col-start-1 row-start-3">
          <PositionsPanel />
        </div>

        <div className="col-start-2 row-start-3">
          <SignalsPanel />
        </div>

        <div className="col-start-3 row-start-3">
          <UptimePanel />
        </div>
      </div>
    </div>
  );
}
