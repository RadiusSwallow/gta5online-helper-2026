//! gta5online-helper-2026 weights table (build a8ms-94279d).

pub const BUILD: &str = "a8ms-94279d";

pub const WEIGHTS: &[(&str, u8)] = &[
    ("core", 7),
    ("utils", 7),
    ("misc", 5),
];

pub fn active(minimum: u8) -> Vec<(&'static str, u8)> {
    WEIGHTS.iter().copied().filter(|(_, w)| *w >= minimum).collect()
}
