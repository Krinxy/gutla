// ---
// Owner: Krinxy <dominic.bechtold@icloud.com>
// Contributors: Krinxy <dominic.bechtold@icloud.com>
// Last modified: 2026-09-26
// ---
use serde::{Deserialize, Serialize};

use crate::infra::api_client::ApiClient;
use crate::infra::config::{AppConfig, AppMode};
use crate::infra::mapper_registry::MapperRegistry;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct MarketTicker {
    pub symbol: String,
    pub name: String,
    pub price: String,
    pub change_percent: String,
    pub positive: bool,
    pub volume_24h: String,
    pub high_24h: String,
    pub low_24h: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct MarketInstrument {
    pub symbol: String,
    pub name: String,
    pub category: String,
    pub exchange: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct MarketSearchResult {
    pub results: Vec<MarketInstrument>,
    pub categories: Vec<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct MarketMover {
    pub symbol: String,
    pub name: String,
    pub change_percent: f64,
    pub positive: bool,
}

fn mock_ticker() -> MarketTicker {
    MarketTicker {
        symbol: "BTC/USDT".into(),
        name: "Bitcoin".into(),
        price: "28,353.45".into(),
        change_percent: "+0.35%".into(),
        positive: true,
        volume_24h: "$35.8M".into(),
        high_24h: "28,540.10".into(),
        low_24h: "28,041.20".into(),
    }
}

fn mock_instruments() -> Vec<MarketInstrument> {
    let raw = [
        ("BTC/USDT", "Bitcoin", "crypto", "binance"),
        ("ETH/USDT", "Ethereum", "crypto", "binance"),
        ("SOL/USDT", "Solana", "crypto", "binance"),
        ("BNB/USDT", "BNB", "crypto", "binance"),
        ("XRP/USDT", "XRP", "crypto", "binance"),
        ("SPY", "SPDR S&P 500 ETF Trust", "etf", "nyse-arca"),
        ("QQQ", "Invesco QQQ Trust", "etf", "nasdaq"),
        ("GLD", "SPDR Gold Shares", "etf", "nyse-arca"),
        ("AAPL", "Apple Inc.", "stock", "nasdaq"),
        ("MSFT", "Microsoft Corp.", "stock", "nasdaq"),
        ("NVDA", "NVIDIA Corp.", "stock", "nasdaq"),
        ("TSLA", "Tesla Inc.", "stock", "nasdaq"),
        ("EUR/USD", "Euro / US Dollar", "forex", "oanda"),
        ("GBP/USD", "British Pound / US Dollar", "forex", "oanda"),
    ];
    raw.iter()
        .map(|(symbol, name, category, exchange)| MarketInstrument {
            symbol: symbol.to_string(),
            name: name.to_string(),
            category: category.to_string(),
            exchange: exchange.to_string(),
        })
        .collect()
}

fn mock_categories() -> Vec<String> {
    vec!["crypto".into(), "etf".into(), "stock".into(), "forex".into()]
}

fn search_mock_instruments(query: Option<&str>, category: Option<&str>) -> MarketSearchResult {
    let lower_query = query.map(|value| value.to_lowercase());
    let results = mock_instruments()
        .into_iter()
        .filter(|instrument| {
            let matches_query = lower_query.as_ref().map_or(true, |needle| {
                instrument.symbol.to_lowercase().contains(needle) || instrument.name.to_lowercase().contains(needle)
            });
            let matches_category = category.map_or(true, |value| instrument.category == value);
            matches_query && matches_category
        })
        .collect();
    MarketSearchResult {
        results,
        categories: mock_categories(),
    }
}

fn map_json_market_search(payload: &serde_json::Value) -> Option<MarketSearchResult> {
    serde_json::from_value(payload.clone()).ok()
}

fn fallback_market_search(_payload: &serde_json::Value) -> Option<MarketSearchResult> {
    None
}

fn mock_top_performers() -> Vec<MarketMover> {
    vec![
        MarketMover { symbol: "SOL/USDT".into(), name: "Solana".into(), change_percent: 8.42, positive: true },
        MarketMover { symbol: "BTC/USDT".into(), name: "Bitcoin".into(), change_percent: 5.9, positive: true },
        MarketMover { symbol: "NVDA".into(), name: "NVIDIA Corp.".into(), change_percent: 4.15, positive: true },
        MarketMover { symbol: "GLD".into(), name: "SPDR Gold Shares".into(), change_percent: 2.3, positive: true },
        MarketMover { symbol: "ETH/USDT".into(), name: "Ethereum".into(), change_percent: -1.85, positive: false },
    ]
}

pub struct MarketsHandler {
    client: ApiClient,
    mode: AppMode,
}

impl MarketsHandler {
    pub fn new() -> Self {
        let config = AppConfig::load();
        Self {
            client: ApiClient::new(config.java_base_url),
            mode: config.mode,
        }
    }

    fn market_search_mapper(&self) -> MapperRegistry<MarketSearchResult> {
        let mut registry = MapperRegistry::new(fallback_market_search);
        registry.register("json", map_json_market_search);
        registry
    }

    pub async fn get_market_ticker(&self, symbol: &str) -> MarketTicker {
        if self.mode == AppMode::Mock {
            return mock_ticker();
        }
        self.client
            .get::<MarketTicker>(&format!("/markets/{symbol}/ticker"))
            .await
            .unwrap_or_else(|_| mock_ticker())
    }

    pub async fn search_market_instruments(&self, query: Option<&str>, category: Option<&str>) -> MarketSearchResult {
        if self.mode == AppMode::Mock {
            return search_mock_instruments(query, category);
        }
        let mut params = Vec::new();
        if let Some(value) = query.filter(|value| !value.is_empty()) {
            params.push(format!("q={value}"));
        }
        if let Some(value) = category {
            params.push(format!("category={value}"));
        }
        let path = if params.is_empty() {
            "/markets/search".to_string()
        } else {
            format!("/markets/search?{}", params.join("&"))
        };
        match self.client.get_raw(&path).await {
            Ok(payload) => self
                .market_search_mapper()
                .map("json", &payload)
                .unwrap_or_else(|| search_mock_instruments(query, category)),
            Err(_) => search_mock_instruments(query, category),
        }
    }

    pub async fn get_top_performers(&self) -> Vec<MarketMover> {
        if self.mode == AppMode::Mock {
            return mock_top_performers();
        }
        self.client
            .get::<Vec<MarketMover>>("/markets/top-performers")
            .await
            .unwrap_or_else(|_| mock_top_performers())
    }
}
