// ---
// Owner: Krinxy <dominic.bechtold@icloud.com>
// Contributors: Krinxy <dominic.bechtold@icloud.com>
// Last modified: 2026-09-26
// ---
use serde::{Deserialize, Serialize};

use crate::infra::api_client::ApiClient;
use crate::infra::config::{AppConfig, AppMode};

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Signal {
    pub symbol: String,
    pub action: String,
    pub confidence: f64,
    pub positive: bool,
}

fn mock_signals() -> Vec<Signal> {
    vec![
        Signal { symbol: "BTC".into(), action: "BUY".into(), confidence: 0.82, positive: true },
        Signal { symbol: "ETH".into(), action: "SELL".into(), confidence: 0.61, positive: false },
    ]
}

pub struct SignalsHandler {
    client: ApiClient,
    mode: AppMode,
}

impl SignalsHandler {
    pub fn new() -> Self {
        let config = AppConfig::load();
        Self {
            client: ApiClient::new(config.java_base_url),
            mode: config.mode,
        }
    }

    pub async fn get_signals(&self) -> Vec<Signal> {
        if self.mode == AppMode::Mock {
            return mock_signals();
        }
        self.client
            .get::<Vec<Signal>>("/algorithms/signals")
            .await
            .unwrap_or_else(|_| mock_signals())
    }
}
