// ---
// Owner: Krinxy <dominic.bechtold@icloud.com>
// Contributors: Krinxy <dominic.bechtold@icloud.com>
// Last modified: 2026-10-02
// ---
pub struct NumberFormat;

impl NumberFormat {
    pub fn grouped(value: f64, decimals: usize) -> String {
        let raw = format!("{:.*}", decimals, value.abs());
        let (int_part, fraction) = match raw.split_once('.') {
            Some((integer, fractional)) => (integer.to_string(), format!(".{fractional}")),
            None => (raw.clone(), String::new()),
        };
        let mut grouped = String::new();
        for (index, digit) in int_part.chars().enumerate() {
            if index > 0 && (int_part.len() - index) % 3 == 0 {
                grouped.push(',');
            }
            grouped.push(digit);
        }
        format!("{grouped}{fraction}")
    }

    pub fn usd(value: f64) -> String {
        let sign = if value < 0.0 { "-" } else { "" };
        format!("{sign}${}", Self::grouped(value, 2))
    }

    pub fn signed_usd(value: f64) -> String {
        let sign = if value < 0.0 { "-" } else { "+" };
        format!("{sign}${}", Self::grouped(value, 2))
    }

    pub fn signed_percent(value: f64) -> String {
        let sign = if value >= 0.0 { "+" } else { "" };
        format!("{sign}{value:.2}%")
    }
}
