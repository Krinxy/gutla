// ---
// Owner: Krinxy <dominic.bechtold@icloud.com>
// Contributors: Krinxy <dominic.bechtold@icloud.com>
// Last modified: 2026-09-21
// ---
import { appMode } from "@/lib/config";
import { apiGet } from "@/lib/apiClient";

export type UptimeStatus = {
  serviceName: string;
  currentlyUp: boolean;
  historyCells: boolean[];
};

const mockHistoryCells: boolean[] = Array.from({ length: 20 }, (_, index) => index !== 4 && index !== 12);

export async function getServiceUptime(serviceName: string): Promise<UptimeStatus> {
  if (appMode === "mock") {
    return { serviceName, currentlyUp: true, historyCells: mockHistoryCells };
  }
  try {
    await apiGet<{ status: string }>("/health");
    return { serviceName, currentlyUp: true, historyCells: mockHistoryCells };
  } catch {
    return { serviceName, currentlyUp: false, historyCells: mockHistoryCells };
  }
}
