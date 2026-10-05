// ---
// Owner: Krinxy <dominic.bechtold@icloud.com>
// Contributors: Krinxy <dominic.bechtold@icloud.com>
// Last modified: 2026-10-05
// ---
use std::collections::HashMap;

use gloo_storage::{LocalStorage, Storage};

use crate::handlers::algorithms_handler::MappingPreset;

const STORAGE_KEY: &str = "gutla.algo_mapping_presets";

pub struct AlgoMappingPreference;

impl AlgoMappingPreference {
    pub fn new() -> Self {
        Self
    }

    fn read_stored(&self) -> HashMap<String, MappingPreset> {
        LocalStorage::get(STORAGE_KEY).unwrap_or_default()
    }

    pub fn get_preset(&self, category: &str) -> MappingPreset {
        self.read_stored().get(category).copied().unwrap_or(MappingPreset::BaseRule)
    }

    pub fn set_preset(&self, category: &str, preset: MappingPreset) {
        let mut stored = self.read_stored();
        stored.insert(category.to_string(), preset);
        let _ = LocalStorage::set(STORAGE_KEY, stored);
    }
}
