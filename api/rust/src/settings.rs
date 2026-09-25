use std::env;
use std::fs;
use std::path::PathBuf;

use serde::Deserialize;
use serde_yaml::Value;

#[derive(Deserialize, Default)]
struct DepartmentConfig {
    service_name: Option<String>,
    api_prefix: Option<String>,
    api_version: Option<String>,
    host: Option<String>,
    port: Option<u16>,
}

pub struct Settings {
    #[allow(dead_code)]
    pub repo_root: PathBuf,
    pub service_name: String,
    pub api_prefix: String,
    pub api_version: String,
    pub host: String,
    pub port: u16,
    pub environment: String,
    pub mode: String,
}

impl Settings {
    pub fn load() -> Self {
        let repo_root = Self::resolve_repo_root();
        let department_config = Self::load_department_config(&repo_root);
        let root_config = Self::load_root_config(&repo_root);

        Settings {
            repo_root,
            service_name: department_config
                .service_name
                .unwrap_or_else(|| "gutla-api-rust".to_string()),
            api_prefix: department_config.api_prefix.unwrap_or_else(|| "/rust/api".to_string()),
            api_version: department_config.api_version.unwrap_or_else(|| "v1".to_string()),
            host: department_config.host.unwrap_or_else(|| "0.0.0.0".to_string()),
            port: department_config.port.unwrap_or(8092),
            environment: root_config
                .get("environment")
                .and_then(Value::as_str)
                .unwrap_or("dev")
                .to_string(),
            mode: root_config.get("mode").and_then(Value::as_str).unwrap_or("mock").to_string(),
        }
    }

    fn resolve_repo_root() -> PathBuf {
        if let Ok(app_root) = env::var("GUTLA_APP_ROOT") {
            return PathBuf::from(app_root);
        }
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
    }

    fn load_department_config(repo_root: &PathBuf) -> DepartmentConfig {
        let path = repo_root.join("api/rust/config/config.yaml");
        Self::read_yaml(&path).unwrap_or_default()
    }

    fn load_root_config(repo_root: &PathBuf) -> Value {
        let path = repo_root.join("config/config.yaml");
        Self::read_yaml(&path).unwrap_or(Value::Null)
    }

    fn read_yaml<T: for<'de> Deserialize<'de>>(path: &PathBuf) -> Option<T> {
        let contents = fs::read_to_string(path).ok()?;
        serde_yaml::from_str(&contents).ok()
    }
}
