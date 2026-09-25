// ---
// Owner: Krinxy <dominic.bechtold@icloud.com>
// Contributors: Krinxy <dominic.bechtold@icloud.com>
// Last modified: 2026-09-21
// ---
import type { CandlestickData, HistogramData, Time } from "lightweight-charts";
import { appMode } from "@/lib/config";
import { apiGet } from "@/lib/apiClient";

export type CandleSeries = {
  candles: CandlestickData<Time>[];
  volume: HistogramData<Time>[];
};

function buildMockCandleSeries(): CandleSeries {
  const start = Math.floor(Date.UTC(2026, 8, 1) / 1000);
  const dayInSeconds = 24 * 60 * 60;
  let price = 27200;
  const candles: CandlestickData<Time>[] = [];
  const volume: HistogramData<Time>[] = [];

  for (let index = 0; index < 60; index += 1) {
    const drift = Math.sin(index / 6) * 120 + (Math.random() - 0.45) * 180;
    const open = price;
    const close = open + drift;
    const high = Math.max(open, close) + Math.random() * 90;
    const low = Math.min(open, close) - Math.random() * 90;
    price = close;
    const time = (start + index * dayInSeconds) as Time;
    const positive = close >= open;
    candles.push({ time, open, high, low, close });
    volume.push({
      time,
      value: 400 + Math.random() * 600,
      color: positive ? "#0e3324" : "#3a1616",
    });
  }
  return { candles, volume };
}

export async function getCandles(symbol: string): Promise<CandleSeries> {
  if (appMode === "mock") {
    return buildMockCandleSeries();
  }
  try {
    return await apiGet<CandleSeries>(`/markets/${symbol}/candles`);
  } catch {
    return buildMockCandleSeries();
  }
}
