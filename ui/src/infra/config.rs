// ---
// Owner: Krinxy <dominic.bechtold@icloud.com>
// Contributors: Krinxy <dominic.bechtold@icloud.com>
// Last modified: 2026-09-26
// ---
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum AppMode {
    Mock,
    Live,
}

pub struct AppConfig {
    pub mode: AppMode,
    pub java_base_url: String,
    pub python_base_url: String,
}

impl AppConfig {
    fn resolve_mode() -> AppMode {
        match option_env!("GUTLA_MODE") {
            Some("live") => AppMode::Live,
            _ => AppMode::Mock,
        }
    }

    fn resolve_java_base_url() -> String {
        option_env!("GUTLA_JAVA_BASE_URL")
            .unwrap_or("http://localhost:8094/java/api/v1")
            .to_string()
    }

    fn resolve_python_base_url() -> String {
        option_env!("GUTLA_PYTHON_BASE_URL")
            .unwrap_or("http://localhost:8091/python/api/v1")
            .to_string()
    }

    pub fn load() -> Self {
        Self {
            mode: Self::resolve_mode(),
            java_base_url: Self::resolve_java_base_url(),
            python_base_url: Self::resolve_python_base_url(),
        }
    }
}
