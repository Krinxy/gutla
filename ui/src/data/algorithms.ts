// ---
// Owner: Krinxy <dominic.bechtold@icloud.com>
// Contributors: Krinxy <dominic.bechtold@icloud.com>
// Last modified: 2026-09-21
// ---
import { appMode } from "@/lib/config";
import { apiGet } from "@/lib/apiClient";

export type AlgorithmStatus = "active" | "idle" | "failed";

export type AlgorithmSummary = {
  name: string;
  category: string;
  status: AlgorithmStatus;
  metrics: Record<string, string>;
};

export type AlgorithmDetail = AlgorithmSummary & {
  manifestPath: string;
  registryCall: string;
  description: string[];
  scoreHistory: number[];
  baselineHistory: number[];
};

const mockSummaries: AlgorithmSummary[] = [
  { name: "cnn_v2", category: "CNN", status: "active", metrics: { accuracy: "71%", sharpe: "1.8" } },
  { name: "rl_baseline", category: "Reinforcement", status: "idle", metrics: { "win rate": "63%", sharpe: "1.2" } },
  { name: "vae_experiment", category: "VAE", status: "failed", metrics: {} },
  { name: "feature_xgb", category: "Classical", status: "idle", metrics: { accuracy: "68%" } },
  { name: "jev_signal_llm", category: "LLM", status: "active", metrics: { "avg latency": "0.4s" } },
];

const mockDetail: AlgorithmDetail = {
  ...mockSummaries[0],
  manifestPath: "ml/config/algorithms/cnn_v2.json",
  registryCall: 'Registry.instance().algorithm("cnn")',
  description: [
    "Convolutional pattern classifier over multi-timeframe OHLCV windows, trained on 1D/4H/15m stacked candles. Outputs a Buy / Sell / Neutral signal per asset with a confidence score.",
    "Retrained weekly against the latest 1Y window; validated against a held-out 3M slice before promotion. Falls back to feature_xgb when confidence drops below 0.55.",
  ],
  scoreHistory: [10, 15, 12, 30, 25, 42, 35, 55, 50, 40],
  baselineHistory: [8, 9, 7, 11, 9, 14, 12, 16, 14, 18],
};

export async function getAlgorithmSummaries(): Promise<AlgorithmSummary[]> {
  if (appMode === "mock") {
    return mockSummaries;
  }
  try {
    return await apiGet<AlgorithmSummary[]>("/algorithms");
  } catch {
    return mockSummaries;
  }
}

export async function getAlgorithmDetail(name: string): Promise<AlgorithmDetail> {
  if (appMode === "mock") {
    return { ...mockDetail, name };
  }
  try {
    return await apiGet<AlgorithmDetail>(`/algorithms/${name}`);
  } catch {
    return { ...mockDetail, name };
  }
}
