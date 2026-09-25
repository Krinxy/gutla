// ---
// Owner: Krinxy <dominic.bechtold@icloud.com>
// Contributors: Krinxy <dominic.bechtold@icloud.com>
// Last modified: 2026-09-21
// ---
import { cn } from "@/lib/utils";
import type { AlgorithmSummary } from "@/data/algorithms";

const statusColor: Record<AlgorithmSummary["status"], string> = {
  active: "bg-up",
  idle: "bg-ink-faint",
  failed: "bg-down",
};

type AlgorithmCardProps = {
  algorithm: AlgorithmSummary;
  selected: boolean;
  onSelect: () => void;
};

export function AlgorithmCard({ algorithm, selected, onSelect }: AlgorithmCardProps) {
  return (
    <button
      type="button"
      onClick={onSelect}
      className={cn(
        "rounded-xl border p-3.5 text-left",
        selected ? "border-accent bg-surface" : "border-border bg-surface",
      )}
    >
      <div className="mb-2 flex items-center justify-between">
        <span className="font-mono text-[13px] font-bold">{algorithm.name}</span>
        <span className={`h-1.5 w-1.5 rounded-full ${statusColor[algorithm.status]}`} />
      </div>
      <span
        className={cn(
          "rounded-full px-2 py-0.5 text-[10px] font-bold",
          selected ? "bg-accent text-accent-ink" : "bg-surface-2 text-ink-soft",
        )}
      >
        {algorithm.category}
      </span>
      <div className="mt-2.5 flex gap-3.5">
        {Object.entries(algorithm.metrics).map(([label, value]) => (
          <div key={label}>
            <div className="font-mono text-sm font-extrabold">{value}</div>
            <div className="text-[10px] text-ink-faint">{label}</div>
          </div>
        ))}
        {Object.keys(algorithm.metrics).length === 0 && (
          <div className="font-mono text-sm font-extrabold text-ink-faint">failed run</div>
        )}
      </div>
    </button>
  );
}
