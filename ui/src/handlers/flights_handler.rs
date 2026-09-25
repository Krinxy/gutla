// ---
// Owner: Krinxy <dominic.bechtold@icloud.com>
// Contributors: Krinxy <dominic.bechtold@icloud.com>
// Last modified: 2026-09-26
// ---
use serde::{Deserialize, Serialize};

use crate::infra::api_client::ApiClient;
use crate::infra::config::{AppConfig, AppMode};

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct FlightClusterSignal {
    pub location: String,
    pub lat: f64,
    pub lng: f64,
    pub heading_degrees: f64,
    pub aircraft_count: u32,
    pub notable_passenger_estimate: u32,
    pub detected_at: String,
    pub source: String,
}

fn mock_flight_clusters() -> Vec<FlightClusterSignal> {
    let entry = |location: &str, lat: f64, lng: f64, heading: f64, aircraft: u32, notable: u32, detected_at: &str| FlightClusterSignal {
        location: location.to_string(),
        lat,
        lng,
        heading_degrees: heading,
        aircraft_count: aircraft,
        notable_passenger_estimate: notable,
        detected_at: detected_at.to_string(),
        source: "mock".to_string(),
    };
    vec![
        entry("Zurich, Switzerland", 47.45, 8.56, 210.0, 4, 6, "2026-09-23T06:45:00Z"),
        entry("Monaco / Nice, France", 43.66, 7.22, 95.0, 7, 11, "2026-09-23T05:10:00Z"),
        entry("Davos, Switzerland", 46.8, 9.84, 320.0, 9, 15, "2026-09-22T22:30:00Z"),
        entry("London Luton, United Kingdom", 51.87, -0.37, 140.0, 3, 4, "2026-09-22T19:05:00Z"),
        entry("Ibiza, Spain", 38.87, 1.37, 60.0, 5, 8, "2026-09-22T16:20:00Z"),
    ]
}

pub struct FlightsHandler {
    client: ApiClient,
    mode: AppMode,
}

impl FlightsHandler {
    pub fn new() -> Self {
        let config = AppConfig::load();
        Self {
            client: ApiClient::new(config.java_base_url),
            mode: config.mode,
        }
    }

    pub async fn get_flight_clusters(&self) -> Vec<FlightClusterSignal> {
        if self.mode == AppMode::Mock {
            return mock_flight_clusters();
        }
        self.client
            .get::<Vec<FlightClusterSignal>>("/agentic/flight-clusters")
            .await
            .unwrap_or_else(|_| mock_flight_clusters())
    }
}
