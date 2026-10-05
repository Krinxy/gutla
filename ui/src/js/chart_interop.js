// ---
// Owner: Krinxy <dominic.bechtold@icloud.com>
// Contributors: Krinxy <dominic.bechtold@icloud.com>
// Last modified: 2026-10-05
// ---
export function mount_price_chart(container, upColor, downColor) {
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
        upColor: upColor,
        downColor: downColor,
        borderVisible: false,
        wickUpColor: upColor,
        wickDownColor: downColor,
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
        applyColors(upColor, downColor) {
            candleSeries.applyOptions({
                upColor: upColor,
                downColor: downColor,
                wickUpColor: upColor,
                wickDownColor: downColor,
            });
        },
        remove() {
            chart.remove();
        },
    };
}
