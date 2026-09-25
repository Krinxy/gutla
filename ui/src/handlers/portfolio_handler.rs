// ---
// Owner: Krinxy <dominic.bechtold@icloud.com>
// Contributors: Krinxy <dominic.bechtold@icloud.com>
// Last modified: 2026-09-26
// ---
use serde::{Deserialize, Serialize};

use crate::infra::api_client::ApiClient;
use crate::infra::config::{AppConfig, AppMode};

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct DashboardSummary {
    pub portfolio_value: f64,
    pub change_percent: f64,
    pub volume_24h: f64,
    pub open_positions_count: u32,
    pub win_rate_percent: u32,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Holding {
    pub symbol: String,
    pub name: String,
    pub quantity: f64,
    pub avg_entry_price: f64,
    pub current_price: f64,
    pub market_value: f64,
    pub unrealized_pnl_percent: f64,
    pub allocation_percent: f64,
}

fn mock_dashboard_summary() -> DashboardSummary {
    DashboardSummary {
        portfolio_value: 28_353.45,
        change_percent: 0.35,
        volume_24h: 35_800_000.0,
        open_positions_count: 6,
        win_rate_percent: 63,
    }
}

fn mock_holdings() -> Vec<Holding> {
    vec![
        Holding {
            symbol: "BTC/USDT".into(),
            name: "Bitcoin".into(),
            quantity: 0.42,
            avg_entry_price: 24_120.0,
            current_price: 28_353.45,
            market_value: 11_908.45,
            unrealized_pnl_percent: 17.55,
            allocation_percent: 42.0,
        },
        Holding {
            symbol: "ETH/USDT".into(),
            name: "Ethereum".into(),
            quantity: 3.1,
            avg_entry_price: 1_950.0,
            current_price: 1_870.2,
            market_value: 5_797.62,
            unrealized_pnl_percent: -4.09,
            allocation_percent: 20.0,
        },
        Holding {
            symbol: "SOL/USDT".into(),
            name: "Solana".into(),
            quantity: 48.0,
            avg_entry_price: 88.4,
            current_price: 102.75,
            market_value: 4_932.0,
            unrealized_pnl_percent: 16.23,
            allocation_percent: 17.0,
        },
        Holding {
            symbol: "AAPL".into(),
            name: "Apple Inc.".into(),
            quantity: 20.0,
            avg_entry_price: 178.3,
            current_price: 191.4,
            market_value: 3_828.0,
            unrealized_pnl_percent: 7.35,
            allocation_percent: 14.0,
        },
        Holding {
            symbol: "SPY".into(),
            name: "SPDR S&P 500 ETF Trust".into(),
            quantity: 4.0,
            avg_entry_price: 452.1,
            current_price: 471.8,
            market_value: 1_887.2,
            unrealized_pnl_percent: 4.36,
            allocation_percent: 7.0,
        },
    ]
}

pub struct PortfolioHandler {
    client: ApiClient,
    mode: AppMode,
}

impl PortfolioHandler {
    pub fn new() -> Self {
        let config = AppConfig::load();
        Self {
            client: ApiClient::new(config.java_base_url),
            mode: config.mode,
        }
    }

    pub async fn get_dashboard_summary(&self) -> DashboardSummary {
        if self.mode == AppMode::Mock {
            return mock_dashboard_summary();
        }
        self.client
            .get::<DashboardSummary>("/dashboard/summary")
            .await
            .unwrap_or_else(|_| mock_dashboard_summary())
    }

    pub async fn get_holdings(&self) -> Vec<Holding> {
        if self.mode == AppMode::Mock {
            return mock_holdings();
        }
        self.client
            .get::<Vec<Holding>>("/portfolio/holdings")
            .await
            .unwrap_or_else(|_| mock_holdings())
    }
}
