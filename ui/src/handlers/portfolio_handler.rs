// ---
// Owner: Krinxy <dominic.bechtold@icloud.com>
// Contributors: Krinxy <dominic.bechtold@icloud.com>
// Last modified: 2026-10-05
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
    pub category: String,
    pub algo_code: String,
    pub quantity: f64,
    pub avg_entry_price: f64,
    pub current_price: f64,
    pub market_value: f64,
    pub unrealized_pnl_percent: f64,
    pub day_change_percent: f64,
    pub allocation_percent: f64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ValuePoint {
    pub label: String,
    pub value: f64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ValueMoveAttribution {
    pub label: String,
    pub deposit_usd: f64,
    pub trade_pnl_usd: f64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct AllocationSlice {
    pub category: String,
    pub label: String,
    pub value: f64,
    pub percent: f64,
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

    pub fn category_label(category: &str) -> String {
        match category {
            "etf" => "ETF".to_string(),
            "crypto" => "Crypto".to_string(),
            "stock" => "Stock".to_string(),
            "forex" => "Forex".to_string(),
            other => other.to_string(),
        }
    }

    fn mock_holding(
        symbol: &str,
        name: &str,
        category: &str,
        algo_code: &str,
        quantity: f64,
        avg_entry_price: f64,
        current_price: f64,
        day_change_percent: f64,
    ) -> Holding {
        Holding {
            symbol: symbol.into(),
            name: name.into(),
            category: category.into(),
            algo_code: algo_code.into(),
            quantity,
            avg_entry_price,
            current_price,
            market_value: quantity * current_price,
            unrealized_pnl_percent: (current_price / avg_entry_price - 1.0) * 100.0,
            day_change_percent,
            allocation_percent: 0.0,
        }
    }

    fn mock_holdings() -> Vec<Holding> {
        let mut holdings = vec![
            Self::mock_holding("BTC/USDT", "Bitcoin", "crypto", "CNN2+XGB+JEV", 0.42, 24_120.0, 28_353.45, 0.35),
            Self::mock_holding("ETH/USDT", "Ethereum", "crypto", "CNN2+XGB+JEV", 3.1, 1_950.0, 1_870.2, -1.85),
            Self::mock_holding("SOL/USDT", "Solana", "crypto", "RLB+JEV", 48.0, 88.4, 102.75, 2.4),
            Self::mock_holding("AAPL", "Apple Inc.", "stock", "CNN2+XGB+JEV", 20.0, 178.3, 191.4, 0.6),
            Self::mock_holding("SPY", "SPDR S&P 500 ETF Trust", "etf", "XGB+CNN2", 4.0, 452.1, 471.8, 0.2),
        ];
        let total: f64 = holdings.iter().map(|holding| holding.market_value).sum();
        for holding in holdings.iter_mut() {
            holding.allocation_percent = holding.market_value / total * 100.0;
        }
        holdings
    }

    fn mock_dashboard_summary() -> DashboardSummary {
        let total: f64 = Self::mock_holdings().iter().map(|holding| holding.market_value).sum();
        DashboardSummary {
            portfolio_value: total,
            change_percent: 0.35,
            volume_24h: 35_800_000.0,
            open_positions_count: 6,
            win_rate_percent: 63,
        }
    }

    fn mock_value_history() -> Vec<ValuePoint> {
        let total: f64 = Self::mock_holdings().iter().map(|holding| holding.market_value).sum();
        let labels = ["Nov", "Dec", "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct"];
        let factors = [0.62, 0.66, 0.64, 0.71, 0.75, 0.72, 0.80, 0.86, 0.83, 0.92, 0.97, 1.0];
        labels
            .iter()
            .zip(factors.iter())
            .map(|(label, factor)| ValuePoint { label: label.to_string(), value: total * factor })
            .collect()
    }

    fn mock_value_attribution() -> Vec<ValueMoveAttribution> {
        let total: f64 = Self::mock_holdings().iter().map(|holding| holding.market_value).sum();
        let rows: [(&str, f64, f64); 12] = [
            ("Nov", 0.62, 0.0),
            ("Dec", 0.02, 0.02),
            ("Jan", 0.0, -0.02),
            ("Feb", 0.03, 0.04),
            ("Mar", 0.0, 0.04),
            ("Apr", 0.0, -0.03),
            ("May", 0.05, 0.03),
            ("Jun", 0.0, 0.06),
            ("Jul", 0.0, -0.03),
            ("Aug", 0.04, 0.05),
            ("Sep", 0.0, 0.05),
            ("Oct", 0.0, 0.03),
        ];
        rows.into_iter()
            .map(|(label, deposit_factor, trade_pnl_factor)| ValueMoveAttribution {
                label: label.to_string(),
                deposit_usd: total * deposit_factor,
                trade_pnl_usd: total * trade_pnl_factor,
            })
            .collect()
    }

    pub fn allocation_from_holdings(holdings: &[Holding]) -> Vec<AllocationSlice> {
        let total: f64 = holdings.iter().map(|holding| holding.market_value).sum();
        let mut slices: Vec<AllocationSlice> = Vec::new();
        for holding in holdings {
            match slices.iter_mut().find(|slice| slice.category == holding.category) {
                Some(slice) => slice.value += holding.market_value,
                None => slices.push(AllocationSlice {
                    category: holding.category.clone(),
                    label: Self::category_label(&holding.category),
                    value: holding.market_value,
                    percent: 0.0,
                }),
            }
        }
        for slice in slices.iter_mut() {
            slice.percent = if total > 0.0 { slice.value / total * 100.0 } else { 0.0 };
        }
        slices.sort_by(|left, right| right.value.partial_cmp(&left.value).unwrap_or(std::cmp::Ordering::Equal));
        slices
    }

    pub fn top_holdings_in_category(category: &str, holdings: &[Holding]) -> Vec<Holding> {
        let mut matches: Vec<Holding> = holdings.iter().filter(|holding| holding.category == category).cloned().collect();
        matches.sort_by(|left, right| right.unrealized_pnl_percent.partial_cmp(&left.unrealized_pnl_percent).unwrap_or(std::cmp::Ordering::Equal));
        matches.truncate(3);
        matches
    }

    pub async fn get_dashboard_summary(&self) -> DashboardSummary {
        if self.mode == AppMode::Mock {
            return Self::mock_dashboard_summary();
        }
        self.client
            .get::<DashboardSummary>("/dashboard/summary")
            .await
            .unwrap_or_else(|_| Self::mock_dashboard_summary())
    }

    pub async fn get_holdings(&self) -> Vec<Holding> {
        if self.mode == AppMode::Mock {
            return Self::mock_holdings();
        }
        self.client
            .get::<Vec<Holding>>("/portfolio/holdings")
            .await
            .unwrap_or_else(|_| Self::mock_holdings())
    }

    pub async fn get_value_history(&self) -> Vec<ValuePoint> {
        if self.mode == AppMode::Mock {
            return Self::mock_value_history();
        }
        self.client
            .get::<Vec<ValuePoint>>("/portfolio/history")
            .await
            .unwrap_or_else(|_| Self::mock_value_history())
    }

    pub async fn get_allocation(&self) -> Vec<AllocationSlice> {
        let holdings = self.get_holdings().await;
        Self::allocation_from_holdings(&holdings)
    }

    pub async fn get_value_attribution(&self) -> Vec<ValueMoveAttribution> {
        if self.mode == AppMode::Mock {
            return Self::mock_value_attribution();
        }
        self.client
            .get::<Vec<ValueMoveAttribution>>("/portfolio/value-attribution")
            .await
            .unwrap_or_else(|_| Self::mock_value_attribution())
    }
}
