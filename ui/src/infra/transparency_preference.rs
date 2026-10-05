// ---
// Owner: Krinxy <dominic.bechtold@icloud.com>
// Contributors: Krinxy <dominic.bechtold@icloud.com>
// Last modified: 2026-10-05
// ---
use gloo_storage::{LocalStorage, Storage};

const STORAGE_KEY: &str = "gutla.transparent_mode";

pub struct TransparencyPreference;

impl TransparencyPreference {
    pub fn new() -> Self {
        Self
    }

    pub fn get_enabled(&self) -> bool {
        LocalStorage::get(STORAGE_KEY).unwrap_or(false)
    }

    pub fn set_enabled(&self, enabled: bool) {
        let _ = LocalStorage::set(STORAGE_KEY, enabled);
    }
}
