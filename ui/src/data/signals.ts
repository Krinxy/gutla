// ---
// Owner: Krinxy <dominic.bechtold@icloud.com>
// Contributors: Krinxy <dominic.bechtold@icloud.com>
// Last modified: 2026-09-21
// ---
import { appMode } from "@/lib/config";
import { apiGet } from "@/lib/apiClient";

export type Signal = {
  symbol: string;
  action: "BUY" | "SELL";
  confidence: number;
  positive: boolean;
};

const mockSignals: Signal[] = [
  { symbol: "BTC", action: "BUY", confidence: 0.82, positive: true },
  { symbol: "ETH", action: "SELL", confidence: 0.61, positive: false },
];

export async function getSignals(): Promise<Signal[]> {
  if (appMode === "mock") {
    return mockSignals;
  }
  try {
    return await apiGet<Signal[]>("/algorithms/signals");
  } catch {
    return mockSignals;
  }
}
