// ---
// Owner: Krinxy <dominic.bechtold@icloud.com>
// Contributors: Krinxy <dominic.bechtold@icloud.com>
// Last modified: 2026-09-23
// ---
import { useEffect, useState } from "react";
import { FlightClusterMap } from "@/components/infohub/FlightClusterMap";
import { getFlightClusters, type FlightClusterSignal } from "@/data/flights";

function formatDetectedAt(iso: string): string {
  return new Date(iso).toLocaleString(undefined, { month: "short", day: "numeric", hour: "2-digit", minute: "2-digit" });
}

export function InfoHubPage() {
  const [clusters, setClusters] = useState<FlightClusterSignal[]>([]);

  useEffect(() => {
    let cancelled = false;
    getFlightClusters().then((data) => {
      if (!cancelled) setClusters(data);
    });
    return () => {
      cancelled = true;
    };
  }, []);

  return (
    <div className="flex h-full flex-col gap-2.5 p-4">
      <div className="flex items-center gap-2 px-1">
        <span className="text-[15px] font-extrabold">gutla / info hub</span>
        <span className="text-[11px] text-ink-faint">private-jet clusters over Europe &middot; mock data, no live feed wired yet</span>
      </div>

      <div className="grid min-h-0 grow grid-cols-[1.6fr_1fr] gap-2.5">
        <div className="rounded-xl border border-border bg-surface p-3">
          <FlightClusterMap clusters={clusters} />
        </div>

        <div className="flex min-h-0 flex-col rounded-xl border border-border bg-surface p-2.5">
          <div className="mb-1.5 text-[10px] text-ink-faint">Detected clusters</div>
          <div className="flex min-h-0 grow flex-col gap-1.5 overflow-y-auto">
            {clusters.map((cluster) => (
              <div key={cluster.location} className="rounded-lg border border-border bg-surface-2 p-2.5">
                <div className="flex items-center justify-between">
                  <span className="text-[12px] font-bold">{cluster.location}</span>
                  <span className="font-mono text-[10px] text-ink-faint">{formatDetectedAt(cluster.detectedAt)}</span>
                </div>
                <div className="mt-1 flex gap-4 text-[11px] text-ink-soft">
                  <span>{cluster.aircraftCount} aircraft</span>
                  <span>~{cluster.notablePassengerEstimate} notable passengers</span>
                </div>
                <div className="mt-1 text-[10px] text-ink-faint">source: {cluster.source}</div>
              </div>
            ))}
            {clusters.length === 0 && <div className="p-4 text-center text-[11px] text-ink-faint">No clusters detected</div>}
          </div>
        </div>
      </div>
    </div>
  );
}
