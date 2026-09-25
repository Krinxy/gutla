// ---
// Owner: Krinxy <dominic.bechtold@icloud.com>
// Contributors: Krinxy <dominic.bechtold@icloud.com>
// Last modified: 2026-09-26
// ---
use serde::{Deserialize, Serialize};

use crate::infra::api_client::ApiClient;
use crate::infra::config::{AppConfig, AppMode};

#[derive(Clone, Debug, Deserialize)]
struct HealthProbeResponse {
    #[allow(dead_code)]
    status: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct UptimeStatus {
    pub service_name: String,
    pub currently_up: bool,
    pub history_cells: Vec<bool>,
}

fn mock_history_cells() -> Vec<bool> {
    (0..20).map(|index| index != 4 && index != 12).collect()
}

pub struct UptimeHandler {
    java_client: ApiClient,
    python_client: ApiClient,
    mode: AppMode,
}

impl UptimeHandler {
    pub fn new() -> Self {
        let config = AppConfig::load();
        Self {
            java_client: ApiClient::new(config.java_base_url),
            python_client: ApiClient::new(config.python_base_url),
            mode: config.mode,
        }
    }

    fn client_for(&self, service_name: &str) -> &ApiClient {
        if service_name == "python" {
            &self.python_client
        } else {
            &self.java_client
        }
    }

    pub async fn get_service_uptime(&self, service_name: &str) -> UptimeStatus {
        if self.mode == AppMode::Mock {
            return UptimeStatus {
                service_name: service_name.to_string(),
                currently_up: true,
                history_cells: mock_history_cells(),
            };
        }
        let reachable = self.client_for(service_name).get::<HealthProbeResponse>("/health").await.is_ok();
        UptimeStatus {
            service_name: service_name.to_string(),
            currently_up: reachable,
            history_cells: mock_history_cells(),
        }
    }
}
