// ---
// Owner: Krinxy <dominic.bechtold@icloud.com>
// Contributors: Krinxy <dominic.bechtold@icloud.com>
// Last modified: 2026-10-02
// ---
use serde::{Deserialize, Serialize};

use crate::infra::api_client::ApiClient;
use crate::infra::config::{AppConfig, AppMode};

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Order {
    pub id: String,
    pub time: String,
    pub symbol: String,
    pub side: String,
    pub quantity: f64,
    pub price: f64,
    pub algo_code: String,
    pub status: String,
}

pub struct OrdersHandler {
    client: ApiClient,
    mode: AppMode,
}

impl OrdersHandler {
    pub fn new() -> Self {
        let config = AppConfig::load();
        Self {
            client: ApiClient::new(config.java_base_url),
            mode: config.mode,
        }
    }

    fn mock_order(id: &str, time: &str, symbol: &str, side: &str, quantity: f64, price: f64, algo_code: &str, status: &str) -> Order {
        Order {
            id: id.into(),
            time: time.into(),
            symbol: symbol.into(),
            side: side.into(),
            quantity,
            price,
            algo_code: algo_code.into(),
            status: status.into(),
        }
    }

    fn mock_orders() -> Vec<Order> {
        vec![
            Self::mock_order("ord-1042", "2026-10-01T09:20:00Z", "BTC/USDT", "BUY", 0.05, 28_310.0, "CNN2+XGB+JEV", "open"),
            Self::mock_order("ord-1041", "2026-10-01T07:05:00Z", "ETH/USDT", "BUY", 0.8, 1_868.5, "CNN2+XGB+JEV", "filled"),
            Self::mock_order("ord-1040", "2026-09-30T22:44:00Z", "SOL/USDT", "BUY", 12.0, 101.9, "RLB+JEV", "filled"),
            Self::mock_order("ord-1039", "2026-09-30T15:35:00Z", "AAPL", "SELL", 5.0, 192.1, "CNN2+XGB+JEV", "filled"),
            Self::mock_order("ord-1038", "2026-09-30T11:10:00Z", "SPY", "BUY", 1.0, 470.4, "XGB+CNN2", "filled"),
            Self::mock_order("ord-1037", "2026-09-29T18:02:00Z", "BTC/USDT", "SELL", 0.1, 28_790.0, "CNN2+XGB+JEV", "filled"),
            Self::mock_order("ord-1036", "2026-09-29T08:41:00Z", "EUR/USD", "BUY", 1_000.0, 1.0842, "XGB", "cancelled"),
            Self::mock_order("ord-1035", "2026-09-28T13:12:00Z", "NVDA", "BUY", 3.0, 118.7, "CNN2+XGB+JEV", "filled"),
        ]
    }

    pub async fn get_orders(&self) -> Vec<Order> {
        if self.mode == AppMode::Mock {
            return Self::mock_orders();
        }
        self.client
            .get::<Vec<Order>>("/orders")
            .await
            .unwrap_or_else(|_| Self::mock_orders())
    }
}
