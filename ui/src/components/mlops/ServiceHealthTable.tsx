// ---
// Owner: Krinxy <dominic.bechtold@icloud.com>
// Contributors: Krinxy <dominic.bechtold@icloud.com>
// Last modified: 2026-09-21
// ---
import type { ServiceHealthRow, ServiceStatus } from "@/data/mlops";

const cellColor: Record<ServiceStatus, string> = {
  up: "bg-up",
  degraded: "bg-[#e0a72e]",
  down: "bg-down",
  not_built: "bg-border",
};

const statusLabel: Record<ServiceStatus, string> = {
  up: "up",
  degraded: "degraded",
  down: "down",
  not_built: "not built",
};

export function ServiceHealthTable({ rows }: { rows: ServiceHealthRow[] }) {
  return (
    <div className="flex h-full flex-col overflow-hidden rounded-2xl border border-border bg-surface p-5">
      {rows.map((row) => (
        <div key={row.name} className="flex items-center gap-5 py-3.5 border-b border-border last:border-b-0">
          <div className="w-[190px] shrink-0">
            <span className="font-mono text-[13px] font-bold">{row.name}</span>
            <div className="mt-1.5 inline-block rounded-full bg-surface-2 px-2.5 py-0.5 text-[10px] font-bold text-ink-soft">
              {row.deployment}
            </div>
          </div>
          <div className="grid grow grid-cols-[repeat(28,1fr)] gap-[3px]">
            {row.historyCells.map((cell, index) => (
              <div key={index} className={`h-[22px] rounded ${cellColor[cell]}`} />
            ))}
          </div>
          <div className="w-[70px] shrink-0 text-right font-mono text-[13px] font-bold">
            {row.uptimePercent ?? "—"}
          </div>
          <div className="w-[80px] shrink-0 text-right text-xs font-bold text-ink-faint">
            {statusLabel[row.status]}
          </div>
        </div>
      ))}
    </div>
  );
}
