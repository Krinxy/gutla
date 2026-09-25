// ---
// Owner: Krinxy <dominic.bechtold@icloud.com>
// Contributors: Krinxy <dominic.bechtold@icloud.com>
// Last modified: 2026-09-23
// ---
import { appMode } from "@/lib/config";
import { apiGet } from "@/lib/apiClient";

export type MarketTicker = {
  symbol: string;
  name: string;
  price: string;
  changePercent: string;
  positive: boolean;
  volume24h: string;
  high24h: string;
  low24h: string;
};

export type MarketInstrument = {
  symbol: string;
  name: string;
  category: string;
  exchange: string;
};

export type MarketSearchResult = {
  results: MarketInstrument[];
  categories: string[];
};

const mockTicker: MarketTicker = {
  symbol: "BTC/USDT",
  name: "Bitcoin",
  price: "28,353.45",
  changePercent: "+0.35%",
  positive: true,
  volume24h: "$35.8M",
  high24h: "28,540.10",
  low24h: "28,041.20",
};

const mockInstruments: MarketInstrument[] = [
  { symbol: "BTC/USDT", name: "Bitcoin", category: "crypto", exchange: "binance" },
  { symbol: "ETH/USDT", name: "Ethereum", category: "crypto", exchange: "binance" },
  { symbol: "SOL/USDT", name: "Solana", category: "crypto", exchange: "binance" },
  { symbol: "BNB/USDT", name: "BNB", category: "crypto", exchange: "binance" },
  { symbol: "XRP/USDT", name: "XRP", category: "crypto", exchange: "binance" },
  { symbol: "SPY", name: "SPDR S&P 500 ETF Trust", category: "etf", exchange: "nyse-arca" },
  { symbol: "QQQ", name: "Invesco QQQ Trust", category: "etf", exchange: "nasdaq" },
  { symbol: "GLD", name: "SPDR Gold Shares", category: "etf", exchange: "nyse-arca" },
  { symbol: "AAPL", name: "Apple Inc.", category: "stock", exchange: "nasdaq" },
  { symbol: "MSFT", name: "Microsoft Corp.", category: "stock", exchange: "nasdaq" },
  { symbol: "NVDA", name: "NVIDIA Corp.", category: "stock", exchange: "nasdaq" },
  { symbol: "TSLA", name: "Tesla Inc.", category: "stock", exchange: "nasdaq" },
  { symbol: "EUR/USD", name: "Euro / US Dollar", category: "forex", exchange: "oanda" },
  { symbol: "GBP/USD", name: "British Pound / US Dollar", category: "forex", exchange: "oanda" },
];

const mockCategories = ["crypto", "etf", "stock", "forex"];

export async function getMarketTicker(symbol: string): Promise<MarketTicker> {
  if (appMode === "mock") {
    return mockTicker;
  }
  try {
    return await apiGet<MarketTicker>(`/markets/${symbol}/ticker`);
  } catch {
    return mockTicker;
  }
}

function searchMockInstruments(query?: string, category?: string): MarketSearchResult {
  const lowerQuery = query?.toLowerCase();
  const results = mockInstruments.filter((instrument) => {
    const matchesQuery =
      !lowerQuery ||
      instrument.symbol.toLowerCase().includes(lowerQuery) ||
      instrument.name.toLowerCase().includes(lowerQuery);
    const matchesCategory = !category || instrument.category === category;
    return matchesQuery && matchesCategory;
  });
  return { results, categories: mockCategories };
}

export async function searchMarketInstruments(query?: string, category?: string): Promise<MarketSearchResult> {
  if (appMode === "mock") {
    return searchMockInstruments(query, category);
  }
  const params = new URLSearchParams();
  if (query) params.set("q", query);
  if (category) params.set("category", category);
  const queryString = params.toString();
  try {
    return await apiGet<MarketSearchResult>(`/markets/search${queryString ? `?${queryString}` : ""}`);
  } catch {
    return searchMockInstruments(query, category);
  }
}

export type MarketMover = {
  symbol: string;
  name: string;
  changePercent: number;
  positive: boolean;
};

const mockTopPerformers: MarketMover[] = [
  { symbol: "SOL/USDT", name: "Solana", changePercent: 8.42, positive: true },
  { symbol: "BTC/USDT", name: "Bitcoin", changePercent: 5.9, positive: true },
  { symbol: "NVDA", name: "NVIDIA Corp.", changePercent: 4.15, positive: true },
  { symbol: "GLD", name: "SPDR Gold Shares", changePercent: 2.3, positive: true },
  { symbol: "ETH/USDT", name: "Ethereum", changePercent: -1.85, positive: false },
];

export async function getTopPerformers(): Promise<MarketMover[]> {
  if (appMode === "mock") {
    return mockTopPerformers;
  }
  try {
    return await apiGet<MarketMover[]>("/markets/top-performers");
  } catch {
    return mockTopPerformers;
  }
}
