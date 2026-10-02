// ---
// Owner: Krinxy <dominic.bechtold@icloud.com>
// Contributors: Krinxy <dominic.bechtold@icloud.com>
// Last modified: 2026-10-02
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

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct AlgorithmPerformance {
    pub code: String,
    pub name: String,
    pub category: String,
    pub status: AlgorithmStatus,
    pub return_percent: f64,
    pub hit_rate_percent: f64,
    pub sharpe: f64,
    pub trades: u32,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum AssignmentScopeKind {
    #[serde(rename = "category")]
    Category,
    #[serde(rename = "manual")]
    Manual,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct AlgorithmWeight {
    pub code: String,
    pub weight: f64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct AlgorithmAssignment {
    pub scope_kind: AssignmentScopeKind,
    pub scope_label: String,
    pub symbols: Vec<String>,
    pub components: Vec<AlgorithmWeight>,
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

    fn mock_performance_row(code: &str, name: &str, category: &str, status: AlgorithmStatus, ret: f64, hit: f64, sharpe: f64, trades: u32) -> AlgorithmPerformance {
        AlgorithmPerformance {
            code: code.into(),
            name: name.into(),
            category: category.into(),
            status,
            return_percent: ret,
            hit_rate_percent: hit,
            sharpe,
            trades,
        }
    }

    fn mock_performance() -> Vec<AlgorithmPerformance> {
        vec![
            Self::mock_performance_row("CNN2", "cnn_v2", "CNN", AlgorithmStatus::Active, 18.4, 71.0, 1.8, 126),
            Self::mock_performance_row("JEV", "jev_signal_llm", "LLM", AlgorithmStatus::Active, 11.2, 64.0, 1.4, 88),
            Self::mock_performance_row("XGB", "feature_xgb", "Classical", AlgorithmStatus::Idle, 9.7, 68.0, 1.3, 97),
            Self::mock_performance_row("RLB", "rl_baseline", "Reinforcement", AlgorithmStatus::Idle, 4.1, 63.0, 1.2, 54),
            Self::mock_performance_row("VAE", "vae_experiment", "VAE", AlgorithmStatus::Failed, -3.6, 47.0, -0.2, 19),
        ]
    }

    fn mock_weight(code: &str, weight: f64) -> AlgorithmWeight {
        AlgorithmWeight { code: code.into(), weight }
    }

    fn mock_assignments() -> Vec<AlgorithmAssignment> {
        vec![
            AlgorithmAssignment {
                scope_kind: AssignmentScopeKind::Category,
                scope_label: "crypto".into(),
                symbols: Vec::new(),
                components: vec![Self::mock_weight("CNN2", 0.5), Self::mock_weight("XGB", 0.3), Self::mock_weight("JEV", 0.2)],
            },
            AlgorithmAssignment {
                scope_kind: AssignmentScopeKind::Category,
                scope_label: "stock".into(),
                symbols: Vec::new(),
                components: vec![Self::mock_weight("CNN2", 0.4), Self::mock_weight("XGB", 0.4), Self::mock_weight("JEV", 0.2)],
            },
            AlgorithmAssignment {
                scope_kind: AssignmentScopeKind::Category,
                scope_label: "etf".into(),
                symbols: Vec::new(),
                components: vec![Self::mock_weight("XGB", 0.7), Self::mock_weight("CNN2", 0.3)],
            },
            AlgorithmAssignment {
                scope_kind: AssignmentScopeKind::Category,
                scope_label: "forex".into(),
                symbols: Vec::new(),
                components: vec![Self::mock_weight("XGB", 1.0)],
            },
            AlgorithmAssignment {
                scope_kind: AssignmentScopeKind::Manual,
                scope_label: "Manual pick: high-beta alts".into(),
                symbols: vec!["SOL/USDT".into(), "AVAX/USDT".into()],
                components: vec![Self::mock_weight("RLB", 0.6), Self::mock_weight("JEV", 0.4)],
            },
        ]
    }

    pub async fn get_algorithm_performance(&self) -> Vec<AlgorithmPerformance> {
        if self.mode == AppMode::Mock {
            return Self::mock_performance();
        }
        self.client
            .get::<Vec<AlgorithmPerformance>>("/algorithms/performance")
            .await
            .unwrap_or_else(|_| Self::mock_performance())
    }

    pub async fn get_algorithm_assignments(&self) -> Vec<AlgorithmAssignment> {
        if self.mode == AppMode::Mock {
            return Self::mock_assignments();
        }
        self.client
            .get::<Vec<AlgorithmAssignment>>("/algorithms/assignments")
            .await
            .unwrap_or_else(|_| Self::mock_assignments())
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
