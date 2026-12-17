use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::env;
use std::process::ExitCode;

const FIXTURE: &str = include_str!("../../../docs/research/fixtures/mars_oxygen_architecture_comparison_v0_1.json");

fn n(v: &Value, p: &str) -> Result<f64, String> {
    v.pointer(p).and_then(Value::as_f64).ok_or_else(|| format!("missing/non-numeric {p}"))
}

fn run(text: &str, commit: &str) -> Result<Value, String> {
    if commit.len() != 40 || !commit.bytes().all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase()) {
        return Err("source commit must be a lowercase 40-character SHA-1".into());
    }
    let f: Value = serde_json::from_str(text).map_err(|e| e.to_string())?;
    if f["fixture_id"] != "MARS_OXYGEN_ARCHITECTURE_COMPARISON_V0_1" {
        return Err("unexpected architecture fixture id".into());
    }
    let mo = &f["ambient_isru_candidates"][0];
    let inlet = n(mo, "/operating_point/mars_feed_g_h")?;
    let out = n(mo, "/operating_point/oxygen_g_h")?
        + n(mo, "/operating_point/co2_exhaust_g_h")?
        + n(mo, "/operating_point/co_exhaust_g_h")?
        + n(mo, "/operating_point/inert_g_h")?;
    let residual = inlet - out;
    if residual.abs() > 1.0e-9 { return Err("MOXIE flow closure failed".into()); }

    let plasma = &f["ambient_isru_candidates"][2];
    let plasma_power_w = n(plasma, "/power_boundary/power_w")?;
    let plasma_o2_g_h = n(plasma, "/operating_point/oxygen_g_h")?;
    let plasma_specific = plasma_power_w / 1000.0 / (plasma_o2_g_h / 1000.0);
    let plasma_reported = n(plasma, "/reported_specific_energy_kwh_kg_o2")?;
    if (plasma_specific - 13.1578947368).abs() > 1.0e-8 || (plasma_specific - plasma_reported).abs() > 0.2 {
        return Err("plasma reported-boundary energy screen mismatch".into());
    }
    let nox = n(plasma, "/operating_point/nox_g_h")?;
    if nox <= 0.0 || (nox - plasma_o2_g_h).abs() < 1.0e-9 {
        return Err("plasma coproduct must remain distinct from oxygen".into());
    }

    let rapp = &f["ambient_isru_candidates"][3];
    let mean_specific = n(rapp, "/power_boundary/mean_power_kw")? / n(rapp, "/operating_point/oxygen_kg_h")?;
    let peak_specific = n(rapp, "/power_boundary/peak_power_kw")? / n(rapp, "/operating_point/oxygen_kg_h")?;
    if (mean_specific - 8.05).abs() > 1.0e-9 || (peak_specific - 8.1333333333).abs() > 1.0e-8 {
        return Err("Rapp-Hinterman full-system screen mismatch".into());
    }

    let compressor = &f["subsystem_and_separate_service_references"][0];
    let measured = n(compressor, "/operating_point/measured_single_stage_efficiency_fraction_approx")?;
    let projected = n(compressor, "/operating_point/optimized_model_efficiency_fraction_up_to")?;
    if measured != 0.35 || projected != 0.74 {
        return Err("compressor measured/model evidence split changed".into());
    }
    let cabin = &f["subsystem_and_separate_service_references"][1];
    if cabin["id"] != "cabin_soce_cfr" || !cabin["pathway"].as_str().unwrap_or("").contains("crew cabin") {
        return Err("cabin regenerative path must remain separate".into());
    }

    for candidate in f["ambient_isru_candidates"].as_array().ok_or("missing ambient candidates")? {
        if candidate["evidence_class"].as_str().unwrap_or("").is_empty() ||
           candidate["boundary_includes"].as_str().unwrap_or("").is_empty() {
            return Err("every ambient candidate requires evidence class and boundary".into());
        }
    }
    let policy = &f["acceptance_policy"];
    for key in [
        "do_not_scalar_rank_unmatched_boundaries",
        "do_not_convert_compressor_efficiency_to_system_o2_efficiency",
        "do_not_credit_nox_as_oxygen",
        "do_not_treat_cabin_co2_as_ambient_mars_feed",
        "do_not_treat_projected_soce_cfr_conversion_as_measured_oxygen_recovery",
        "do_not_treat_2023_model_as_full_meda_replay",
        "unknown_system_loads_remain_unknown_not_zero"
    ] {
        if policy[key] != true { return Err(format!("required acceptance policy disabled: {key}")); }
    }

    let mut hasher = Sha256::new();
    hasher.update(text.as_bytes());
    let digest = format!("{:x}", hasher.finalize());
    Ok(json!({
        "result":"pass",
        "fixture_id":f["fixture_id"],
        "fixture_sha256":digest,
        "source_commit":commit,
        "moxie":{"mass_balance_residual_g_h":residual,"mass_balance_pass":true},
        "plasma":{"specific_energy_kwh_kg_reported_boundary":plasma_specific,"reported_rounded_kwh_kg":plasma_reported,"nox_is_not_o2":true},
        "rapp_hinterman":{"mean_specific_energy_kwh_kg":mean_specific,"peak_specific_energy_kwh_kg":peak_specific,"evidence_class":"published_simulation"},
        "compressor":{"measured_efficiency_fraction":measured,"modeled_optimized_efficiency_fraction":projected},
        "comparison":{"no_global_scalar_winner":true,"all_candidates_boundary_qualified":true},
        "evidence":{"physical_qualification":false,"full_meda_replay":false},
        "claim_ceiling":"source_bounded_reported_boundary_screens_only_no_matched_system_winner"
    }))
}

