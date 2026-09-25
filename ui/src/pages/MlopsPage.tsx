// ---
// Owner: Krinxy <dominic.bechtold@icloud.com>
// Contributors: Krinxy <dominic.bechtold@icloud.com>
// Last modified: 2026-09-21
// ---
import { useEffect, useState } from "react";
import { ServiceHealthTable } from "@/components/mlops/ServiceHealthTable";
import { getServiceHealthRows, getMlopsSummary, type ServiceHealthRow, type MlopsSummary } from "@/data/mlops";

export function MlopsPage() {
  const [rows, setRows] = useState<ServiceHealthRow[]>([]);
  const [summary, setSummary] = useState<MlopsSummary | null>(null);

  useEffect(() => {
    let cancelled = false;
    getServiceHealthRows().then((data) => {
      if (!cancelled) setRows(data);
    });
    getMlopsSummary().then((data) => {
      if (!cancelled) setSummary(data);
    });
    return () => {
      cancelled = true;
    };
  }, []);

  return (
    <div className="flex h-full flex-col gap-3.5 p-4">
      <div>
        <h1 className="text-[19px] font-bold">MLOps</h1>
        <div className="mt-0.5 text-xs text-ink-faint">Service uptime &amp; deployment shape, per service</div>
      </div>

      <div className="min-h-0 grow">
        <ServiceHealthTable rows={rows} />
      </div>

      {summary && (
        <div className="grid grid-cols-3 gap-3.5">
          <div className="rounded-xl border border-border bg-surface p-4">
            <div className="mb-1.5 text-xs text-ink-faint">Active strategy</div>
            <div className="font-mono text-base font-extrabold">{summary.activeStrategy}</div>
          </div>
          <div className="rounded-xl border border-border bg-surface p-4">
            <div className="mb-1.5 text-xs text-ink-faint">LLM hierarchy</div>
            <div className="font-mono text-base font-extrabold">{summary.llmHierarchy}</div>
          </div>
          <div className="rounded-xl border border-border bg-surface p-4">
            <div className="mb-1.5 text-xs text-ink-faint">Mode</div>
            <div className="font-mono text-base font-extrabold">{summary.mode}</div>
          </div>
        </div>
      )}
    </div>
  );
}
