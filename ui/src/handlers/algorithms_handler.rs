// ---
// Owner: Krinxy <dominic.bechtold@icloud.com>
// Contributors: Krinxy <dominic.bechtold@icloud.com>
// Last modified: 2026-10-05
// ---
use serde::{Deserialize, Serialize};

use crate::handlers::portfolio_handler::Holding;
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
    pub sortino: f64,
    pub profit_factor: f64,
    pub max_drawdown_percent: f64,
    pub avg_confidence_percent: f64,
    pub outlier_trades: u32,
    pub trades: u32,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum AssignmentScopeKind {
    #[serde(rename = "category")]
    Category,
    #[serde(rename = "manual")]
    Manual,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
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

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum MappingPreset {
    #[serde(rename = "base_rule")]
    BaseRule,
    #[serde(rename = "best_performer")]
    BestPerformer,
    #[serde(rename = "lowest_risk")]
    LowestRisk,
}

impl MappingPreset {
    pub const ALL: [MappingPreset; 3] = [MappingPreset::BaseRule, MappingPreset::BestPerformer, MappingPreset::LowestRisk];

    pub fn label(&self) -> &'static str {
        match self {
            MappingPreset::BaseRule => "base rule",
            MappingPreset::BestPerformer => "best performer",
            MappingPreset::LowestRisk => "lowest risk",
        }
    }
}

#[derive(Clone, Debug)]
pub struct RankedAlgorithm {
    pub performance: AlgorithmPerformance,
    pub managed_value: f64,
}

