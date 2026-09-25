// ---
// Owner: Krinxy <dominic.bechtold@icloud.com>
// Contributors: Krinxy <dominic.bechtold@icloud.com>
// Last modified: 2026-09-21
// ---
import { useEffect, useRef } from "react";
import { createChart, CandlestickSeries, HistogramSeries, type IChartApi } from "lightweight-charts";
import { getCandles } from "@/data/candles";

type PriceChartProps = {
  symbol?: string;
};

export function PriceChart({ symbol = "BTCUSDT" }: PriceChartProps) {
  const containerRef = useRef<HTMLDivElement>(null);
  const chartRef = useRef<IChartApi | null>(null);

  useEffect(() => {
    const container = containerRef.current;
    if (!container) return;

    const chart = createChart(container, {
      autoSize: true,
      layout: {
        background: { color: "transparent" },
        textColor: "#65656d",
        fontFamily: "Plus Jakarta Sans, system-ui, sans-serif",
        fontSize: 11,
      },
      grid: {
        vertLines: { visible: false },
        horzLines: { color: "#232428" },
      },
      rightPriceScale: { borderColor: "#232428" },
      timeScale: { borderColor: "#232428" },
      crosshair: { mode: 0 },
    });
    chartRef.current = chart;

    const candleSeries = chart.addSeries(CandlestickSeries, {
      upColor: "#22e88f",
      downColor: "#ff5c5c",
      borderVisible: false,
      wickUpColor: "#22e88f",
      wickDownColor: "#ff5c5c",
    });
    candleSeries.priceScale().applyOptions({ scaleMargins: { top: 0.05, bottom: 0.3 } });

    const volumeSeries = chart.addSeries(HistogramSeries, {
      priceFormat: { type: "volume" },
      priceScaleId: "",
    });
    volumeSeries.priceScale().applyOptions({ scaleMargins: { top: 0.8, bottom: 0 } });

    let cancelled = false;
    getCandles(symbol).then(({ candles, volume }) => {
      if (cancelled) return;
      candleSeries.setData(candles);
      volumeSeries.setData(volume);
      chart.timeScale().fitContent();
    });

    return () => {
      cancelled = true;
      chart.remove();
      chartRef.current = null;
    };
  }, [symbol]);

  return <div ref={containerRef} className="isolate h-full w-full" />;
}
