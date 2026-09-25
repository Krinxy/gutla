// ---
// Owner: Krinxy <dominic.bechtold@icloud.com>
// Contributors: Krinxy <dominic.bechtold@icloud.com>
// Last modified: 2026-09-21
// ---
import { appMode } from "@/lib/config";
import { apiGet } from "@/lib/apiClient";

export type OrderBookRow = {
  price: string;
  size: string;
  depthPercent: number;
};

export type WatchRow = {
  symbol: string;
  changePercent: string;
  positive: boolean;
};

export type OrderBook = {
  lastPrice: string;
  asks: OrderBookRow[];
  bids: OrderBookRow[];
  watchRows: WatchRow[];
};

const mockOrderBook: OrderBook = {
  lastPrice: "28,353.45",
  asks: [
    { price: "28,361.10", size: "0.412", depthPercent: 70 },
    { price: "28,359.80", size: "0.220", depthPercent: 52 },
    { price: "28,358.20", size: "0.150", depthPercent: 38 },
    { price: "28,356.90", size: "0.081", depthPercent: 22 },
  ],
  bids: [
    { price: "28,351.60", size: "0.093", depthPercent: 24 },
    { price: "28,349.90", size: "0.176", depthPercent: 41 },
    { price: "28,348.10", size: "0.264", depthPercent: 58 },
    { price: "28,345.30", size: "0.401", depthPercent: 70 },
  ],
  watchRows: [
    { symbol: "ETH", changePercent: "-0.18%", positive: false },
    { symbol: "SOL", changePercent: "+2.02%", positive: true },
    { symbol: "AAPL", changePercent: "+0.68%", positive: true },
  ],
};

export async function getOrderBook(symbol: string): Promise<OrderBook> {
  if (appMode === "mock") {
    return mockOrderBook;
  }
  try {
    return await apiGet<OrderBook>(`/markets/${symbol}/order-book`);
  } catch {
    return mockOrderBook;
  }
}
