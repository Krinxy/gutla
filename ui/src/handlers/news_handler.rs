// ---
// Owner: Krinxy <dominic.bechtold@icloud.com>
// Contributors: Krinxy <dominic.bechtold@icloud.com>
// Last modified: 2026-09-26
// ---
use serde::{Deserialize, Serialize};

use crate::infra::api_client::ApiClient;
use crate::infra::config::{AppConfig, AppMode};

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct NewsPostAnalysis {
    pub source: String,
    pub post_id: String,
    pub published_at: String,
    pub summary: String,
    pub market_relevance_score: f64,
    pub related_assets: Vec<String>,
}

fn mock_news() -> Vec<NewsPostAnalysis> {
    let entry = |source: &str, post_id: &str, published_at: &str, summary: &str, score: f64, assets: &[&str]| NewsPostAnalysis {
        source: source.to_string(),
        post_id: post_id.to_string(),
        published_at: published_at.to_string(),
        summary: summary.to_string(),
        market_relevance_score: score,
        related_assets: assets.iter().map(|value| value.to_string()).collect(),
    };
    vec![
        entry(
            "Reuters",
            "reu-88213",
            "2026-09-23T07:12:00Z",
            "US spot bitcoin ETF inflows hit a three-week high as rate-cut odds firm up.",
            0.86,
            &["BTC/USDT", "SPY"],
        ),
        entry(
            "Bloomberg",
            "bbg-40217",
            "2026-09-23T05:40:00Z",
            "Solana network throughput sets a new record ahead of a major validator client upgrade.",
            0.63,
            &["SOL/USDT"],
        ),
        entry(
            "Wall Street Journal",
            "wsj-51902",
            "2026-09-22T21:05:00Z",
            "Apple supplier checks point to stronger-than-expected holiday quarter shipment volumes.",
            0.58,
            &["AAPL"],
        ),
        entry(
            "CoinDesk",
            "cd-73310",
            "2026-09-22T18:22:00Z",
            "Ethereum layer-2 fee revenue overtakes mainnet for the first time this cycle.",
            0.71,
            &["ETH/USDT"],
        ),
        entry(
            "Financial Times",
            "ft-29981",
            "2026-09-22T14:50:00Z",
            "Gold holds near record highs as central banks continue diversifying reserves away from the dollar.",
            0.47,
            &["GLD"],
        ),
    ]
}

pub struct NewsHandler {
    client: ApiClient,
    mode: AppMode,
}

impl NewsHandler {
    pub fn new() -> Self {
        let config = AppConfig::load();
        Self {
            client: ApiClient::new(config.java_base_url),
            mode: config.mode,
        }
    }

    pub async fn get_news_feed(&self) -> Vec<NewsPostAnalysis> {
        if self.mode == AppMode::Mock {
            return mock_news();
        }
        self.client
            .get::<Vec<NewsPostAnalysis>>("/agentic/news-feed")
            .await
            .unwrap_or_else(|_| mock_news())
    }
}
