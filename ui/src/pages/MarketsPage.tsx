// ---
// Owner: Krinxy <dominic.bechtold@icloud.com>
// Contributors: Krinxy <dominic.bechtold@icloud.com>
// Last modified: 2026-09-23
// ---
import { useEffect, useState } from "react";
import { MarketChartPanel } from "@/components/markets/MarketChartPanel";
import { MarketWatchlist } from "@/components/markets/MarketWatchlist";
import { OrderBookPanel } from "@/components/dashboard/OrderBookPanel";
import { getMarketTicker, type MarketTicker } from "@/data/markets";

export function MarketsPage() {
  const [symbol, setSymbol] = useState("BTC/USDT");
  const [ticker, setTicker] = useState<MarketTicker | null>(null);

  useEffect(() => {
    let cancelled = false;
    getMarketTicker(symbol).then((data) => {
      if (!cancelled) setTicker(data);
    });
    return () => {
      cancelled = true;
    };
  }, [symbol]);

  return (
    <div className="flex h-full flex-col gap-2.5 p-4">
      {ticker && (
        <div className="flex items-center gap-6 px-1">
          <div className="flex items-center gap-2">
            <div className="h-[22px] w-[22px] rounded-full bg-[#f0b429]" />
            <span className="text-[15px] font-extrabold">{symbol}</span>
          </div>
          <span className="font-mono text-xl font-extrabold">{ticker.price}</span>
          <span className={`font-mono text-[13px] font-bold ${ticker.positive ? "text-up" : "text-down"}`}>
            {ticker.changePercent}
          </span>
          <span className="font-mono text-xs text-ink-faint">24h vol {ticker.volume24h}</span>
          <span className="font-mono text-xs text-ink-faint">high {ticker.high24h}</span>
          <span className="font-mono text-xs text-ink-faint">low {ticker.low24h}</span>
        </div>
      )}

      <div className="grid min-h-0 grow grid-cols-[280px_2.4fr_1fr] gap-2">
        <MarketWatchlist selectedSymbol={symbol} onSelectSymbol={setSymbol} />
        <MarketChartPanel symbol={symbol} />
        <OrderBookPanel symbol={symbol} />
      </div>
    </div>
  );
}
