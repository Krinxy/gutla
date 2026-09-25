// ---
// Owner: Krinxy <dominic.bechtold@icloud.com>
// Contributors: Krinxy <dominic.bechtold@icloud.com>
// Last modified: 2026-09-21
// ---
import { useState } from "react";
import { PriceChart } from "@/components/dashboard/PriceChart";
import { DrawingCanvas } from "@/components/markets/DrawingCanvas";
import { DrawingToolbar, type DrawingTool } from "@/components/markets/DrawingToolbar";

export function MarketChartPanel({ symbol }: { symbol: string }) {
  const [tool, setTool] = useState<DrawingTool>("cursor");

  return (
    <div className="flex h-full rounded-xl border border-border bg-surface p-2.5">
      <DrawingToolbar tool={tool} onToolChange={setTool} />
      <div className="relative min-w-0 grow">
        <PriceChart symbol={symbol} />
        <DrawingCanvas tool={tool} />
      </div>
    </div>
  );
}
