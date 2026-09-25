use std::sync::Arc;

use axum::Router;

use crate::health::HealthRouter;
use crate::settings::Settings;

pub struct Application {
    pub router: Router,
}

impl Application {
    pub fn build(settings: Arc<Settings>) -> Self {
        let api_prefix = settings.api_prefix.clone();
        let health_router = HealthRouter::build(settings);
        let router = Router::new().nest(&api_prefix, health_router);
        Application { router }
    }
}