impl RankedAlgorithm {
    pub fn pnl_usd(&self) -> f64 {
        self.managed_value * self.performance.return_percent / 100.0
    }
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
            status: AlgorithmStatus::Active,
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
    match name {
        "jev_signal_llm" => AlgorithmDetail {
            name: name.to_string(),
            category: "LLM".into(),
            status: AlgorithmStatus::Active,
            metrics: vec![
                ("return".into(), "+11.2%".into()),
                ("sharpe".into(), "1.4".into()),
                ("sortino".into(), "1.7".into()),
                ("profit factor".into(), "1.6x".into()),
                ("max drawdown".into(), "-18.2%".into()),
                ("win rate".into(), "64%".into()),
                ("avg confidence".into(), "69%".into()),
                ("outlier trades".into(), "5 / 88".into()),
            ],
            manifest_path: "ml/config/algorithms/jev_signal_llm.json".into(),
            registry_call: "Registry.instance().algorithm(\"jev\")".into(),
            description: vec![
                "Reads the TypeSafe AI jev model's view of recent news/sentiment against each candidate symbol and turns it into a Buy / Sell / Neutral vote with a confidence score, weighted alongside the classical/CNN components in an ensemble assignment.".into(),
                "11.2% return at a 1.4 Sharpe is behind cnn_v2 but still credible; the 18.2% max drawdown and 5 outlier trades out of 88 are both higher than cnn_v2's, consistent with an LLM-driven signal being noisier around fast-moving news than a pattern model trained on price history alone.".into(),
            ],
            score_history: vec![6.0, 8.0, 7.0, 12.0, 10.0, 16.0, 13.0, 19.0, 16.0, 22.0],
            baseline_history: vec![5.0, 6.0, 6.0, 8.0, 7.0, 9.0, 8.0, 10.0, 9.0, 11.0],
        },
        "feature_xgb" => AlgorithmDetail {
            name: name.to_string(),
            category: "Classical".into(),
            status: AlgorithmStatus::Active,
            metrics: vec![
                ("return".into(), "+9.7%".into()),
                ("sharpe".into(), "1.3".into()),
                ("sortino".into(), "1.5".into()),
                ("profit factor".into(), "1.5x".into()),
                ("max drawdown".into(), "-16.8%".into()),
                ("win rate".into(), "68%".into()),
                ("avg confidence".into(), "72%".into()),
                ("outlier trades".into(), "2 / 97".into()),
            ],
            manifest_path: "ml/config/algorithms/feature_xgb.json".into(),
            registry_call: "Registry.instance().algorithm(\"xgb\")".into(),
            description: vec![
                "Gradient-boosted trees over hand-built technical/volume features (RSI, MACD, realized vol, order-flow imbalance). No deep learning, which is also why it is the cheapest component to run and the one the CNN/LLM legs fall back to on low confidence.".into(),
                "The lowest outlier count of the active lineup (2 of 97 trades) and a tight 16.8% drawdown reflect that feature-based stability; return is capped below cnn_v2's because it cannot pick up the finer multi-timeframe candle patterns the CNN does. It is the workhorse of the ensemble rather than a fallback: the sole algorithm for forex and 70% of the ETF weight, see Algo mapping.".into(),
            ],
            score_history: vec![7.0, 9.0, 8.0, 11.0, 10.0, 13.0, 12.0, 15.0, 14.0, 17.0],
            baseline_history: vec![6.0, 7.0, 6.0, 8.0, 7.0, 9.0, 8.0, 10.0, 9.0, 11.0],
        },
        "rl_baseline" => AlgorithmDetail {
            name: name.to_string(),
            category: "Reinforcement".into(),
            status: AlgorithmStatus::Idle,
            metrics: vec![
                ("return".into(), "+4.1%".into()),
                ("sharpe".into(), "1.2".into()),
                ("sortino".into(), "1.0".into()),
                ("profit factor".into(), "1.2x".into()),
                ("max drawdown".into(), "-27.5%".into()),
                ("win rate".into(), "63%".into()),
                ("avg confidence".into(), "58%".into()),
                ("outlier trades".into(), "9 / 54".into()),
            ],
            manifest_path: "ml/config/algorithms/rl_baseline.json".into(),
            registry_call: "Registry.instance().algorithm(\"rl\")".into(),
            description: vec![
                "A policy-gradient agent trained against a simulated order book, rewarded on realized P&L net of estimated slippage. Only ever assigned to a manual high-beta-alts scope (see Algo mapping), never a full category, because of its volatility.".into(),
                "Flagged elevated risk: a 27.5% max drawdown and 9 outlier trades out of 54 are both well past the other active/idle algos, and the 1.0 Sortino shows that volatility is concentrated on the downside, not just noisy both ways. Return is positive but thin compensation for that drawdown.".into(),
            ],
            score_history: vec![12.0, 8.0, 14.0, 6.0, 16.0, 9.0, 18.0, 7.0, 15.0, 10.0],
            baseline_history: vec![8.0, 8.0, 9.0, 8.0, 9.0, 9.0, 10.0, 9.0, 10.0, 10.0],
        },
        "vae_experiment" => AlgorithmDetail {
            name: name.to_string(),
            category: "VAE".into(),
            status: AlgorithmStatus::Failed,
            metrics: vec![
                ("return".into(), "-3.6%".into()),
                ("sharpe".into(), "-0.2".into()),
                ("sortino".into(), "-0.3".into()),
                ("profit factor".into(), "0.7x".into()),
                ("max drawdown".into(), "-31.4%".into()),
                ("win rate".into(), "47%".into()),
                ("avg confidence".into(), "41%".into()),
                ("outlier trades".into(), "11 / 19".into()),
            ],
            manifest_path: "ml/config/algorithms/vae_experiment.json".into(),
            registry_call: "Registry.instance().algorithm(\"vae\")".into(),
            description: vec![
                "An experimental variational autoencoder trained to reconstruct normal price/volume regimes and flag anomalies as a secondary signal. Still a research run, never promoted into any live assignment.".into(),
                "Failed status: a sub-1 profit factor (0.7x) means it lost more than it made, and 11 outlier trades out of only 19 total is more than half the run misbehaving \u{2014} the 31.4% drawdown and -0.2 Sharpe confirm this is net-negative, not just underperforming. Kept here as a record of what did not work, not a candidate for re-enabling as-is.".into(),
            ],
            score_history: vec![5.0, 4.0, 6.0, 3.0, 5.0, 2.0, 4.0, 1.0, 3.0, 2.0],
            baseline_history: vec![8.0, 8.0, 9.0, 8.0, 9.0, 9.0, 10.0, 9.0, 10.0, 10.0],
        },
        _ => AlgorithmDetail {
            name: name.to_string(),
            category: "CNN".into(),
            status: AlgorithmStatus::Active,
            metrics: vec![
                ("return".into(), "+18.4%".into()),
                ("sharpe".into(), "1.8".into()),
                ("sortino".into(), "2.3".into()),
                ("profit factor".into(), "2.1x".into()),
                ("max drawdown".into(), "-14.5%".into()),
                ("win rate".into(), "71%".into()),
                ("avg confidence".into(), "78%".into()),
                ("outlier trades".into(), "3 / 126".into()),
            ],
            manifest_path: "ml/config/algorithms/cnn_v2.json".into(),
            registry_call: "Registry.instance().algorithm(\"cnn\")".into(),
            description: vec![
                "Convolutional pattern classifier over multi-timeframe OHLCV windows, trained on 1D/4H/15m stacked candles. Outputs a Buy / Sell / Neutral signal per asset with a confidence score.".into(),
                "Retrained weekly against the latest 1Y window; validated against a held-out 3M slice before promotion. Falls back to feature_xgb when confidence drops below 0.55.".into(),
                "Best risk-adjusted performer of the lineup: highest Sharpe (1.8) and Sortino (2.3), lowest drawdown (14.5%) and lowest outlier rate (3 of 126 trades) among the active algos \u{2014} the reason it carries the largest single-algo weight in crypto and ties feature_xgb in stock, though feature_xgb takes the larger share in ETF and carries forex alone (see Algo mapping).".into(),
            ],
            score_history: vec![10.0, 15.0, 12.0, 30.0, 25.0, 42.0, 35.0, 55.0, 50.0, 40.0],
            baseline_history: vec![8.0, 9.0, 7.0, 11.0, 9.0, 14.0, 12.0, 16.0, 14.0, 18.0],
        },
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

    fn mock_performance_row(
        code: &str,
        name: &str,
        category: &str,
        status: AlgorithmStatus,
        ret: f64,
        hit: f64,
        sharpe: f64,
        sortino: f64,
        profit_factor: f64,
        max_drawdown_percent: f64,
        avg_confidence_percent: f64,
        outlier_trades: u32,
        trades: u32,
    ) -> AlgorithmPerformance {
        AlgorithmPerformance {
            code: code.into(),
            name: name.into(),
            category: category.into(),
            status,
            return_percent: ret,
            hit_rate_percent: hit,
            sharpe,
            sortino,
            profit_factor,
            max_drawdown_percent,
            avg_confidence_percent,
            outlier_trades,
            trades,
        }
    }

    fn mock_performance() -> Vec<AlgorithmPerformance> {
        vec![
            Self::mock_performance_row("CNN2", "cnn_v2", "CNN", AlgorithmStatus::Active, 18.4, 71.0, 1.8, 2.3, 2.1, 14.5, 78.0, 3, 126),
            Self::mock_performance_row("JEV", "jev_signal_llm", "LLM", AlgorithmStatus::Active, 11.2, 64.0, 1.4, 1.7, 1.6, 18.2, 69.0, 5, 88),
            Self::mock_performance_row("XGB", "feature_xgb", "Classical", AlgorithmStatus::Active, 9.7, 68.0, 1.3, 1.5, 1.5, 16.8, 72.0, 2, 97),
            Self::mock_performance_row("RLB", "rl_baseline", "Reinforcement", AlgorithmStatus::Idle, 4.1, 63.0, 1.2, 1.0, 1.2, 27.5, 58.0, 9, 54),
            Self::mock_performance_row("VAE", "vae_experiment", "VAE", AlgorithmStatus::Failed, -3.6, 47.0, -0.2, -0.3, 0.7, 31.4, 41.0, 11, 19),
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

    pub fn is_elevated_risk(row: &AlgorithmPerformance) -> bool {
        row.max_drawdown_percent > 25.0 || row.sharpe < 0.5
    }

    pub fn category_assignments(assignments: Vec<AlgorithmAssignment>) -> Vec<AlgorithmAssignment> {
        assignments.into_iter().filter(|assignment| assignment.scope_kind == AssignmentScopeKind::Category).collect()
    }

    fn single_component_by(components: &[AlgorithmWeight], performance: &[AlgorithmPerformance], highest: bool, metric: impl Fn(&AlgorithmPerformance) -> f64) -> Vec<AlgorithmWeight> {
        let best_code = components
            .iter()
            .filter_map(|component| performance.iter().find(|row| row.code == component.code).map(|row| (component.code.clone(), metric(row))))
            .fold(None::<(String, f64)>, |best, (code, value)| match &best {
                Some((_, best_value)) if (highest && value <= *best_value) || (!highest && value >= *best_value) => best,
                _ => Some((code, value)),
            })
            .map(|(code, _)| code);
        match best_code {
            Some(code) => vec![AlgorithmWeight { code, weight: 1.0 }],
            None => components.to_vec(),
        }
    }

    pub fn components_for_preset(assignment: &AlgorithmAssignment, preset: MappingPreset, performance: &[AlgorithmPerformance]) -> Vec<AlgorithmWeight> {
        match preset {
            MappingPreset::BaseRule => assignment.components.clone(),
            MappingPreset::BestPerformer => Self::single_component_by(&assignment.components, performance, true, |row| row.return_percent),
            MappingPreset::LowestRisk => Self::single_component_by(&assignment.components, performance, false, |row| row.max_drawdown_percent),
        }
    }

    pub fn ensemble_return_percent(components: &[AlgorithmWeight], performance: &[AlgorithmPerformance]) -> f64 {
        components
            .iter()
            .filter_map(|component| performance.iter().find(|row| row.code == component.code).map(|row| row.return_percent * component.weight))
            .sum()
    }

    pub fn with_managed_value(performance: Vec<AlgorithmPerformance>, holdings: &[Holding]) -> Vec<RankedAlgorithm> {
        let mut managed: std::collections::HashMap<String, f64> = std::collections::HashMap::new();
        for holding in holdings {
            let components: Vec<&str> = holding.algo_code.split('+').collect();
            let share = holding.market_value / components.len().max(1) as f64;
            for code in components {
                *managed.entry(code.to_string()).or_insert(0.0) += share;
            }
        }
        performance
            .into_iter()
            .map(|row| {
                let managed_value = managed.get(&row.code).copied().unwrap_or(0.0);
                RankedAlgorithm { performance: row, managed_value }
            })
            .collect()
    }

    pub fn rank_by_managed_value(performance: Vec<AlgorithmPerformance>, holdings: &[Holding]) -> Vec<RankedAlgorithm> {
        let mut ranked = Self::with_managed_value(performance, holdings);
        ranked.sort_by(|left, right| right.performance.return_percent.partial_cmp(&left.performance.return_percent).unwrap_or(std::cmp::Ordering::Equal));
        ranked.truncate(5);
        ranked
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
