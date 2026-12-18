use ara2003::grafico::chart_svg;
use ara2003::json::parse_input;
use ara2003::nucleo::{compute, demo_input};
use ara2003::web::PAGE;
use std::collections::BTreeSet;

#[test]
fn demo_verdict_and_metrics() {
    let o = compute(&demo_input()).unwrap();
    assert_eq!(o.verdict, "go");
    assert_eq!(o.metrics.len(), 6);
    assert!((o.metrics[0].value - 15.16).abs() < 0.011);
}

#[test]
fn invalid_input_errors() {
    let mut i = demo_input();
    i.distance_km = 0.0;
    assert!(compute(&i).is_err());
    assert!(parse_input("not json").is_err());
    assert!(parse_input("{}").is_ok());
}

#[test]
fn chart_deterministic() {
    assert_eq!(chart_svg(), chart_svg());
}

fn lang_keys(lang: &str) -> BTreeSet<String> {
    // Extract the keys of one language object from the embedded I18N JSON.
    let marker = format!("\"{}\": {{", lang);
    let start = PAGE.find(&marker).expect("lang object") + marker.len();
    let rest = &PAGE[start..];
    let mut keys = BTreeSet::new();
    let mut depth = 1i32;
    let mut chars = rest.char_indices().peekable();
    while let Some((_, c)) = chars.next() {
        match c {
            '{' => depth += 1,
            '}' => {
                depth -= 1;
                if depth == 0 {
                    break;
                }
            }
            '"' if depth == 1 => {
                let mut key = String::new();
                for (_, c2) in chars.by_ref() {
                    if c2 == '"' {
                        break;
                    }
                    key.push(c2);
                }
                // A key is followed by ':'; a value string is not.
                let mut look = chars.clone();
                let mut is_key = false;
                while let Some((_, c3)) = look.next() {
                    if c3 == ':' {
                        is_key = true;
                        break;
                    } else if !c3.is_whitespace() {
                        break;
                    }
                }
                if is_key {
                    keys.insert(key);
                }
            }
            _ => {}
        }
    }
    keys
}

#[test]
fn trilingual_page_and_readmes() {
    for want in ["data-lang=\"en\"", "data-lang=\"pt\"", "data-lang=\"es\"", "localStorage"] {
        assert!(PAGE.contains(want), "page missing {}", want);
    }
    assert_eq!(lang_keys("en"), lang_keys("pt"));
    assert_eq!(lang_keys("en"), lang_keys("es"));
    for f in ["README.md", "README.pt-BR.md", "README.es.md"] {
        let body = std::fs::read_to_string(f).expect(f);
        assert!(body.contains("README.pt-BR.md") && body.contains("README.es.md"), "{}", f);
    }
}
