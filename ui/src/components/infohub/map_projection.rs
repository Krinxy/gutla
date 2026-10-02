// ---
// Owner: Krinxy <dominic.bechtold@icloud.com>
// Contributors: Krinxy <dominic.bechtold@icloud.com>
// Last modified: 2026-10-02
// ---
pub struct MapProjection;

impl MapProjection {
    pub const LAT_MIN: f64 = 35.0;
    pub const LAT_MAX: f64 = 61.0;
    pub const LNG_MIN: f64 = -11.0;
    pub const LNG_MAX: f64 = 31.0;
    pub const VIEW_WIDTH: f64 = 600.0;
    pub const VIEW_HEIGHT: f64 = 460.0;

    pub fn project(lat: f64, lng: f64) -> (f64, f64) {
        let x = (lng - Self::LNG_MIN) / (Self::LNG_MAX - Self::LNG_MIN) * Self::VIEW_WIDTH;
        let y = (Self::LAT_MAX - lat) / (Self::LAT_MAX - Self::LAT_MIN) * Self::VIEW_HEIGHT;
        (x, y)
    }
}
