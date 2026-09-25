// ---
// Owner: Krinxy <dominic.bechtold@icloud.com>
// Contributors: Krinxy <dominic.bechtold@icloud.com>
// Last modified: 2026-09-26
// ---
pub struct DateFormat;

impl DateFormat {
    pub fn short_datetime(iso: &str) -> String {
        if iso.len() < 16 {
            return iso.to_string();
        }
        let month_num: u32 = iso[5..7].parse().unwrap_or(1);
        let day = iso[8..10].trim_start_matches('0');
        let hour = &iso[11..13];
        let minute = &iso[14..16];
        let month_name = match month_num {
            1 => "Jan",
            2 => "Feb",
            3 => "Mar",
            4 => "Apr",
            5 => "May",
            6 => "Jun",
            7 => "Jul",
            8 => "Aug",
            9 => "Sep",
            10 => "Oct",
            11 => "Nov",
            _ => "Dec",
        };
        let day_display = if day.is_empty() { "0" } else { day };
        format!("{month_name} {day_display}, {hour}:{minute}")
    }
}
