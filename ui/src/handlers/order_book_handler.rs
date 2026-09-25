// ---
// Owner: Krinxy <dominic.bechtold@icloud.com>
// Contributors: Krinxy <dominic.bechtold@icloud.com>
// Last modified: 2026-09-26
// ---
use serde::{Deserialize, Serialize};

use crate::infra::api_client::ApiClient;
use crate::infra::config::{AppConfig, AppMode};

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct OrderBookRow {
    pub price: String,
    pub size: String,
    pub depth_percent: u32,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct WatchRow {
    pub symbol: String,
    pub change_percent: String,
    pub positive: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct OrderBook {
    pub last_price: String,
    pub asks: Vec<OrderBookRow>,
    pub bids: Vec<OrderBookRow>,
    pub watch_rows: Vec<WatchRow>,
}

fn mock_order_book() -> OrderBook {
    let row = |price: &str, size: &str, depth_percent: u32| OrderBookRow {
        price: price.to_string(),
        size: size.to_string(),
        depth_percent,
    };
    OrderBook {
        last_price: "28,353.45".into(),
        asks: vec![
            row("28,361.10", "0.412", 70),
            row("28,359.80", "0.220", 52),
            row("28,358.20", "0.150", 38),
            row("28,356.90", "0.081", 22),
        ],
        bids: vec![
            row("28,351.60", "0.093", 24),
            row("28,349.90", "0.176", 41),
            row("28,348.10", "0.264", 58),
            row("28,345.30", "0.401", 70),
        ],
        watch_rows: vec![
            WatchRow { symbol: "ETH".into(), change_percent: "-0.18%".into(), positive: false },
            WatchRow { symbol: "SOL".into(), change_percent: "+2.02%".into(), positive: true },
            WatchRow { symbol: "AAPL".into(), change_percent: "+0.68%".into(), positive: true },
        ],
    }
}

pub struct OrderBookHandler {
    client: ApiClient,
    mode: AppMode,
}

impl OrderBookHandler {
    pub fn new() -> Self {
        let config = AppConfig::load();
        Self {
            client: ApiClient::new(config.java_base_url),
            mode: config.mode,
        }
    }

    pub async fn get_order_book(&self, symbol: &str) -> OrderBook {
        if self.mode == AppMode::Mock {
            return mock_order_book();
        }
        self.client
            .get::<OrderBook>(&format!("/markets/{symbol}/order-book"))
            .await
            .unwrap_or_else(|_| mock_order_book())
    }
}
