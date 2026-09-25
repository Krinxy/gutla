// ---
// Owner: Krinxy <dominic.bechtold@icloud.com>
// Contributors: Krinxy <dominic.bechtold@icloud.com>
// Last modified: 2026-09-21
// ---
import { useEffect, useState } from "react";
import { getSignals, type Signal } from "@/data/signals";

export function SignalsPanel() {
  const [signals, setSignals] = useState<Signal[]>([]);

  useEffect(() => {
    let cancelled = false;
    getSignals().then((data) => {
      if (!cancelled) setSignals(data);
    });
    return () => {
      cancelled = true;
    };
  }, []);

  return (
    <div className="flex h-full flex-col rounded-xl border border-border bg-surface p-2.5">
      <div className="mb-1.5 text-[10px] text-ink-faint">Signals</div>
      <div className="flex flex-col gap-0.5">
        {signals.map((signal) => (
          <div key={signal.symbol} className="flex justify-between text-[11px]">
            <span className={`font-mono font-extrabold ${signal.positive ? "text-up" : "text-down"}`}>
              {signal.action} {signal.symbol}
            </span>
            <span className="font-mono text-ink-faint">{signal.confidence.toFixed(2)}</span>
          </div>
        ))}
      </div>
    </div>
  );
}