fn main() -> ExitCode {
    let args: Vec<String> = env::args().collect();
    let commit = args.windows(2).find(|w| w[0] == "--source-commit").map(|w| w[1].as_str()).unwrap_or("unbound-local");
    match run(FIXTURE, commit) {
        Ok(r) => { println!("{}", serde_json::to_string_pretty(&r).unwrap()); ExitCode::SUCCESS }
        Err(e) => { eprintln!("mars_oxygen_architecture_reference: {e}"); ExitCode::FAILURE }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const SHA: &str = "0123456789012345678901234567890123456789";

    #[test]
    fn fixture_identity_and_sources_present() {
        let f: Value = serde_json::from_str(FIXTURE).unwrap();
        assert_eq!(f["fixture_id"], "MARS_OXYGEN_ARCHITECTURE_COMPARISON_V0_1");
        assert_eq!(f["ambient_isru_candidates"].as_array().unwrap().len(), 4);
    }
    #[test]
    fn moxie_flows_close() { assert_eq!(run(FIXTURE, SHA).unwrap()["moxie"]["mass_balance_pass"], true); }
    #[test]
    fn plasma_screen_is_about_13_16_kwh_per_kg() {
        let r = run(FIXTURE, SHA).unwrap();
        assert!((r["plasma"]["specific_energy_kwh_kg_reported_boundary"].as_f64().unwrap()-13.1578947368).abs()<1e-8);
    }
    #[test]
    fn plasma_nox_is_never_credited_as_oxygen() { assert_eq!(run(FIXTURE, SHA).unwrap()["plasma"]["nox_is_not_o2"], true); }
    #[test]
    fn rapp_mean_screen_is_8_05() {
        let actual = run(FIXTURE, SHA).unwrap()["rapp_hinterman"]["mean_specific_energy_kwh_kg"]
            .as_f64()
            .unwrap();
        assert!(
            (actual - 8.05).abs() < 1.0e-9,
            "mean specific energy {actual} differs from the 8.05 kWh/kg reference"
        );
    }
    #[test]
    fn compressor_measurement_and_projection_are_distinct() {
        let r=run(FIXTURE,SHA).unwrap();
        assert_eq!(r["compressor"]["measured_efficiency_fraction"],0.35);
        assert_eq!(r["compressor"]["modeled_optimized_efficiency_fraction"],0.74);
    }
    #[test]
    fn cabin_recovery_is_separate_from_ambient_isru() { assert_eq!(run(FIXTURE,SHA).unwrap()["comparison"]["no_global_scalar_winner"],true); }
    #[test]
    fn unmatched_boundaries_cannot_be_scalar_ranked() {
        let mut f:Value=serde_json::from_str(FIXTURE).unwrap();
        f["acceptance_policy"]["do_not_scalar_rank_unmatched_boundaries"]=json!(false);
        assert!(run(&serde_json::to_string(&f).unwrap(),SHA).is_err());
    }
    #[test]
    fn source_commit_must_be_valid() { assert!(run(FIXTURE,"invalid").is_err()); }
    #[test]
    fn physical_qualification_is_not_claimed() { assert_eq!(run(FIXTURE,SHA).unwrap()["evidence"]["physical_qualification"],false); }
}
