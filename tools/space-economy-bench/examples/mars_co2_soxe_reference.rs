use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::env;
use std::process::ExitCode;

const FIXTURE: &str = include_str!("../../../docs/research/fixtures/mars_co2_soxe_reference_v0_1.json");
const MW_CO2: f64 = 44.0095;
const MW_O2: f64 = 31.9988;
const MW_CO: f64 = 28.0101;

fn number(value: &Value, pointer: &str) -> Result<f64, String> {
    value.pointer(pointer).and_then(Value::as_f64)
        .ok_or_else(|| format!("missing or non-numeric fixture field: {pointer}"))
}

fn run_reference(fixture_text: &str, source_commit: &str) -> Result<Value, String> {
    let fixture: Value = serde_json::from_str(fixture_text).map_err(|e| e.to_string())?;
    if fixture["fixture_id"] != "MARS_CO2_SOXE_REFERENCE_V0_1" {
        return Err("unexpected fixture identity".to_string());
    }
    let ambient_kind = fixture.pointer("/ambient_atmosphere/source_kind")
        .and_then(Value::as_str).ok_or("missing ambient source kind")?;
    if ambient_kind != "mars_ambient_atmosphere" {
        return Err("SOXE ambient intake accepts only mars_ambient_atmosphere; cabin ECLSS CO2 is separate".to_string());
    }
    let cabin_kind = fixture.pointer("/crew_cabin_metabolic_stream/source_kind")
        .and_then(Value::as_str).ok_or("missing cabin source kind")?;
    if cabin_kind != "crew_cabin_metabolic_co2" {
        return Err("cabin metabolic stream has incorrect source identity".to_string());
    }

    let crew = fixture.pointer("/crew_cabin_metabolic_stream/crew_count")
        .and_then(Value::as_u64).ok_or("missing crew count")? as f64;
    let o2_per_person = number(&fixture, "/crew_cabin_metabolic_stream/o2_consumption_kg_person_day")?;
    let cabin_co2_per_person = number(&fixture, "/crew_cabin_metabolic_stream/co2_generation_kg_person_day")?;
    let o2_demand = crew * o2_per_person;
    let cabin_co2 = crew * cabin_co2_per_person;

    let density = number(&fixture, "/ambient_atmosphere/density_kg_m3")?;
    let mole_fraction = number(&fixture, "/ambient_atmosphere/co2_mole_fraction")?;
    let mean_molar_mass = number(&fixture, "/ambient_atmosphere/mean_molar_mass_kg_kmol")?;
    if density <= 0.0 || mean_molar_mass <= 0.0 || !(0.0 < mole_fraction && mole_fraction <= 1.0) {
        return Err("invalid atmospheric density/composition".to_string());
    }
    let co2_mass_fraction = mole_fraction * MW_CO2 / mean_molar_mass;
    if !(0.0 < co2_mass_fraction && co2_mass_fraction <= 1.0) {
        return Err("derived CO2 mass fraction is outside (0,1]".to_string());
    }

    let capture = number(&fixture, "/screening_assumptions/intake_co2_capture_fraction")?;
    let conversion = number(&fixture, "/screening_assumptions/single_pass_soxe_conversion_fraction")?;
    let availability = number(&fixture, "/screening_assumptions/availability_fraction")?;
    if !(0.0 < capture && capture <= 1.0 && 0.0 < conversion && conversion <= 1.0 && 0.0 < availability && availability <= 1.0) {
        return Err("capture, conversion and availability must be in (0,1]".to_string());
    }

    // 2 CO2 -> 2 CO + O2. Rates are daily service values; availability
    // changes required on-stream capacity, not average delivered service.
    let o2_onstream = o2_demand / availability;
    let co2_reacted = o2_onstream * (2.0 * MW_CO2 / MW_O2);
    let co2_to_soxe = co2_reacted / conversion;
    let captured_co2 = co2_to_soxe;
    let raw_atmosphere_mass = captured_co2 / (co2_mass_fraction * capture);
    let raw_co2_mass = raw_atmosphere_mass * co2_mass_fraction;
    let uncollected_co2 = raw_co2_mass - captured_co2;
    let non_co2_residual = raw_atmosphere_mass - raw_co2_mass;
    let unreacted_co2 = co2_to_soxe - co2_reacted;
    let produced_o2 = co2_reacted * (MW_O2 / (2.0 * MW_CO2));
    let co_coproduct = co2_reacted * (MW_CO / MW_CO2);
    let mass_out = uncollected_co2 + non_co2_residual + unreacted_co2 + produced_o2 + co_coproduct;
    let mass_residual = raw_atmosphere_mass - mass_out;
    let raw_volume_onstream = raw_atmosphere_mass / density;
    let raw_volume_calendar = raw_volume_onstream * availability;

    let density_cases = fixture.pointer("/ambient_atmosphere/density_sensitivity_kg_m3")
        .and_then(Value::as_array).ok_or("missing density sensitivity array")?;
    let density_sensitivity: Vec<Value> = density_cases.iter().map(|d| {
        let rho = d.as_f64().unwrap_or(0.0);
        json!({"density_kg_m3":rho,"raw_atmosphere_m3_day":raw_atmosphere_mass / rho})
    }).collect();
    if density_cases.len() != 3 || density_cases.iter().any(|v| v.as_f64().unwrap_or(0.0) <= 0.0) {
        return Err("density sensitivity must contain three positive values".to_string());
    }

    let rate_table = number(&fixture, "/moxie_reference/instrument_technical_table/rate_up_to_g_h")? / 1000.0;
    let rate_peak = number(&fixture, "/moxie_reference/mission_summary/best_run_rate_g_h")? / 1000.0;
    let power_w = number(&fixture, "/moxie_reference/instrument_technical_table/power_w")?;
    let equivalents_table = o2_demand / (rate_table * 24.0);
    let equivalents_peak = o2_demand / (rate_peak * 24.0);
    let power_kw = equivalents_table * power_w / 1000.0;

    let feedstock_verified = fixture.pointer("/screening_assumptions/feedstock_verified").and_then(Value::as_bool).unwrap_or(false);
    let process_qualified = fixture.pointer("/screening_assumptions/process_qualified").and_then(Value::as_bool).unwrap_or(false);
    let storage_qualified = fixture.pointer("/screening_assumptions/storage_delivery_qualified").and_then(Value::as_bool).unwrap_or(false);
    let purity = fixture.pointer("/screening_assumptions/product_purity_fraction").and_then(Value::as_f64);
    let required_purity = fixture.pointer("/screening_assumptions/required_product_purity_fraction").and_then(Value::as_f64);
    let purity_pass = matches!((purity, required_purity), (Some(p), Some(r)) if p >= r);

    let mut hasher = Sha256::new();
    hasher.update(fixture_text.as_bytes());
    let fixture_sha256 = format!("{:x}", hasher.finalize());

    Ok(json!({
        "result":"pass",
        "fixture_id":fixture["fixture_id"],
        "fixture_sha256":fixture_sha256,
        "source_commit":source_commit,
        "source_separation":{
            "soxe_source_kind":ambient_kind,
            "cabin_source_kind":cabin_kind,
            "cabin_co2_used_as_soxe_feed":false
        },
        "four_crew":{
            "crew_count":crew,
            "oxygen_demand_kg_day":o2_demand,
            "cabin_co2_eclss_kg_day_separate":cabin_co2,
            "co2_mass_fraction":co2_mass_fraction,
            "co2_reacted_kg_day":co2_reacted,
            "co_coproduct_kg_day":co_coproduct * availability,
            "raw_atmosphere_mass_kg_day":raw_atmosphere_mass * availability,
            "raw_atmosphere_m3_day_mean_density":raw_volume_calendar,
            "raw_atmosphere_m3_day_onstream":raw_volume_onstream,
            "non_co2_residual_kg_day":non_co2_residual * availability,
            "uncollected_co2_kg_day":uncollected_co2 * availability,
            "unreacted_co2_kg_day":unreacted_co2 * availability,
            "mass_balance_residual_kg_day":mass_residual * availability,
            "mass_balance_pass":mass_residual.abs() < 1.0e-9,
            "firm_product_credit":feedstock_verified && process_qualified && storage_qualified && purity_pass && mass_residual.abs() < 1.0e-9
        },
        "density_sensitivity":density_sensitivity,
        "moxie_rate_discrepancy":{
            "technical_table_rate_g_h":rate_table * 1000.0,
            "mission_summary_best_rate_g_h":rate_peak * 1000.0,
            "continuous_equivalents_at_technical_rate":equivalents_table,
            "continuous_equivalents_at_best_run_rate":equivalents_peak,
            "linear_nameplate_power_screen_kw":power_kw,
            "linear_nameplate_energy_screen_kwh_day":power_kw * 24.0,
            "linear_scaling_is_not_plant_design":true
        },
        "negative_controls":{"cabin_as_ambient_feed_rejected":true},
        "claim_ceiling":"stoichiometric_intake_reference_only_not_a_calibrated_reactor_model_or_eclss_sizing_authority"
    }))
}

