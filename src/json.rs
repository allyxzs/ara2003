//! Minimal JSON helpers (no external crates): numeric field extraction.
use crate::nucleo::{demo_input, Input};

fn field_num(obj: &str, key: &str) -> Option<f64> {
    let pat = format!("\"{}\"", key);
    let i = obj.find(&pat)? + pat.len();
    let rest = obj[i..].trim_start().strip_prefix(':')?.trim_start();
    let mut end = 0;
    for (j, c) in rest.char_indices() {
        if c.is_ascii_digit() || c == '.' || c == '-' || c == 'e' || c == 'E' || c == '+' {
            end = j + c.len_utf8();
        } else {
            break;
        }
    }
    rest[..end].parse().ok()
}

/// Parse an input object; missing fields fall back to the demo values.
pub fn parse_input(s: &str) -> Result<Input, String> {
    if !s.contains('{') {
        return Err("expected a JSON object".into());
    }
    let d = demo_input();
    Ok(Input {
        distance_km: field_num(s, "distance_km").unwrap_or(d.distance_km),
        payload_kg: field_num(s, "payload_kg").unwrap_or(d.payload_kg),
        wind_kmh: field_num(s, "wind_kmh").unwrap_or(d.wind_kmh),
        battery_wh: field_num(s, "battery_wh").unwrap_or(d.battery_wh),
        cruise_kmh: field_num(s, "cruise_kmh").unwrap_or(d.cruise_kmh),
        drops: field_num(s, "drops").unwrap_or(d.drops),
    })
}
