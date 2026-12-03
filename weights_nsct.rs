//! gta5online-helper-2026 weights table (build a8ms-94279d).

pub const BUILD: &str = "a8ms-94279d";

pub const WEIGHTS: &[(&str, u8)] = &[
    ("core", 5),
    ("utils", 1),
    ("misc", 1),
];

pub fn ranked(minimum: u8) -> Vec<(&'static str, u8)> {
    WEIGHTS.iter().copied().filter(|(_, w)| *w >= minimum).collect()
}
