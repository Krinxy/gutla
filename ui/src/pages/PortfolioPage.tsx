// ---
// Owner: Krinxy <dominic.bechtold@icloud.com>
// Contributors: Krinxy <dominic.bechtold@icloud.com>
// Last modified: 2026-09-23
// ---
import { useEffect, useState } from "react";
import { getDashboardSummary, getHoldings, type DashboardSummary, type Holding } from "@/data/portfolio";

function formatUsd(value: number): string {
  return `$${value.toLocaleString(undefined, { minimumFractionDigits: 2, maximumFractionDigits: 2 })}`;
}

export function PortfolioPage() {
  const [summary, setSummary] = useState<DashboardSummary | null>(null);
  const [holdings, setHoldings] = useState<Holding[]>([]);

  useEffect(() => {
    let cancelled = false;
    Promise.all([getDashboardSummary(), getHoldings()]).then(([summaryData, holdingsData]) => {
      if (cancelled) return;
      setSummary(summaryData);
      setHoldings(holdingsData);
    });
    return () => {
      cancelled = true;
    };
  }, []);

  return (
    <div className="flex h-full flex-col gap-2.5 p-4">
      <div className="flex items-center gap-6 px-1">
        <span className="text-[15px] font-extrabold">gutla / portfolio</span>
        {summary && (
          <>
            <span className="font-mono text-xl font-extrabold">${summary.portfolioValue.toLocaleString()}</span>
            <span className="font-mono text-[13px] font-bold text-up">&#9650; +{summary.changePercent}%</span>
            <span className="font-mono text-xs text-ink-faint">{holdings.length} holdings</span>
          </>
        )}
      </div>

      <div className="min-h-0 grow overflow-y-auto rounded-xl border border-border bg-surface">
        <table className="w-full text-left text-[12px]">
          <thead>
            <tr className="border-b border-border text-[10px] uppercase tracking-wide text-ink-faint">
              <th className="px-3 py-2.5 font-medium">Asset</th>
              <th className="px-3 py-2.5 font-medium">Quantity</th>
              <th className="px-3 py-2.5 font-medium">Avg entry</th>
              <th className="px-3 py-2.5 font-medium">Current price</th>
              <th className="px-3 py-2.5 font-medium">Market value</th>
              <th className="px-3 py-2.5 font-medium">Unrealized PnL</th>
              <th className="px-3 py-2.5 font-medium">Allocation</th>
            </tr>
          </thead>
          <tbody>
            {holdings.map((holding) => (
              <tr key={holding.symbol} className="border-b border-border last:border-0">
                <td className="px-3 py-2.5">
                  <div className="font-mono font-bold">{holding.symbol}</div>
                  <div className="text-[10px] text-ink-faint">{holding.name}</div>
                </td>
                <td className="px-3 py-2.5 font-mono">{holding.quantity}</td>
                <td className="px-3 py-2.5 font-mono">{formatUsd(holding.avgEntryPrice)}</td>
                <td className="px-3 py-2.5 font-mono">{formatUsd(holding.currentPrice)}</td>
                <td className="px-3 py-2.5 font-mono font-bold">{formatUsd(holding.marketValue)}</td>
                <td className={`px-3 py-2.5 font-mono font-bold ${holding.unrealizedPnlPercent >= 0 ? "text-up" : "text-down"}`}>
                  {holding.unrealizedPnlPercent >= 0 ? "+" : ""}
                  {holding.unrealizedPnlPercent.toFixed(2)}%
                </td>
                <td className="px-3 py-2.5">
                  <div className="flex items-center gap-1.5">
                    <div className="h-1.5 w-16 overflow-hidden rounded-full bg-surface-2">
                      <div className="h-full rounded-full bg-accent" style={{ width: `${holding.allocationPercent}%` }} />
                    </div>
                    <span className="font-mono text-ink-faint">{holding.allocationPercent}%</span>
                  </div>
                </td>
              </tr>
            ))}
          </tbody>
        </table>
        {holdings.length === 0 && <div className="p-6 text-center text-[12px] text-ink-faint">No holdings yet</div>}
      </div>
    </div>
  );
}
