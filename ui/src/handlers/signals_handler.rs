// ---
// Owner: Krinxy <dominic.bechtold@icloud.com>
// Contributors: Krinxy <dominic.bechtold@icloud.com>
// Last modified: 2026-10-05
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

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct SignalVote {
    pub code: String,
    pub action: String,
    pub confidence: f64,
    pub weight: f64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct EnsembleSignal {
    pub time: String,
    pub symbol: String,
    pub votes: Vec<SignalVote>,
}

impl EnsembleSignal {
    pub fn combined_confidence(&self) -> f64 {
        self.votes.iter().map(|vote| vote.weight * vote.confidence).sum()
    }

    pub fn action_split(&self) -> Vec<(String, u32)> {
        let mut counts: Vec<(String, u32)> = Vec::new();
        for vote in &self.votes {
            match counts.iter_mut().find(|entry| entry.0 == vote.action) {
                Some(entry) => entry.1 += 1,
                None => counts.push((vote.action.clone(), 1)),
            }
        }
        counts
    }

    pub fn votes_disagree(&self) -> bool {
        self.action_split().len() > 1
    }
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

    pub const UNCERTAIN_THRESHOLD: f64 = 0.55;

    fn mock_vote(code: &str, action: &str, confidence: f64, weight: f64) -> SignalVote {
        SignalVote { code: code.into(), action: action.into(), confidence, weight }
    }

    fn mock_ensemble_signals() -> Vec<EnsembleSignal> {
        vec![
            EnsembleSignal {
                time: "2026-10-01T09:14:00Z".into(),
                symbol: "BTC/USDT".into(),
                votes: vec![
                    Self::mock_vote("CNN2", "BUY", 0.62, 0.5),
                    Self::mock_vote("XGB", "SELL", 0.41, 0.3),
                    Self::mock_vote("JEV", "BUY", 0.35, 0.2),
                ],
            },
            EnsembleSignal {
                time: "2026-10-01T07:02:00Z".into(),
                symbol: "ETH/USDT".into(),
                votes: vec![
                    Self::mock_vote("CNN2", "BUY", 0.81, 0.5),
                    Self::mock_vote("XGB", "BUY", 0.74, 0.3),
                    Self::mock_vote("JEV", "BUY", 0.70, 0.2),
                ],
            },
            EnsembleSignal {
                time: "2026-09-30T22:40:00Z".into(),
                symbol: "SOL/USDT".into(),
                votes: vec![Self::mock_vote("RLB", "BUY", 0.52, 0.6), Self::mock_vote("JEV", "BUY", 0.44, 0.4)],
            },
            EnsembleSignal {
                time: "2026-09-30T15:31:00Z".into(),
                symbol: "AAPL".into(),
                votes: vec![
                    Self::mock_vote("CNN2", "SELL", 0.58, 0.4),
                    Self::mock_vote("XGB", "BUY", 0.45, 0.4),
                    Self::mock_vote("JEV", "HOLD", 0.52, 0.2),
                ],
            },
            EnsembleSignal {
                time: "2026-09-30T11:08:00Z".into(),
                symbol: "SPY".into(),
                votes: vec![Self::mock_vote("XGB", "BUY", 0.77, 0.7), Self::mock_vote("CNN2", "BUY", 0.69, 0.3)],
            },
            EnsembleSignal {
                time: "2026-09-30T08:52:00Z".into(),
                symbol: "NVDA".into(),
                votes: vec![
                    Self::mock_vote("CNN2", "BUY", 0.45, 0.5),
                    Self::mock_vote("XGB", "SELL", 0.48, 0.3),
                    Self::mock_vote("JEV", "HOLD", 0.30, 0.2),
                ],
            },
            EnsembleSignal {
                time: "2026-09-29T21:17:00Z".into(),
                symbol: "EUR/USD".into(),
                votes: vec![Self::mock_vote("XGB", "BUY", 0.50, 0.7), Self::mock_vote("CNN2", "SELL", 0.40, 0.3)],
            },
            EnsembleSignal {
                time: "2026-09-29T16:03:00Z".into(),
                symbol: "AVAX/USDT".into(),
                votes: vec![Self::mock_vote("RLB", "BUY", 0.48, 0.6), Self::mock_vote("JEV", "SELL", 0.42, 0.4)],
            },
            EnsembleSignal {
                time: "2026-09-29T10:46:00Z".into(),
                symbol: "MSFT".into(),
                votes: vec![
                    Self::mock_vote("CNN2", "HOLD", 0.50, 0.5),
                    Self::mock_vote("XGB", "BUY", 0.47, 0.3),
                    Self::mock_vote("JEV", "SELL", 0.44, 0.2),
                ],
            },
        ]
    }

    pub async fn get_ensemble_signals(&self) -> Vec<EnsembleSignal> {
        if self.mode == AppMode::Mock {
            return Self::mock_ensemble_signals();
        }
        self.client
            .get::<Vec<EnsembleSignal>>("/algorithms/ensemble-signals")
            .await
            .unwrap_or_else(|_| Self::mock_ensemble_signals())
    }

    pub async fn get_uncertain_signals(&self) -> Vec<EnsembleSignal> {
        self.get_ensemble_signals()
            .await
            .into_iter()
            .filter(|signal| signal.combined_confidence() < Self::UNCERTAIN_THRESHOLD)
            .collect()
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
