// ---
// Owner: Krinxy <dominic.bechtold@icloud.com>
// Contributors: Krinxy <dominic.bechtold@icloud.com>
// Last modified: 2026-09-26
// ---
use gloo_net::http::Request;
use serde::de::DeserializeOwned;

pub struct ApiClient {
    base_url: String,
}

impl ApiClient {
    pub fn new(base_url: impl Into<String>) -> Self {
        Self {
            base_url: base_url.into(),
        }
    }

    pub async fn get<T: DeserializeOwned>(&self, path: &str) -> Result<T, String> {
        let url = format!("{}{}", self.base_url, path);
        let response = Request::get(&url).send().await.map_err(|error| error.to_string())?;
        if !response.ok() {
            return Err(format!("GET {} failed: {}", path, response.status()));
        }
        response.json::<T>().await.map_err(|error| error.to_string())
    }

    pub async fn get_raw(&self, path: &str) -> Result<serde_json::Value, String> {
        let url = format!("{}{}", self.base_url, path);
        let response = Request::get(&url).send().await.map_err(|error| error.to_string())?;
        if !response.ok() {
            return Err(format!("GET {} failed: {}", path, response.status()));
        }
        response.json::<serde_json::Value>().await.map_err(|error| error.to_string())
    }
}
