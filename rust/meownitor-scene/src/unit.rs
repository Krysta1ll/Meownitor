//! What a figure is measured in, and how it is said. The one place where that is decided: the charts, the menu bar and the notices
//! all ask here.

use serde::Deserialize;

/// How the person wants units: network in bits, warmth in Fahrenheit.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(default)]
pub struct Taste {
    pub bits: bool,
    pub fahrenheit: bool,
}

/// `unit` is percent, bytes, rate (bytes a second), celsius, minutes, heat (0 to 3), money:CODE, or any word that is written after
/// the number.
#[must_use]
pub fn say(unit: &str, v: f32, taste: Taste) -> String {
    let (a, b) = split(unit, v, taste);
    if b.is_empty() || b.starts_with(['%', '°']) { a + &b } else { format!("{a} {b}") }
}

/// The number, and what stands after it.
#[must_use]
pub fn split(unit: &str, v: f32, taste: Taste) -> (String, String) {
    match unit {
        "percent" => (trim(v, usize::from(v.abs() < 10.0 && v.fract() != 0.0)), "%".into()),
        "bytes" => scaled(f64::from(v), 1024.0, &["B", "KB", "MB", "GB", "TB", "PB"]),
        "rate" if taste.bits => scaled(f64::from(v) * 8.0, 1000.0, &["bit/s", "Kbit/s", "Mbit/s", "Gbit/s", "Tbit/s"]),
        "rate" => scaled(f64::from(v), 1024.0, &["B/s", "KB/s", "MB/s", "GB/s", "TB/s"]),
        "celsius" if taste.fahrenheit => (trim(v * 1.8 + 32.0, 1), "°F".into()),
        "celsius" => (trim(v, 1), "°C".into()),
        "minutes" => (crate::told::uptime((v.max(0.0) * 60.0) as u64), String::new()),
        "heat" => (["正常", "偏熱", "很熱", "過熱"][(v.max(0.0) as usize).min(3)].into(), String::new()),
        _ => match unit.strip_prefix("money:") {
            Some(code) => (money(code, f64::from(v)), String::new()),
            None => (trim(v, 2), unit.to_owned()),
        },
    }
}

fn trim(v: f32, places: usize) -> String {
    let s = format!("{v:.places$}");
    if s.contains('.') { s.trim_end_matches('0').trim_end_matches('.').to_owned() } else { s }
}

fn scaled(v: f64, step: f64, names: &[&str]) -> (String, String) {
    let mut v = v.max(0.0);
    let mut i = 0;
    while v >= step && i + 1 < names.len() { v /= step; i += 1; }
    let s = if i == 0 || v >= 100.0 { format!("{v:.0}") } else if v >= 10.0 { format!("{v:.1}") } else { format!("{v:.2}") };
    (if s.contains('.') { s.trim_end_matches('0').trim_end_matches('.').to_owned() } else { s }, names[i].into())
}

/// The signs of the currencies the billing knows; any other is written by its code.
#[must_use]
pub fn sign(code: &str) -> String {
    match code { "TWD" => "NT$", "USD" => "US$", "EUR" => "€", "JPY" => "JP¥", "GBP" => "£", "HKD" => "HK$", "CNY" => "CN¥", "KRW" => "₩", _ => return format!("{code} ") }.into()
}

fn money(code: &str, v: f64) -> String {
    let whole = format!("{:.0}", v.abs().trunc());
    let mut grouped = String::new();
    for (i, c) in whole.chars().enumerate() {
        if i > 0 && (whole.len() - i) % 3 == 0 { grouped.push(','); }
        grouped.push(c);
    }
    let cents = format!("{:.2}", v.abs().fract());
    format!("{}{}{grouped}{}", if v < 0.0 { "-" } else { "" }, sign(code), &cents[1..])
}

/// A round figure for the top of a scale that has none of its own.
#[must_use]
pub fn round_top(unit: &str, v: f32, taste: Taste) -> f32 {
    let nice = |v: f64| { let ten = 10f64.powf(v.max(1e-6).log10().floor()); [1.0, 2.0, 5.0, 10.0].into_iter().map(|k| k * ten).find(|k| *k >= v * 0.999).unwrap_or(v) };
    let (step, k) = match unit { "rate" if taste.bits => (1000.0, 8.0), "rate" | "bytes" => (1024.0, 1.0), _ => return nice(f64::from(v)) as f32 };
    let mut v = (f64::from(v) * k).max(step);
    let mut by = 1.0;
    while v >= step { v /= step; by *= step; }
    (nice(v.max(1.0)) * by / k) as f32
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn units_are_said_as_people_read_them() {
        let t = Taste::default();
        assert_eq!(say("percent", 37.4, t), "37%");
        assert_eq!(say("bytes", 717_260_914_688.0, t), "668 GB");
        assert_eq!(say("rate", 1_887_436.8, t), "1.8 MB/s");
        assert_eq!(say("rate", 1_000_000.0, Taste { bits: true, ..t }), "8 Mbit/s");
        assert_eq!(say("celsius", 100.0, Taste { fahrenheit: true, ..t }), "212°F");
        assert_eq!(say("money:TWD", 4218.5, t), "NT$4,218.50");
        assert_eq!(say("money:SEK", -12.0, t), "-SEK 12.00");
        assert_eq!(say("人", 12.0, t), "12 人");
    }

    #[test]
    fn a_scale_ends_at_or_above_its_highest() {
        for unit in ["rate", "bytes", "", "人"] {
            for v in [0.3_f32, 7.0, 99.0, 1023.0, 5_000_000.0] {
                for bits in [false, true] {
                    assert!(round_top(unit, v, Taste { bits, fahrenheit: false }) >= v * 0.99, "{unit} {v}");
                }
            }
        }
    }
}
