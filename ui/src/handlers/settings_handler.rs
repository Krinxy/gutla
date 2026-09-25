// ---
// Owner: Krinxy <dominic.bechtold@icloud.com>
// Contributors: Krinxy <dominic.bechtold@icloud.com>
// Last modified: 2026-09-26
// ---
use serde::{Deserialize, Serialize};

use crate::infra::api_client::ApiClient;
use crate::infra::config::{AppConfig, AppMode};

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct UserSettings {
    pub display_name: String,
    pub role: String,
    pub notifications_enabled: bool,
    pub broker: String,
    pub theme: String,
    pub environment: String,
    pub mode: String,
    pub llm_hierarchy: String,
}

fn mock_settings() -> UserSettings {
    UserSettings {
        display_name: "Dominic B.".into(),
        role: "Owner".into(),
        notifications_enabled: true,
        broker: "Binance".into(),
        theme: "dark".into(),
        environment: "dev".into(),
        mode: "mock".into(),
        llm_hierarchy: "jev \u{203a} anthropic".into(),
    }
}

pub struct SettingsHandler {
    client: ApiClient,
    mode: AppMode,
}

impl SettingsHandler {
    pub fn new() -> Self {
        let config = AppConfig::load();
        Self {
            client: ApiClient::new(config.java_base_url),
            mode: config.mode,
        }
    }

    pub async fn get_user_settings(&self) -> UserSettings {
        if self.mode == AppMode::Mock {
            return mock_settings();
        }
        self.client
            .get::<UserSettings>("/settings")
            .await
            .unwrap_or_else(|_| mock_settings())
    }
}