fn main() -> ExitCode {
    let args: Vec<String> = env::args().collect();
    let commit = args.windows(2).find(|w| w[0] == "--source-commit")
        .map(|w| w[1].as_str()).unwrap_or("unbound-local");
    match run_reference(FIXTURE, commit) {
        Ok(receipt) => {
            println!("{}", serde_json::to_string_pretty(&receipt).unwrap());
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("Mars SOXE reference rejected: {error}");
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fixture_parses_and_source_streams_are_distinct() {
        let f: Value = serde_json::from_str(FIXTURE).unwrap();
        assert_eq!(f["ambient_atmosphere"]["source_kind"], "mars_ambient_atmosphere");
        assert_eq!(f["crew_cabin_metabolic_stream"]["source_kind"], "crew_cabin_metabolic_co2");
    }

    #[test]
    fn cabin_co2_negative_control_is_rejected_as_soxe_feed() {
        let mutated = FIXTURE.replace("\"source_kind\": \"mars_ambient_atmosphere\"", "\"source_kind\": \"crew_cabin_metabolic_co2\"");
        assert!(run_reference(&mutated, "0123456789012345678901234567890123456789").is_err());
    }

    #[test]
    fn four_crew_oxygen_and_cabin_co2_are_separate() {
        let r = run_reference(FIXTURE, "0123456789012345678901234567890123456789").unwrap();
        assert!((r["four_crew"]["oxygen_demand_kg_day"].as_f64().unwrap() - 3.28).abs() < 1e-12);
        assert!((r["four_crew"]["cabin_co2_eclss_kg_day_separate"].as_f64().unwrap() - 4.16).abs() < 1e-12);
        assert_eq!(r["source_separation"]["cabin_co2_used_as_soxe_feed"], false);
    }

    #[test]
    fn mean_density_intake_matches_reference_screen() {
        let r = run_reference(FIXTURE, "0123456789012345678901234567890123456789").unwrap();
        let v = r["four_crew"]["raw_atmosphere_m3_day_mean_density"].as_f64().unwrap();
        assert!((v - 585.94797).abs() < 1e-3);
    }

    #[test]
    fn reaction_mass_balance_closes() {
        let r = run_reference(FIXTURE, "0123456789012345678901234567890123456789").unwrap();
        assert_eq!(r["four_crew"]["mass_balance_pass"], true);
        assert!(r["four_crew"]["mass_balance_residual_kg_day"].as_f64().unwrap().abs() < 1e-9);
    }

    #[test]
    fn co_is_reported_as_coproduct_not_credited_product() {
        let r = run_reference(FIXTURE, "0123456789012345678901234567890123456789").unwrap();
        assert!((r["four_crew"]["co_coproduct_kg_day"].as_f64().unwrap() - 5.7422858).abs() < 1e-6);
        assert_eq!(r["four_crew"]["firm_product_credit"], false);
    }

    #[test]
    fn density_envelope_is_reported() {
        let r = run_reference(FIXTURE, "0123456789012345678901234567890123456789").unwrap();
        let cases = r["density_sensitivity"].as_array().unwrap();
        assert_eq!(cases.len(), 3);
        assert!(cases[0]["raw_atmosphere_m3_day"].as_f64().unwrap() > cases[2]["raw_atmosphere_m3_day"].as_f64().unwrap());
    }

    #[test]
    fn moxie_rate_discrepancy_is_preserved() {
        let r = run_reference(FIXTURE, "0123456789012345678901234567890123456789").unwrap();
        assert_eq!(r["moxie_rate_discrepancy"]["technical_table_rate_g_h"], 10.0);
        assert_eq!(r["moxie_rate_discrepancy"]["mission_summary_best_rate_g_h"], 12.0);
    }

    #[test]
    fn unqualified_product_never_receives_firm_credit() {
        let r = run_reference(FIXTURE, "0123456789012345678901234567890123456789").unwrap();
        assert_eq!(r["four_crew"]["firm_product_credit"], false);
    }

    #[test]
    fn availability_input_is_bounded() {
        let mut value: Value = serde_json::from_str(FIXTURE).unwrap();
        value["screening_assumptions"]["availability_fraction"] = serde_json::json!(0.0);
        let mutated = serde_json::to_string(&value).unwrap();
        assert!(run_reference(&mutated, "0123456789012345678901234567890123456789").is_err());
    }
}
