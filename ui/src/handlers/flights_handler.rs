// ---
// Owner: Krinxy <dominic.bechtold@icloud.com>
// Contributors: Krinxy <dominic.bechtold@icloud.com>
// Last modified: 2026-10-02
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

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct TrailPoint {
    pub time: String,
    pub lat: f64,
    pub lng: f64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Aircraft {
    pub icao24: String,
    pub callsign: String,
    pub country: String,
    pub kind: String,
    pub label: String,
    pub lat: f64,
    pub lng: f64,
    pub heading_degrees: f64,
    pub altitude_m: f64,
    pub velocity_ms: f64,
    pub on_ground: bool,
    pub trail: Vec<TrailPoint>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct AircraftKind {
    pub kind: String,
    pub label: String,
    pub count: u32,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct AircraftSnapshot {
    pub fetched_at: Option<String>,
    pub kinds: Vec<AircraftKind>,
    pub aircraft: Vec<Aircraft>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct TickResult {
    pub status: String,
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

    fn mock_aircraft(icao24: &str, callsign: &str, kind: &str, label: &str, lat: f64, lng: f64, heading: f64, altitude_m: f64, hours: u32) -> Aircraft {
        let radians = heading * std::f64::consts::PI / 180.0;
        let now = js_sys::Date::now();
        let trail = (0..=hours.min(6))
            .rev()
            .map(|step| {
                let distance = step as f64 * 0.9;
                let time = js_sys::Date::new(&wasm_bindgen::JsValue::from_f64(now - step as f64 * 3_600_000.0));
                TrailPoint {
                    time: String::from(time.to_iso_string()),
                    lat: lat - radians.cos() * distance,
                    lng: lng - radians.sin() * distance,
                }
            })
            .collect();
        Aircraft {
            icao24: icao24.into(),
            callsign: callsign.into(),
            country: "mock".into(),
            kind: kind.into(),
            label: label.into(),
            lat,
            lng,
            heading_degrees: heading,
            altitude_m,
            velocity_ms: 230.0,
            on_ground: false,
            trail,
        }
    }

    pub fn get_default_kinds() -> Vec<AircraftKind> {
        Self::mock_kinds(&[])
    }

    fn mock_kinds(aircraft: &[Aircraft]) -> Vec<AircraftKind> {
        [
            ("private_jet", "Private jets (watchlist)"),
            ("business_jet", "Business jets (guess)"),
            ("airliner", "Airliners"),
            ("small_jet", "Small jets"),
            ("light", "Light aircraft"),
            ("helicopter", "Helicopters"),
            ("other", "Other"),
        ]
        .iter()
        .map(|(kind, label)| AircraftKind {
            kind: kind.to_string(),
            label: label.to_string(),
            count: aircraft.iter().filter(|entry| entry.kind == *kind).count() as u32,
        })
        .collect()
    }

    fn mock_snapshot(kinds: &[String], hours: u32) -> AircraftSnapshot {
        let all = vec![
            Self::mock_aircraft("3c6444", "JET-A", "private_jet", "Notable jet A", 47.4, 8.5, 210.0, 11_200.0, hours),
            Self::mock_aircraft("3c6445", "JET-B", "private_jet", "Notable jet B", 43.7, 7.3, 95.0, 10_400.0, hours),
            Self::mock_aircraft("3c6446", "N88BIZ", "business_jet", "", 51.9, -0.4, 140.0, 11_800.0, hours),
            Self::mock_aircraft("3c6447", "LH1234", "airliner", "", 50.0, 8.6, 60.0, 10_900.0, hours),
            Self::mock_aircraft("3c6448", "BA245", "airliner", "", 49.0, 2.5, 100.0, 11_000.0, hours),
            Self::mock_aircraft("3c6449", "D-EABC", "light", "", 48.1, 11.5, 20.0, 1_800.0, hours),
            Self::mock_aircraft("3c644a", "RESCUE1", "helicopter", "", 46.9, 7.4, 280.0, 900.0, hours),
        ];
        let kind_counts = Self::mock_kinds(&all);
        let aircraft = all.into_iter().filter(|entry| kinds.is_empty() || kinds.contains(&entry.kind)).collect();
        AircraftSnapshot {
            fetched_at: Some(String::from(js_sys::Date::new_0().to_iso_string())),
            kinds: kind_counts,
            aircraft,
        }
    }

    pub async fn get_aircraft_snapshot(&self, kinds: &[String], hours: u32) -> AircraftSnapshot {
        if self.mode == AppMode::Mock {
            return Self::mock_snapshot(kinds, hours);
        }
        self.client
            .get::<AircraftSnapshot>(&format!("/flight/tracks?hours={hours}&kinds={}", kinds.join(",")))
            .await
            .unwrap_or_default()
    }

    pub async fn add_flight_tick(&self) -> String {
        if self.mode == AppMode::Mock {
            return "mock mode, no tick requested".to_string();
        }
        match self.client.post_empty::<TickResult>("/flight/tick").await {
            Ok(result) => match result.status.as_str() {
                "queued" => "tick queued, new data in about two minutes".to_string(),
                "running" => "a tick is already running".to_string(),
                _ => "tick skipped, last record is recent".to_string(),
            },
            Err(error) => format!("tick failed: {error}"),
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
