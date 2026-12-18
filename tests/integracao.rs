use ara1991::grafico::grafico_svg;
use ara1991::nucleo::{demo_input, parse_input, plan_fire};
use ara1991::web::{handle, PAGE};
use std::collections::BTreeSet;

#[test]
fn demo_coal_and_time() {
    let p = plan_fire(&demo_input()).unwrap();
    assert_eq!(p.coal_needed_kg, 1.9);
    assert_eq!((p.cook_min_low, p.cook_min_high), (12.0, 20.0));
    assert!(p.warnings.is_empty());
}

#[test]
fn dutch_oven_needs_more_coal() {
    let mut i = demo_input();
    i.method = "dutch_oven".into();
    assert_eq!(plan_fire(&i).unwrap().coal_needed_kg, 2.5);
}

#[test]
fn high_wind_blocks_fire() {
    let mut i = demo_input();
    i.wind_kmh = 30.0;
    let p = plan_fire(&i).unwrap();
    assert!(p.warnings.iter().any(|w| w.contains("do not light")));
}

#[test]
fn coal_shortfall_warns() {
    let mut i = demo_input();
    i.coal_kg = 0.5;
    assert!(plan_fire(&i).unwrap().warnings.iter().any(|w| w.contains("shortfall")));
}

#[test]
fn safety_always_present() {
    let p = plan_fire(&demo_input()).unwrap();
    assert!(p.safety.iter().any(|s| s.contains("never leave")));
    assert!(p.safety.iter().any(|s| s.contains("local fire rules")));
}

#[test]
fn validation() {
    let mut i = demo_input();
    i.servings = 0.0;
    assert!(plan_fire(&i).is_err());
    i = demo_input();
    i.method = "microwave".into();
    assert!(plan_fire(&i).is_err());
}

#[test]
fn parse_json_input() {
    let i = parse_input(r#"{"dish":"beans","method":"grill","servings":2,"wind_kmh":5,"coal_kg":2}"#).unwrap();
    assert_eq!(i.dish, "beans");
    assert_eq!(plan_fire(&i).unwrap().coal_needed_kg, 1.4);
}

#[test]
fn grafico_deterministic() {
    assert_eq!(grafico_svg(), grafico_svg());
    assert!(grafico_svg().contains("dutch oven"));
}

fn i18n_keys(lang: &str) -> BTreeSet<String> {
    let start = PAGE.find(&format!("\"{lang}\": {{")).unwrap();
    let rest = &PAGE[start..];
    let end = rest.find("}, \"").or_else(|| rest.find("}};")).unwrap_or(rest.len());
    let seg = &rest[..end];
    let mut keys = BTreeSet::new();
    let mut chars = seg.char_indices().peekable();
    while let Some((idx, c)) = chars.next() {
        if c == '"' {
            if let Some(close) = seg[idx + 1..].find('"') {
                let key = &seg[idx + 1..idx + 1 + close];
                if seg[idx + 1 + close..].starts_with("\":") {
                    keys.insert(key.to_string());
                }
            }
        }
    }
    keys.remove(lang);
    keys
}

#[test]
fn i18n_same_keys_three_languages() {
    let en = i18n_keys("en");
    assert!(en.len() > 15);
    assert_eq!(en, i18n_keys("pt"));
    assert_eq!(en, i18n_keys("es"));
    for token in ["data-lang=\"en\"", "data-lang=\"pt\"", "data-lang=\"es\"", "localStorage"] {
        assert!(PAGE.contains(token), "missing {token}");
    }
}

#[test]
fn readmes_exist_and_link() {
    for name in ["README.md", "README.pt-BR.md", "README.es.md"] {
        let text = std::fs::read_to_string(name).unwrap();
        for other in ["README.md", "README.pt-BR.md", "README.es.md"] {
            assert!(text.contains(other), "{name} missing link {other}");
        }
    }
}

#[test]
fn http_routes() {
    let (code, _, body) = handle("GET", "/api/health", "", 19910);
    assert_eq!(code, 200);
    assert!(body.contains("\"agente\":\"ara1991\""));
    assert!(body.contains("19910"));
    let (code, _, body) = handle("GET", "/api/demo", "", 19910);
    assert_eq!(code, 200);
    assert!(body.contains("skillet potatoes"));
    let (code, _, body) = handle(
        "POST",
        "/api/fire",
        r#"{"dish":"x","method":"foil_packets","servings":2,"wind_kmh":3,"coal_kg":2}"#,
        19910,
    );
    assert_eq!(code, 200);
    assert!(body.contains("foil_packets"));
    assert_eq!(handle("GET", "/nope", "", 19910).0, 404);
    assert_eq!(handle("POST", "/api/fire", "{}", 19910).0, 400);
}
