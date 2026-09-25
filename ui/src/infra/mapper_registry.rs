// ---
// Owner: Krinxy <dominic.bechtold@icloud.com>
// Contributors: Krinxy <dominic.bechtold@icloud.com>
// Last modified: 2026-09-26
// ---
use std::collections::HashMap;

type MapperFn<T> = fn(&serde_json::Value) -> Option<T>;

pub struct MapperRegistry<T> {
    mappers: HashMap<String, MapperFn<T>>,
    fallback: MapperFn<T>,
}

impl<T> MapperRegistry<T> {
    pub fn new(fallback: MapperFn<T>) -> Self {
        Self {
            mappers: HashMap::new(),
            fallback,
        }
    }

    pub fn register(&mut self, format: &str, mapper: MapperFn<T>) {
        self.mappers.insert(format.to_string(), mapper);
    }

    pub fn map(&self, format: &str, payload: &serde_json::Value) -> Option<T> {
        let mapper = self.mappers.get(format).copied().unwrap_or(self.fallback);
        mapper(payload)
    }
}
