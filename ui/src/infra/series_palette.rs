// ---
// Owner: Krinxy <dominic.bechtold@icloud.com>
// Contributors: Krinxy <dominic.bechtold@icloud.com>
// Last modified: 2026-10-05
// ---
use std::collections::HashMap;

pub struct SeriesPalette;

impl SeriesPalette {
    fn color_at(index: usize) -> String {
        format!("var(--series-{})", index % 5 + 1)
    }

    pub fn index_color(index: usize) -> String {
        Self::color_at(index)
    }

    pub fn code_colors(codes: &[String]) -> HashMap<String, String> {
        let mut unique: Vec<String> = codes.to_vec();
        unique.sort();
        unique.dedup();
        unique.into_iter().enumerate().map(|(index, code)| (code, Self::color_at(index))).collect()
    }
}
