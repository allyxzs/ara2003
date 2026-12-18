use crate::nucleo::{compute, demo_input};

/// Deterministic bar chart of the demo metrics.
pub fn chart_svg() -> String {
    let r = compute(&demo_input()).unwrap();
    let max = r.metrics.iter().map(|x| x.value).fold(1.0_f64, f64::max);
    let mut s = String::from(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 760 420\"><rect width=\"760\" height=\"420\" fill=\"#070b14\"/>",
    );
    s.push_str("<text x=\"36\" y=\"46\" font-family=\"sans-serif\" font-size=\"24\" font-weight=\"bold\" fill=\"#eef4ff\">ARA 2003 — Delivery Drone Planner</text>");
    for (i, mt) in r.metrics.iter().enumerate() {
        let y = 80 + i * 52;
        let w = (mt.value / max * 430.0).max(2.0);
        s.push_str(&format!("<text x=\"36\" y=\"{}\" font-family=\"sans-serif\" font-size=\"15\" fill=\"#a9bcd4\">{}</text>", y + 20, mt.key));
        s.push_str(&format!("<rect x=\"250\" y=\"{}\" width=\"{:.2}\" height=\"26\" rx=\"8\" fill=\"#f472b6\"/>", y, w));
        s.push_str(&format!("<text x=\"{:.2}\" y=\"{}\" font-family=\"sans-serif\" font-size=\"15\" fill=\"#eef4ff\">{:.2} {}</text>", 262.0 + w, y + 20, mt.value, mt.unit));
    }
    s.push_str("</svg>\n");
    s
}
