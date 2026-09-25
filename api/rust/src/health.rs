use std::sync::Arc;

use axum::extract::State;
use axum::routing::get;
use axum::{Json, Router};
use serde::Serialize;

use crate::settings::Settings;

#[derive(Serialize)]
pub struct HealthResponse {
    service: String,
    status: String,
    version: String,
    environment: String,
    mode: String,
}

pub struct HealthRouter;

impl HealthRouter {
    pub fn build(settings: Arc<Settings>) -> Router {
        Router::new()
            .route("/v1/health", get(Self::get_health))
            .with_state(settings)
    }

    async fn get_health(State(settings): State<Arc<Settings>>) -> Json<HealthResponse> {
        Json(HealthResponse {
            service: settings.service_name.clone(),
            status: "ok".to_string(),
            version: settings.api_version.clone(),
            environment: settings.environment.clone(),
            mode: settings.mode.clone(),
        })
    }
}
