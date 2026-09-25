// ---
// Owner: Krinxy <dominic.bechtold@icloud.com>
// Contributors: Krinxy <dominic.bechtold@icloud.com>
// Last modified: 2026-09-26
// ---
export function mount_price_chart(container) {
    const LightweightCharts = window.LightweightCharts;
    const chart = LightweightCharts.createChart(container, {
        autoSize: true,
        layout: {
            background: { color: "transparent" },
            textColor: "#8b8b93",
            fontFamily: "Inter, system-ui, sans-serif",
            fontSize: 11,
        },
        grid: {
            vertLines: { visible: false },
            horzLines: { color: "#232329" },
        },
        rightPriceScale: { borderColor: "#232329" },
        timeScale: { borderColor: "#232329" },
        crosshair: { mode: 0 },
    });

    const candleSeries = chart.addSeries(LightweightCharts.CandlestickSeries, {
        upColor: "#3ed598",
        downColor: "#ff5c5c",
        borderVisible: false,
        wickUpColor: "#3ed598",
        wickDownColor: "#ff5c5c",
    });
    candleSeries.priceScale().applyOptions({ scaleMargins: { top: 0.05, bottom: 0.3 } });

    const volumeSeries = chart.addSeries(LightweightCharts.HistogramSeries, {
        priceFormat: { type: "volume" },
        priceScaleId: "",
    });
    volumeSeries.priceScale().applyOptions({ scaleMargins: { top: 0.8, bottom: 0 } });

    return {
        setData(candles, volume) {
            candleSeries.setData(candles);
            volumeSeries.setData(volume);
            chart.timeScale().fitContent();
        },
        remove() {
            chart.remove();
        },
    };
}
