// ---
// Owner: Krinxy <dominic.bechtold@icloud.com>
// Contributors: Krinxy <dominic.bechtold@icloud.com>
// Last modified: 2026-09-26
// ---
use serde::{Deserialize, Serialize};

use crate::infra::api_client::ApiClient;
use crate::infra::config::{AppConfig, AppMode};

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Position {
    pub symbol: String,
    pub side: String,
    pub change_percent: String,
    pub positive: bool,
}

fn mock_positions() -> Vec<Position> {
    vec![
        Position { symbol: "BTC".into(), side: "LONG".into(), change_percent: "+2.1%".into(), positive: true },
        Position { symbol: "ETH".into(), side: "SHORT".into(), change_percent: "-0.4%".into(), positive: false },
        Position { symbol: "SOL".into(), side: "LONG".into(), change_percent: "+5.8%".into(), positive: true },
    ]
}

pub struct PositionsHandler {
    client: ApiClient,
    mode: AppMode,
}

impl PositionsHandler {
    pub fn new() -> Self {
        let config = AppConfig::load();
        Self {
            client: ApiClient::new(config.java_base_url),
            mode: config.mode,
        }
    }

    pub async fn get_positions(&self) -> Vec<Position> {
        if self.mode == AppMode::Mock {
            return mock_positions();
        }
        self.client
            .get::<Vec<Position>>("/positions")
            .await
            .unwrap_or_else(|_| mock_positions())
    }
}
