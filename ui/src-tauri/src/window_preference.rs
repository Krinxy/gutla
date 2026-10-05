// ---
// Owner: Krinxy <dominic.bechtold@icloud.com>
// Contributors: Krinxy <dominic.bechtold@icloud.com>
// Last modified: 2026-10-05
// ---
use std::fs;
use std::path::PathBuf;

use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Manager};

const PREFERENCE_FILE_NAME: &str = "window-size.json";
const DEFAULT_WIDTH: u32 = 1920;
const DEFAULT_HEIGHT: u32 = 1080;

#[derive(Clone, Copy, Serialize, Deserialize)]
pub struct WindowSizePreference {
    pub width: u32,
    pub height: u32,
}

impl Default for WindowSizePreference {
    fn default() -> Self {
        Self { width: DEFAULT_WIDTH, height: DEFAULT_HEIGHT }
    }
}

pub struct WindowSizeStore;

impl WindowSizeStore {
    fn preference_path(app: &AppHandle) -> Option<PathBuf> {
        app.path().app_config_dir().ok().map(|dir| dir.join(PREFERENCE_FILE_NAME))
    }

    pub fn load(app: &AppHandle) -> WindowSizePreference {
        let Some(path) = Self::preference_path(app) else {
            return WindowSizePreference::default();
        };
        let Ok(contents) = fs::read_to_string(&path) else {
            return WindowSizePreference::default();
        };
        serde_json::from_str(&contents).unwrap_or_default()
    }

    pub fn save(app: &AppHandle, preference: WindowSizePreference) {
        let Some(path) = Self::preference_path(app) else {
            return;
        };
        if let Some(parent) = path.parent() {
            let _ = fs::create_dir_all(parent);
        }
        if let Ok(json) = serde_json::to_string_pretty(&preference) {
            let _ = fs::write(path, json);
        }
    }
}
