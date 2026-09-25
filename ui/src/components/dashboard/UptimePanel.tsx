// ---
// Owner: Krinxy <dominic.bechtold@icloud.com>
// Contributors: Krinxy <dominic.bechtold@icloud.com>
// Last modified: 2026-09-21
// ---
import { useEffect, useState } from "react";
import { getServiceUptime, type UptimeStatus } from "@/data/uptime";

export function UptimePanel() {
  const [uptime, setUptime] = useState<UptimeStatus | null>(null);

  useEffect(() => {
    let cancelled = false;
    getServiceUptime("python").then((data) => {
      if (!cancelled) setUptime(data);
    });
    return () => {
      cancelled = true;
    };
  }, []);

  return (
    <div className="flex h-full flex-col rounded-xl border border-border bg-surface p-2.5">
      <div className="mb-1.5 flex items-center justify-between text-[10px] text-ink-faint">
        <span>Uptime &middot; {uptime?.serviceName ?? "python"}</span>
        {uptime && (
          <span className={uptime.currentlyUp ? "text-up" : "text-down"}>{uptime.currentlyUp ? "up" : "down"}</span>
        )}
      </div>
      <div className="grid grid-cols-[repeat(20,minmax(0,1fr))] gap-0.5">
        {(uptime?.historyCells ?? Array.from({ length: 20 }, () => true)).map((healthy, index) => (
          <div key={index} className={`aspect-square rounded-sm ${healthy ? "bg-up" : "bg-[#1b5a3e]"}`} />
        ))}
      </div>
    </div>
  );
}
