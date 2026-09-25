// ---
// Owner: Krinxy <dominic.bechtold@icloud.com>
// Contributors: Krinxy <dominic.bechtold@icloud.com>
// Last modified: 2026-09-21
// ---
import type { AlgorithmDetail } from "@/data/algorithms";

function toPolylinePoints(values: number[], width: number, height: number): string {
  const max = Math.max(...values, 1);
  const step = width / (values.length - 1);
  return values.map((value, index) => `${index * step},${height - (value / max) * height}`).join(" ");
}

export function AlgorithmDetailPanel({ detail }: { detail: AlgorithmDetail }) {
  return (
    <div className="flex h-full flex-col overflow-hidden rounded-2xl border border-border bg-surface p-6">
      <div className="mb-1 flex items-center justify-between">
        <div className="flex items-center gap-2">
          <h2 className="text-lg font-bold">{detail.name}</h2>
          <span className="rounded-full bg-accent px-2 py-0.5 text-[10px] font-bold text-accent-ink">
            {detail.category}
          </span>
          <span className="rounded-full border border-border bg-surface-2 px-2 py-0.5 text-[10px] font-bold text-up">
            {detail.status}
          </span>
        </div>
        <span className="font-mono text-[11px] text-ink-faint">{detail.manifestPath}</span>
      </div>
      <div className="mb-4 text-xs text-ink-faint">{detail.registryCall}</div>

      <div className="mb-4 rounded-xl border border-border bg-bg p-4">
        <svg width="100%" height="120" viewBox="0 0 700 120" preserveAspectRatio="none">
          <polyline
            points={toPolylinePoints(detail.scoreHistory, 700, 100)}
            fill="none"
            stroke="#34d399"
            strokeWidth={3}
            strokeLinecap="round"
            strokeLinejoin="round"
          />
          <polyline
            points={toPolylinePoints(detail.baselineHistory, 700, 100)}
            fill="none"
            stroke="#3a3a40"
            strokeWidth={2}
            strokeDasharray="5 5"
            strokeLinecap="round"
          />
        </svg>
      </div>

      <div className="mb-4 grid grid-cols-4 gap-2.5">
        {Object.entries(detail.metrics).map(([label, value]) => (
          <div key={label} className="rounded-lg border border-border bg-bg px-3 py-2.5">
            <div className="font-mono text-base font-extrabold">{value}</div>
            <div className="text-[10px] text-ink-faint">{label}</div>
          </div>
        ))}
      </div>

      <div className="flex flex-col gap-2.5 overflow-hidden text-[13px] leading-relaxed text-ink-soft">
        {detail.description.map((paragraph, index) => (
          <p key={index}>{paragraph}</p>
        ))}
      </div>
    </div>
  );
}
