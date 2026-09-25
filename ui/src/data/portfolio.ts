// ---
// Owner: Krinxy <dominic.bechtold@icloud.com>
// Contributors: Krinxy <dominic.bechtold@icloud.com>
// Last modified: 2026-09-21
// ---
import { appMode } from "@/lib/config";
import { apiGet } from "@/lib/apiClient";

export type DashboardSummary = {
  portfolioValue: number;
  changePercent: number;
  volume24h: number;
  openPositionsCount: number;
  winRatePercent: number;
};

const mockDashboardSummary: DashboardSummary = {
  portfolioValue: 28353.45,
  changePercent: 0.35,
  volume24h: 35_800_000,
  openPositionsCount: 6,
  winRatePercent: 63,
};

export async function getDashboardSummary(): Promise<DashboardSummary> {
  if (appMode === "mock") {
    return mockDashboardSummary;
  }
  try {
    return await apiGet<DashboardSummary>("/dashboard/summary");
  } catch {
    return mockDashboardSummary;
  }
}

export type Holding = {
  symbol: string;
  name: string;
  quantity: number;
  avgEntryPrice: number;
  currentPrice: number;
  marketValue: number;
  unrealizedPnlPercent: number;
  allocationPercent: number;
};

const mockHoldings: Holding[] = [
  {
    symbol: "BTC/USDT",
    name: "Bitcoin",
    quantity: 0.42,
    avgEntryPrice: 24_120,
    currentPrice: 28_353.45,
    marketValue: 11_908.45,
    unrealizedPnlPercent: 17.55,
    allocationPercent: 42,
  },
  {
    symbol: "ETH/USDT",
    name: "Ethereum",
    quantity: 3.1,
    avgEntryPrice: 1_950,
    currentPrice: 1_870.2,
    marketValue: 5_797.62,
    unrealizedPnlPercent: -4.09,
    allocationPercent: 20,
  },
  {
    symbol: "SOL/USDT",
    name: "Solana",
    quantity: 48,
    avgEntryPrice: 88.4,
    currentPrice: 102.75,
    marketValue: 4_932,
    unrealizedPnlPercent: 16.23,
    allocationPercent: 17,
  },
  {
    symbol: "AAPL",
    name: "Apple Inc.",
    quantity: 20,
    avgEntryPrice: 178.3,
    currentPrice: 191.4,
    marketValue: 3_828,
    unrealizedPnlPercent: 7.35,
    allocationPercent: 14,
  },
  {
    symbol: "SPY",
    name: "SPDR S&P 500 ETF Trust",
    quantity: 4,
    avgEntryPrice: 452.1,
    currentPrice: 471.8,
    marketValue: 1_887.2,
    unrealizedPnlPercent: 4.36,
    allocationPercent: 7,
  },
];

export async function getHoldings(): Promise<Holding[]> {
  if (appMode === "mock") {
    return mockHoldings;
  }
  try {
    return await apiGet<Holding[]>("/portfolio/holdings");
  } catch {
    return mockHoldings;
  }
}
