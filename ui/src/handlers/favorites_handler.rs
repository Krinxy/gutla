// ---
// Owner: Krinxy <dominic.bechtold@icloud.com>
// Contributors: Krinxy <dominic.bechtold@icloud.com>
// Last modified: 2026-09-26
// ---
use gloo_storage::{LocalStorage, Storage};

const STORAGE_KEY: &str = "gutla.favorites";

pub struct FavoritesHandler;

impl FavoritesHandler {
    pub fn new() -> Self {
        Self
    }

    fn read_stored(&self) -> Vec<String> {
        LocalStorage::get(STORAGE_KEY).unwrap_or_default()
    }

    fn write_stored(&self, symbols: &[String]) {
        let _ = LocalStorage::set(STORAGE_KEY, symbols);
    }

    pub fn get_favorites(&self) -> Vec<String> {
        self.read_stored()
    }

    pub fn toggle_favorite(&self, symbol: &str) -> Vec<String> {
        let mut current = self.read_stored();
        if current.iter().any(|entry| entry == symbol) {
            current.retain(|entry| entry != symbol);
        } else {
            current.push(symbol.to_string());
        }
        self.write_stored(&current);
        current
    }
}
