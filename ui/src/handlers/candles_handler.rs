// ---
// Owner: Krinxy <dominic.bechtold@icloud.com>
// Contributors: Krinxy <dominic.bechtold@icloud.com>
// Last modified: 2026-09-26
// ---
use serde::Serialize;

use crate::infra::api_client::ApiClient;
use crate::infra::config::{AppConfig, AppMode};

#[derive(Clone, Debug, Serialize, serde::Deserialize)]
pub struct Candle {
    pub time: i64,
    pub open: f64,
    pub high: f64,
    pub low: f64,
    pub close: f64,
}

#[derive(Clone, Debug, Serialize, serde::Deserialize)]
pub struct VolumeBar {
    pub time: i64,
    pub value: f64,
    pub color: String,
}

#[derive(Clone, Debug, Serialize, serde::Deserialize)]
pub struct CandleSeries {
    pub candles: Vec<Candle>,
    pub volume: Vec<VolumeBar>,
}

struct SimpleRandom {
    state: u64,
}

impl SimpleRandom {
    fn new(seed: u64) -> Self {
        Self { state: seed | 1 }
    }

    fn next_unit(&mut self) -> f64 {
        self.state ^= self.state << 13;
        self.state ^= self.state >> 7;
        self.state ^= self.state << 17;
        (self.state >> 11) as f64 / ((1u64 << 53) as f64)
    }
}

fn build_mock_candle_series() -> CandleSeries {
    let start: i64 = 1_788_300_800;
    let day_in_seconds: i64 = 24 * 60 * 60;
    let mut price = 27_200.0_f64;
    let mut candles = Vec::with_capacity(60);
    let mut volume = Vec::with_capacity(60);
    let mut random = SimpleRandom::new(js_sys::Date::now() as u64);

    for index in 0..60_i64 {
        let drift = (index as f64 / 6.0).sin() * 120.0 + (random.next_unit() - 0.45) * 180.0;
        let open = price;
        let close = open + drift;
        let high = open.max(close) + random.next_unit() * 90.0;
        let low = open.min(close) - random.next_unit() * 90.0;
        price = close;
        let time = start + index * day_in_seconds;
        let positive = close >= open;
        candles.push(Candle { time, open, high, low, close });
        volume.push(VolumeBar {
            time,
            value: 400.0 + random.next_unit() * 600.0,
            color: if positive { "#123328".to_string() } else { "#3a1616".to_string() },
        });
    }

    CandleSeries { candles, volume }
}

pub struct CandlesHandler {
    client: ApiClient,
    mode: AppMode,
}

impl CandlesHandler {
    pub fn new() -> Self {
        let config = AppConfig::load();
        Self {
            client: ApiClient::new(config.java_base_url),
            mode: config.mode,
        }
    }

    pub async fn get_candles(&self, symbol: &str) -> CandleSeries {
        if self.mode == AppMode::Mock {
            return build_mock_candle_series();
        }
        self.client
            .get::<CandleSeries>(&format!("/markets/{symbol}/candles"))
            .await
            .unwrap_or_else(|_| build_mock_candle_series())
    }
}
