// ---
// Owner: Krinxy <dominic.bechtold@icloud.com>
// Contributors: Krinxy <dominic.bechtold@icloud.com>
// Last modified: 2026-09-26
// ---
use serde::{Deserialize, Serialize};

use crate::infra::api_client::ApiClient;
use crate::infra::config::{AppConfig, AppMode};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ServiceStatus {
    #[serde(rename = "up")]
    Up,
    #[serde(rename = "degraded")]
    Degraded,
    #[serde(rename = "down")]
    Down,
    #[serde(rename = "not_built")]
    NotBuilt,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ServiceHealthRow {
    pub name: String,
    pub deployment: String,
    pub uptime_percent: Option<String>,
    pub status: ServiceStatus,
    pub history_cells: Vec<ServiceStatus>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct MlopsSummary {
    pub active_strategy: String,
    pub llm_hierarchy: String,
    pub mode: String,
}

fn mock_rows() -> Vec<ServiceHealthRow> {
    vec![
        ServiceHealthRow {
            name: "api/java".into(),
            deployment: "always-on".into(),
            uptime_percent: Some("99.9%".into()),
            status: ServiceStatus::Up,
            history_cells: (0..28)
                .map(|index| if index == 8 { ServiceStatus::Degraded } else { ServiceStatus::Up })
                .collect(),
        },
        ServiceHealthRow {
            name: "api/python".into(),
            deployment: "always-on".into(),
            uptime_percent: Some("99.7%".into()),
            status: ServiceStatus::Up,
            history_cells: (0..28).map(|_| ServiceStatus::Up).collect(),
        },
        ServiceHealthRow {
            name: "api/cpp".into(),
            deployment: "planned: on-demand".into(),
            uptime_percent: None,
            status: ServiceStatus::NotBuilt,
            history_cells: (0..28).map(|_| ServiceStatus::NotBuilt).collect(),
        },
    ]
}

fn mock_summary() -> MlopsSummary {
    MlopsSummary {
        active_strategy: "cnn_v2".into(),
        llm_hierarchy: "jev \u{203a} anthropic".into(),
        mode: "mock \u{b7} dev".into(),
    }
}

pub struct MlopsHandler {
    client: ApiClient,
    mode: AppMode,
}

impl MlopsHandler {
    pub fn new() -> Self {
        let config = AppConfig::load();
        Self {
            client: ApiClient::new(config.java_base_url),
            mode: config.mode,
        }
    }

    pub async fn get_service_health_rows(&self) -> Vec<ServiceHealthRow> {
        if self.mode == AppMode::Mock {
            return mock_rows();
        }
        self.client
            .get::<Vec<ServiceHealthRow>>("/mlops/services")
            .await
            .unwrap_or_else(|_| mock_rows())
    }

    pub async fn get_mlops_summary(&self) -> MlopsSummary {
        if self.mode == AppMode::Mock {
            return mock_summary();
        }
        self.client
            .get::<MlopsSummary>("/mlops/summary")
            .await
            .unwrap_or_else(|_| mock_summary())
    }
}
