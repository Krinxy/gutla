// ---
// Owner: Krinxy <dominic.bechtold@icloud.com>
// Contributors: Krinxy <dominic.bechtold@icloud.com>
// Last modified: 2026-09-26
// ---
use serde::{Deserialize, Serialize};

use crate::infra::api_client::ApiClient;
use crate::infra::config::{AppConfig, AppMode};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum AlgorithmStatus {
    #[serde(rename = "active")]
    Active,
    #[serde(rename = "idle")]
    Idle,
    #[serde(rename = "failed")]
    Failed,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct AlgorithmSummary {
    pub name: String,
    pub category: String,
    pub status: AlgorithmStatus,
    pub metrics: Vec<(String, String)>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct AlgorithmDetail {
    pub name: String,
    pub category: String,
    pub status: AlgorithmStatus,
    pub metrics: Vec<(String, String)>,
    pub manifest_path: String,
    pub registry_call: String,
    pub description: Vec<String>,
    pub score_history: Vec<f64>,
    pub baseline_history: Vec<f64>,
}

fn mock_summaries() -> Vec<AlgorithmSummary> {
    vec![
        AlgorithmSummary {
            name: "cnn_v2".into(),
            category: "CNN".into(),
            status: AlgorithmStatus::Active,
            metrics: vec![("accuracy".into(), "71%".into()), ("sharpe".into(), "1.8".into())],
        },
        AlgorithmSummary {
            name: "rl_baseline".into(),
            category: "Reinforcement".into(),
            status: AlgorithmStatus::Idle,
            metrics: vec![("win rate".into(), "63%".into()), ("sharpe".into(), "1.2".into())],
        },
        AlgorithmSummary {
            name: "vae_experiment".into(),
            category: "VAE".into(),
            status: AlgorithmStatus::Failed,
            metrics: vec![],
        },
        AlgorithmSummary {
            name: "feature_xgb".into(),
            category: "Classical".into(),
            status: AlgorithmStatus::Idle,
            metrics: vec![("accuracy".into(), "68%".into())],
        },
        AlgorithmSummary {
            name: "jev_signal_llm".into(),
            category: "LLM".into(),
            status: AlgorithmStatus::Active,
            metrics: vec![("avg latency".into(), "0.4s".into())],
        },
    ]
}

fn mock_detail(name: &str) -> AlgorithmDetail {
    AlgorithmDetail {
        name: name.to_string(),
        category: "CNN".into(),
        status: AlgorithmStatus::Active,
        metrics: vec![("accuracy".into(), "71%".into()), ("sharpe".into(), "1.8".into())],
        manifest_path: "ml/config/algorithms/cnn_v2.json".into(),
        registry_call: "Registry.instance().algorithm(\"cnn\")".into(),
        description: vec![
            "Convolutional pattern classifier over multi-timeframe OHLCV windows, trained on 1D/4H/15m stacked candles. Outputs a Buy / Sell / Neutral signal per asset with a confidence score.".into(),
            "Retrained weekly against the latest 1Y window; validated against a held-out 3M slice before promotion. Falls back to feature_xgb when confidence drops below 0.55.".into(),
        ],
        score_history: vec![10.0, 15.0, 12.0, 30.0, 25.0, 42.0, 35.0, 55.0, 50.0, 40.0],
        baseline_history: vec![8.0, 9.0, 7.0, 11.0, 9.0, 14.0, 12.0, 16.0, 14.0, 18.0],
    }
}

pub struct AlgorithmsHandler {
    client: ApiClient,
    mode: AppMode,
}

impl AlgorithmsHandler {
    pub fn new() -> Self {
        let config = AppConfig::load();
        Self {
            client: ApiClient::new(config.java_base_url),
            mode: config.mode,
        }
    }

    pub async fn get_algorithm_summaries(&self) -> Vec<AlgorithmSummary> {
        if self.mode == AppMode::Mock {
            return mock_summaries();
        }
        self.client
            .get::<Vec<AlgorithmSummary>>("/algorithms")
            .await
            .unwrap_or_else(|_| mock_summaries())
    }

    pub async fn get_algorithm_detail(&self, name: &str) -> AlgorithmDetail {
        if self.mode == AppMode::Mock {
            return mock_detail(name);
        }
        self.client
            .get::<AlgorithmDetail>(&format!("/algorithms/{name}"))
            .await
            .unwrap_or_else(|_| mock_detail(name))
    }
}
