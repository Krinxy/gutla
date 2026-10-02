// ---
// Owner: Krinxy <dominic.bechtold@icloud.com>
// Contributors: Krinxy <dominic.bechtold@icloud.com>
// Last modified: 2026-10-02
// ---
pub struct AircraftKindStyle;

impl AircraftKindStyle {
    pub fn color(kind: &str) -> &'static str {
        match kind {
            "private_jet" => "var(--color-accent)",
            "business_jet" => "var(--series-4)",
            "airliner" => "var(--series-1)",
            "small_jet" => "var(--series-3)",
            "light" => "var(--series-5)",
            "helicopter" => "var(--series-2)",
            _ => "rgba(255,255,255,0.45)",
        }
    }
}
