//! ARA 2003 — Delivery Drone Planner. Local-first, no external crates.

#[derive(Clone, Debug)]
pub struct Input {
    pub distance_km: f64,
    pub payload_kg: f64,
    pub wind_kmh: f64,
    pub battery_wh: f64,
    pub cruise_kmh: f64,
    pub drops: f64,
}

#[derive(Clone, Debug)]
pub struct Metric {
    pub key: &'static str,
    pub value: f64,
    pub unit: &'static str,
}

#[derive(Clone, Debug)]
pub struct Outcome {
    pub metrics: Vec<Metric>,
    pub warnings: Vec<String>,
    pub verdict: String,
}

pub fn clamp(v: f64, lo: f64, hi: f64) -> f64 {
    v.max(lo).min(hi)
}

pub fn m(key: &'static str, value: f64, unit: &'static str) -> Metric {
    Metric { key, value: (value * 100.0).round() / 100.0, unit }
}

pub fn demo_input() -> Input {
    Input { distance_km: 6.0, payload_kg: 2.0, wind_kmh: 18.0, battery_wh: 500.0, cruise_kmh: 45.0, drops: 3.0 }
}

pub fn compute(i: &Input) -> Result<Outcome, String> {
    if i.distance_km <= 0.0 || i.battery_wh <= 0.0 || i.cruise_kmh <= 0.0 {
        return Err("distance_km, battery_wh and cruise_kmh must be positive".into());
    }
    let ground = (i.cruise_kmh - i.wind_kmh * 0.45).max(8.0);
    let flight = i.distance_km / ground * 60.0 + i.drops * 1.8;
    let power = 210.0 + i.payload_kg * 55.0 + i.wind_kmh * 4.5;
    let energy = power * flight / 60.0;
    let reserve = clamp((1.0 - energy / i.battery_wh) * 100.0, -100.0, 100.0);
    let margin = (i.battery_wh * 0.75 / power) * ground - i.distance_km;
    let per_hour = i.drops / ((flight + 12.0) / 60.0);
    let penalty = clamp(i.wind_kmh / i.cruise_kmh * 100.0, 0.0, 100.0);
    let mut warnings = Vec::new();
    if i.wind_kmh >= 35.0 { warnings.push("wind".to_string()); }
    if i.payload_kg >= 5.0 { warnings.push("payload".to_string()); }
    if reserve < 25.0 { warnings.push("reserve_low".to_string()); }
    let verdict = if reserve >= 25.0 && i.wind_kmh < 35.0 { "go" } else if reserve >= 10.0 { "caution" } else { "no_go" };
    Ok(Outcome { metrics: vec![
        m("flight_min", flight, "min"), m("energy_wh", energy, "Wh"), m("reserve_pct", reserve, "%"),
        m("range_margin_km", margin, "km"), m("deliveries_hour", per_hour, ""), m("wind_penalty_pct", penalty, "%"),
    ], warnings, verdict: verdict.to_string() })
}

pub fn outcome_json(o: &Outcome) -> String {
    let metrics: Vec<String> = o
        .metrics
        .iter()
        .map(|x| format!("{{\"key\":\"{}\",\"value\":{:.2},\"unit\":\"{}\"}}", x.key, x.value, x.unit))
        .collect();
    let warnings: Vec<String> = o.warnings.iter().map(|w| format!("\"{}\"", w)).collect();
    format!(
        "{{\"metrics\":[{}],\"warnings\":[{}],\"verdict\":\"{}\"}}",
        metrics.join(","),
        warnings.join(","),
        o.verdict
    )
}
