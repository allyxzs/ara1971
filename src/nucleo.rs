//! Fermented drinks lab: kombucha, kefir and tepache timing and safety.
use crate::json::{escape, fmt_num, get_number, get_string};

pub struct Drink {
    pub base_days: f64,     // typical ferment at 22 C
    pub starter_pct: f64,   // starter liquid / grains, % of volume
    pub sugar_low: f64,     // g/L, 0 = not applicable
    pub sugar_high: f64,
    pub target_ph: f64,
}

pub fn drink(name: &str) -> Option<Drink> {
    Some(match name {
        "kombucha" => Drink { base_days: 7.0, starter_pct: 10.0, sugar_low: 60.0, sugar_high: 90.0, target_ph: 3.2 },
        "water_kefir" => Drink { base_days: 2.0, starter_pct: 5.0, sugar_low: 40.0, sugar_high: 80.0, target_ph: 3.8 },
        "milk_kefir" => Drink { base_days: 1.0, starter_pct: 5.0, sugar_low: 0.0, sugar_high: 0.0, target_ph: 4.4 },
        "tepache" => Drink { base_days: 3.0, starter_pct: 0.0, sugar_low: 40.0, sugar_high: 70.0, target_ph: 3.6 },
        _ => return None,
    })
}

#[derive(Debug, Clone)]
pub struct FermentInput {
    pub drink: String,
    pub volume_l: f64,
    pub sugar_g_per_l: f64,
    pub temp_c: f64,
    pub days: f64,
}

#[derive(Debug, Clone)]
pub struct FermentResult {
    pub drink: String,
    pub volume_l: f64,
    pub sugar_total_g: f64,
    pub starter_ml: f64,
    pub ready_min_days: f64,
    pub ready_max_days: f64,
    pub progress_pct: f64,
    pub target_ph: f64,
    pub status: String,
    pub warnings: Vec<String>,
}

pub fn demo_input() -> FermentInput {
    FermentInput { drink: "kombucha".into(), volume_l: 2.0, sugar_g_per_l: 70.0, temp_c: 24.0, days: 6.0 }
}

pub fn parse_input(src: &str) -> Result<FermentInput, String> {
    Ok(FermentInput {
        drink: get_string(src, "drink").ok_or("missing drink")?,
        volume_l: get_number(src, "volume_l").ok_or("missing volume_l")?,
        sugar_g_per_l: get_number(src, "sugar_g_per_l").ok_or("missing sugar_g_per_l")?,
        temp_c: get_number(src, "temp_c").ok_or("missing temp_c")?,
        days: get_number(src, "days").ok_or("missing days")?,
    })
}

fn round1(v: f64) -> f64 { (v * 10.0).round() / 10.0 }

pub fn plan_ferment(input: &FermentInput) -> Result<FermentResult, String> {
    let spec = drink(&input.drink).ok_or_else(|| format!("unknown drink: {}", input.drink))?;
    if input.volume_l <= 0.0 || input.volume_l > 100.0 {
        return Err("volume_l must be in (0, 100]".into());
    }
    if input.sugar_g_per_l < 0.0 || input.sugar_g_per_l > 300.0 {
        return Err("sugar_g_per_l must be in [0, 300]".into());
    }
    if input.temp_c < 0.0 || input.temp_c > 40.0 {
        return Err("temp_c must be in [0, 40]".into());
    }
    if input.days < 0.0 || input.days > 90.0 {
        return Err("days must be in [0, 90]".into());
    }
    // Q10-style adjustment: ~twice as fast per +10 C.
    let factor = 2f64.powf((22.0 - input.temp_c) / 10.0);
    let typical = spec.base_days * factor;
    let ready_min = (typical * 0.8).round().max(1.0);
    let ready_max = (typical * 1.4).round().max(ready_min);
    let progress = round1((input.days / typical * 100.0).min(100.0));
    let status = if input.days < ready_min {
        "fermenting"
    } else if input.days <= ready_max {
        "ready"
    } else {
        "over"
    }.to_string();
    let mut warnings: Vec<String> = vec!["residual_alcohol".into(), "discard_mold".into()];
    match input.drink.as_str() {
        "kombucha" | "tepache" | "water_kefir" => warnings.push("pressure_bottle".into()),
        "milk_kefir" => warnings.push("milk_allergen".into()),
        _ => {}
    }
    if input.temp_c < 18.0 { warnings.push("temp_low".into()); }
    if input.temp_c > 28.0 { warnings.push("temp_high".into()); }
    if spec.sugar_high > 0.0 && input.sugar_g_per_l < spec.sugar_low {
        warnings.push("sugar_low".into());
    }
    if spec.sugar_high > 0.0 && input.sugar_g_per_l > spec.sugar_high {
        warnings.push("sugar_high".into());
    }
    Ok(FermentResult {
        drink: input.drink.clone(),
        volume_l: input.volume_l,
        sugar_total_g: round1(input.volume_l * input.sugar_g_per_l),
        starter_ml: round1(input.volume_l * 1000.0 * spec.starter_pct / 100.0),
        ready_min_days: ready_min,
        ready_max_days: ready_max,
        progress_pct: progress,
        target_ph: spec.target_ph,
        status,
        warnings,
    })
}

pub fn result_json(r: &FermentResult) -> String {
    let warnings: Vec<String> = r.warnings.iter().map(|w| format!("\"{}\"", escape(w))).collect();
    format!(
        "{{\"drink\":\"{}\",\"volume_l\":{},\"sugar_total_g\":{},\"starter_ml\":{},\"ready_min_days\":{},\"ready_max_days\":{},\"progress_pct\":{},\"target_ph\":{},\"status\":\"{}\",\"warnings\":[{}]}}",
        escape(&r.drink), fmt_num(r.volume_l), fmt_num(r.sugar_total_g), fmt_num(r.starter_ml),
        fmt_num(r.ready_min_days), fmt_num(r.ready_max_days), fmt_num(r.progress_pct),
        fmt_num(r.target_ph), escape(&r.status), warnings.join(","))
}

pub fn result_json_pretty(r: &FermentResult) -> String {
    let warnings: Vec<String> = r.warnings.iter().map(|w| format!("\"{}\"", escape(w))).collect();
    format!(
        "{{\n  \"drink\": \"{}\",\n  \"volume_l\": {},\n  \"sugar_total_g\": {},\n  \"starter_ml\": {},\n  \"ready_min_days\": {},\n  \"ready_max_days\": {},\n  \"progress_pct\": {},\n  \"target_ph\": {},\n  \"status\": \"{}\",\n  \"warnings\": [{}]\n}}",
        escape(&r.drink), fmt_num(r.volume_l), fmt_num(r.sugar_total_g), fmt_num(r.starter_ml),
        fmt_num(r.ready_min_days), fmt_num(r.ready_max_days), fmt_num(r.progress_pct),
        fmt_num(r.target_ph), escape(&r.status),
        if warnings.is_empty() { String::new() } else { format!("\n    {}\n  ", warnings.join(",\n    ")) })
}
