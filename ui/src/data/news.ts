// ---
// Owner: Krinxy <dominic.bechtold@icloud.com>
// Contributors: Krinxy <dominic.bechtold@icloud.com>
// Last modified: 2026-09-23
// ---
import { appMode } from "@/lib/config";
import { apiGet } from "@/lib/apiClient";

export type NewsPostAnalysis = {
  source: string;
  postId: string;
  publishedAt: string;
  summary: string;
  marketRelevanceScore: number;
  relatedAssets: string[];
};

const mockNews: NewsPostAnalysis[] = [
  {
    source: "Reuters",
    postId: "reu-88213",
    publishedAt: "2026-09-23T07:12:00Z",
    summary: "US spot bitcoin ETF inflows hit a three-week high as rate-cut odds firm up.",
    marketRelevanceScore: 0.86,
    relatedAssets: ["BTC/USDT", "SPY"],
  },
  {
    source: "Bloomberg",
    postId: "bbg-40217",
    publishedAt: "2026-09-23T05:40:00Z",
    summary: "Solana network throughput sets a new record ahead of a major validator client upgrade.",
    marketRelevanceScore: 0.63,
    relatedAssets: ["SOL/USDT"],
  },
  {
    source: "Wall Street Journal",
    postId: "wsj-51902",
    publishedAt: "2026-09-22T21:05:00Z",
    summary: "Apple supplier checks point to stronger-than-expected holiday quarter shipment volumes.",
    marketRelevanceScore: 0.58,
    relatedAssets: ["AAPL"],
  },
  {
    source: "CoinDesk",
    postId: "cd-73310",
    publishedAt: "2026-09-22T18:22:00Z",
    summary: "Ethereum layer-2 fee revenue overtakes mainnet for the first time this cycle.",
    marketRelevanceScore: 0.71,
    relatedAssets: ["ETH/USDT"],
  },
  {
    source: "Financial Times",
    postId: "ft-29981",
    publishedAt: "2026-09-22T14:50:00Z",
    summary: "Gold holds near record highs as central banks continue diversifying reserves away from the dollar.",
    marketRelevanceScore: 0.47,
    relatedAssets: ["GLD"],
  },
];

export async function getNewsFeed(): Promise<NewsPostAnalysis[]> {
  if (appMode === "mock") {
    return mockNews;
  }
  try {
    return await apiGet<NewsPostAnalysis[]>("/agentic/news-feed");
  } catch {
    return mockNews;
  }
}
