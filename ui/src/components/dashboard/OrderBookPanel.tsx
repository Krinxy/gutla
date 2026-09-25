// ---
// Owner: Krinxy <dominic.bechtold@icloud.com>
// Contributors: Krinxy <dominic.bechtold@icloud.com>
// Last modified: 2026-09-21
// ---
import { useEffect, useState } from "react";
import { getOrderBook, type OrderBook, type OrderBookRow } from "@/data/orderBook";

function BookRowItem({ row, side }: { row: OrderBookRow; side: "ask" | "bid" }) {
  const color = side === "ask" ? "text-down" : "text-up";
  const barColor = side === "ask" ? "bg-down-bg" : "bg-up-bg";
  return (
    <div className="relative flex justify-between px-0.5 py-0.5 text-[11px]">
      <div className={`absolute inset-0 ${barColor}`} style={{ width: `${row.depthPercent}%` }} />
      <span className={`relative font-mono ${color}`}>{row.price}</span>
      <span className="relative font-mono text-ink-soft">{row.size}</span>
    </div>
  );
}

export function OrderBookPanel({ symbol = "BTCUSDT" }: { symbol?: string }) {
  const [orderBook, setOrderBook] = useState<OrderBook | null>(null);

  useEffect(() => {
    let cancelled = false;
    getOrderBook(symbol).then((data) => {
      if (!cancelled) setOrderBook(data);
    });
    return () => {
      cancelled = true;
    };
  }, [symbol]);

  if (!orderBook) {
    return <div className="h-full rounded-xl border border-border bg-surface p-2.5" />;
  }

  return (
    <div className="flex h-full min-h-0 flex-col rounded-xl border border-border bg-surface p-2.5">
      <div className="mb-1 text-[10px] text-ink-faint">Order book</div>
      <div className="flex flex-col-reverse gap-px">
        {orderBook.asks.map((row) => (
          <BookRowItem key={row.price} row={row} side="ask" />
        ))}
      </div>
      <div className="py-1.5 text-center font-mono text-xs font-extrabold">{orderBook.lastPrice}</div>
      <div className="flex flex-col gap-px">
        {orderBook.bids.map((row) => (
          <BookRowItem key={row.price} row={row} side="bid" />
        ))}
      </div>
      <div className="grow" />
      <div className="mt-1 flex flex-col gap-0.5 border-t border-border pt-1.5">
        {orderBook.watchRows.map((row) => (
          <div key={row.symbol} className="flex justify-between text-[11px]">
            <span className="text-ink-soft">{row.symbol}</span>
            <span className={`font-mono ${row.positive ? "text-up" : "text-down"}`}>{row.changePercent}</span>
          </div>
        ))}
      </div>
    </div>
  );
}
