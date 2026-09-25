// ---
// Owner: Krinxy <dominic.bechtold@icloud.com>
// Contributors: Krinxy <dominic.bechtold@icloud.com>
// Last modified: 2026-09-21
// ---
import { appMode } from "@/lib/config";
import { apiGet } from "@/lib/apiClient";

export type Position = {
  symbol: string;
  side: "LONG" | "SHORT";
  changePercent: string;
  positive: boolean;
};

const mockPositions: Position[] = [
  { symbol: "BTC", side: "LONG", changePercent: "+2.1%", positive: true },
  { symbol: "ETH", side: "SHORT", changePercent: "-0.4%", positive: false },
  { symbol: "SOL", side: "LONG", changePercent: "+5.8%", positive: true },
];

export async function getPositions(): Promise<Position[]> {
  if (appMode === "mock") {
    return mockPositions;
  }
  try {
    return await apiGet<Position[]>("/positions");
  } catch {
    return mockPositions;
  }
}
