// ---
// Owner: Krinxy <dominic.bechtold@icloud.com>
// Contributors: Krinxy <dominic.bechtold@icloud.com>
// Last modified: 2026-09-21
// ---
import { useEffect, useState } from "react";
import { AlgorithmCard } from "@/components/algorithms/AlgorithmCard";
import { AlgorithmDetailPanel } from "@/components/algorithms/AlgorithmDetailPanel";
import { getAlgorithmSummaries, getAlgorithmDetail, type AlgorithmSummary, type AlgorithmDetail } from "@/data/algorithms";

export function AlgorithmsPage() {
  const [summaries, setSummaries] = useState<AlgorithmSummary[]>([]);
  const [selectedName, setSelectedName] = useState<string | null>(null);
  const [detail, setDetail] = useState<AlgorithmDetail | null>(null);

  useEffect(() => {
    let cancelled = false;
    getAlgorithmSummaries().then((data) => {
      if (cancelled) return;
      setSummaries(data);
      setSelectedName((current) => current ?? data[0]?.name ?? null);
    });
    return () => {
      cancelled = true;
    };
  }, []);

  useEffect(() => {
    if (!selectedName) return;
    let cancelled = false;
    getAlgorithmDetail(selectedName).then((data) => {
      if (!cancelled) setDetail(data);
    });
    return () => {
      cancelled = true;
    };
  }, [selectedName]);

  return (
    <div className="flex h-full flex-col gap-3.5 p-4">
      <div>
        <h1 className="text-[19px] font-bold">Algorithms</h1>
        <div className="mt-0.5 text-xs text-ink-faint">
          Every registered approach — one JSON manifest per algorithm drives this page
        </div>
      </div>

      <div className="grid min-h-0 grow grid-cols-[1fr_1.3fr] gap-3.5">
        <div className="flex flex-col gap-2 overflow-y-auto">
          {summaries.map((algorithm) => (
            <AlgorithmCard
              key={algorithm.name}
              algorithm={algorithm}
              selected={algorithm.name === selectedName}
              onSelect={() => setSelectedName(algorithm.name)}
            />
          ))}
        </div>
        {detail && <AlgorithmDetailPanel detail={detail} />}
      </div>
    </div>
  );
}
