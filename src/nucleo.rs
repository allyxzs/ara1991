//! Campfire planning core: charcoal, heat plan, cast-iron care, fire safety.
use crate::json::{escape, fmt_num, get_number, get_string};

#[derive(Debug, Clone)]
pub struct Input {
    pub dish: String,
    pub method: String,
    pub servings: f64,
    pub wind_kmh: f64,
    pub coal_kg: f64,
}

#[derive(Debug, Clone)]
pub struct Plan {
    pub dish: String,
    pub method: String,
    pub servings: f64,
    pub coal_needed_kg: f64,
    pub coal_have_kg: f64,
    pub cook_min_low: f64,
    pub cook_min_high: f64,
    pub heat_plan: String,
    pub cast_iron_care: Vec<String>,
    pub safety: Vec<String>,
    pub warnings: Vec<String>,
}

pub fn demo_input() -> Input {
    Input {
        dish: "skillet potatoes and eggs".into(),
        method: "skillet".into(),
        servings: 4.0,
        wind_kmh: 8.0,
        coal_kg: 2.5,
    }
}

pub fn parse_input(src: &str) -> Result<Input, String> {
    Ok(Input {
        dish: get_string(src, "dish").unwrap_or_else(|| "campfire meal".into()),
        method: get_string(src, "method").ok_or("method is required")?,
        servings: get_number(src, "servings").ok_or("servings is required")?,
        wind_kmh: get_number(src, "wind_kmh").unwrap_or(0.0),
        coal_kg: get_number(src, "coal_kg").unwrap_or(0.0),
    })
}

fn method_spec(method: &str) -> Result<(f64, f64, f64, &'static str), String> {
    // (charcoal kg per serving, cook minutes low, high, heat plan)
    Ok(match method {
        "skillet" => (0.35, 12.0, 20.0,
            "two-zone coals: a hot ring under the skillet edge, a cooler center to park food"),
        "dutch_oven" => (0.5, 35.0, 60.0,
            "coals under the pot and on the lid (about 2/3 on top) for oven-like heat"),
        "grill" => (0.45, 15.0, 25.0,
            "even coal bed with one empty zone as a safe parking area"),
        "foil_packets" => (0.3, 20.0, 30.0,
            "packets on a moderate coal bed, turned once halfway; no direct flames"),
        other => return Err(format!("unknown method: {other}")),
    })
}

pub fn plan_fire(input: &Input) -> Result<Plan, String> {
    if !(1.0..=100.0).contains(&input.servings) {
        return Err("servings must be between 1 and 100".into());
    }
    if !(0.0..=120.0).contains(&input.wind_kmh) {
        return Err("wind_kmh must be between 0 and 120".into());
    }
    if input.coal_kg < 0.0 {
        return Err("coal_kg cannot be negative".into());
    }
    let (per_serving, low, high, heat) = method_spec(&input.method)?;
    let coal_needed = ((per_serving * input.servings + 0.5) * 10.0).round() / 10.0;
    let mut warnings = Vec::new();
    if input.wind_kmh > 25.0 {
        warnings.push("Wind above 25 km/h: do not light a fire - sparks travel far. Cook another way today.".into());
    } else if input.wind_kmh > 15.0 {
        warnings.push("Wind above 15 km/h: expect sparks; clear a wide bare-earth ring and keep water in reach.".into());
    }
    if input.coal_kg < coal_needed {
        warnings.push(format!(
            "Charcoal shortfall: plan needs about {} kg, you listed {} kg.",
            fmt_num(coal_needed),
            fmt_num(input.coal_kg)
        ));
    }
    Ok(Plan {
        dish: input.dish.clone(),
        method: input.method.clone(),
        servings: input.servings,
        coal_needed_kg: coal_needed,
        coal_have_kg: input.coal_kg,
        cook_min_low: low,
        cook_min_high: high,
        heat_plan: heat.into(),
        cast_iron_care: vec![
            "preheat the iron gradually, never empty over the hottest coals".into(),
            "oil lightly after cooking while warm; wipe, do not soak".into(),
            "dry over residual heat before storing".into(),
        ],
        safety: vec![
            "check local fire rules, permits and bans before lighting anything".into(),
            "never leave fire or hot coals unattended".into(),
            "water bucket and shovel within reach".into(),
            "extinguish until cold to the touch before leaving".into(),
        ],
        warnings,
    })
}

fn list_json(items: &[String], indent: &str) -> String {
    let inner: Vec<String> = items
        .iter()
        .map(|s| format!("{indent}  \"{}\"", escape(s)))
        .collect();
    format!("[\n{}\n{indent}]", inner.join(",\n"))
}

pub fn result_json_pretty(p: &Plan) -> String {
    format!(
        "{{\n  \"dish\": \"{}\",\n  \"method\": \"{}\",\n  \"servings\": {},\n  \"coal_needed_kg\": {},\n  \"coal_have_kg\": {},\n  \"cook_minutes\": \"{}-{}\",\n  \"heat_plan\": \"{}\",\n  \"cast_iron_care\": {},\n  \"safety\": {},\n  \"warnings\": {}\n}}",
        escape(&p.dish),
        escape(&p.method),
        fmt_num(p.servings),
        fmt_num(p.coal_needed_kg),
        fmt_num(p.coal_have_kg),
        fmt_num(p.cook_min_low),
        fmt_num(p.cook_min_high),
        escape(&p.heat_plan),
        list_json(&p.cast_iron_care, "  "),
        list_json(&p.safety, "  "),
        if p.warnings.is_empty() { "[]".into() } else { list_json(&p.warnings, "  ") },
    )
}
