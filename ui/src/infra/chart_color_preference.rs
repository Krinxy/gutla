// ---
// Owner: Krinxy <dominic.bechtold@icloud.com>
// Contributors: Krinxy <dominic.bechtold@icloud.com>
// Last modified: 2026-10-05
// ---
use gloo_storage::{LocalStorage, Storage};

const STORAGE_KEY: &str = "gutla.chart_colors";
const DEFAULT_UP_COLOR: &str = "#3ed598";
const DEFAULT_DOWN_COLOR: &str = "#ff5c5c";

#[derive(serde::Serialize, serde::Deserialize, Clone)]
struct ChartColors {
    up: String,
    down: String,
}

pub struct ChartColorPreference;

impl ChartColorPreference {
    pub fn new() -> Self {
        Self
    }

    fn read_stored(&self) -> ChartColors {
        LocalStorage::get(STORAGE_KEY).unwrap_or(ChartColors {
            up: DEFAULT_UP_COLOR.to_string(),
            down: DEFAULT_DOWN_COLOR.to_string(),
        })
    }

    pub fn get_up_color(&self) -> String {
        self.read_stored().up
    }

    pub fn get_down_color(&self) -> String {
        self.read_stored().down
    }

    pub fn set_colors(&self, up: &str, down: &str) {
        let _ = LocalStorage::set(
            STORAGE_KEY,
            ChartColors { up: up.to_string(), down: down.to_string() },
        );
    }
}
