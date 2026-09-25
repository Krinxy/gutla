// ---
// Owner: Krinxy <dominic.bechtold@icloud.com>
// Contributors: Krinxy <dominic.bechtold@icloud.com>
// Last modified: 2026-09-21
// ---
import { useEffect, useState } from "react";
import { getPositions, type Position } from "@/data/positions";

export function PositionsPanel() {
  const [positions, setPositions] = useState<Position[]>([]);

  useEffect(() => {
    let cancelled = false;
    getPositions().then((data) => {
      if (!cancelled) setPositions(data);
    });
    return () => {
      cancelled = true;
    };
  }, []);

  return (
    <div className="flex h-full flex-col rounded-xl border border-border bg-surface p-2.5">
      <div className="mb-1.5 text-[10px] text-ink-faint">Positions</div>
      <div className="flex flex-col gap-0.5">
        {positions.map((position) => (
          <div key={position.symbol} className="flex justify-between text-[11px]">
            <span className="font-mono font-bold">{position.symbol}</span>
            <span className={`font-mono ${position.positive ? "text-up" : "text-down"}`}>
              {position.side} {position.changePercent}
            </span>
          </div>
        ))}
      </div>
    </div>
  );
}
