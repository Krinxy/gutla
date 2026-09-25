mod app;
mod health;
mod settings;

use std::sync::Arc;

use app::Application;
use settings::Settings;

struct Main {
    settings: Arc<Settings>,
}

impl Main {
    fn new() -> Self {
        Main {
            settings: Arc::new(Settings::load()),
        }
    }

    async fn run(self) {
        let application = Application::build(self.settings.clone());
        let address = format!("{}:{}", self.settings.host, self.settings.port);
        let listener = tokio::net::TcpListener::bind(&address).await.unwrap();
        println!("gutla-api-rust listening on {address}");
        axum::serve(listener, application.router).await.unwrap();
    }
}

#[tokio::main]
async fn main() {
    Main::new().run().await;
}
