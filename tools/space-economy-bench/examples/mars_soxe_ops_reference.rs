use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::env;
use std::process::ExitCode;

const FIXTURE: &str = include_str!("../../../docs/research/fixtures/mars_soxe_operating_point_v0_1.json");

fn num(v: &Value, path: &str) -> Result<f64, String> {
    v.pointer(path).and_then(Value::as_f64).ok_or_else(|| format!("missing/non-numeric {path}"))
}

fn run(fixture_text: &str, source_commit: &str) -> Result<Value, String> {
    if source_commit.len() != 40 || !source_commit.bytes().all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase()) {
        return Err("source commit must be a 40-character lowercase Git SHA-1".to_string());
    }
    let f: Value = serde_json::from_str(fixture_text).map_err(|e| e.to_string())?;
    if f["fixture_id"] != "MARS_SOXE_OPERATING_POINT_AND_ADAPTIVE_CONTROL_V0_1" {
        return Err("unexpected fixture id".to_string());
    }

    let inlet = num(&f, "/moxie_reference/inlet_mass_flow_g_h")?;
    let o2 = num(&f, "/moxie_reference/oxygen_product_g_h")?;
    let co2 = num(&f, "/moxie_reference/co2_cathode_exhaust_g_h")?;
    let co = num(&f, "/moxie_reference/co_cathode_exhaust_g_h")?;
    let inert = num(&f, "/moxie_reference/inert_exhaust_g_h")?;
    let residual = inlet - (o2 + co2 + co + inert);
    if residual.abs() > 1.0e-9 {
        return Err(format!("MOXIE mass balance failed: {residual} g/h"));
    }
    let utilization = num(&f, "/moxie_reference/reported_co2_utilization_fraction")?;
    if (utilization - 0.26).abs() > 1.0e-12 {
        return Err("published MOXIE 26% utilization anchor changed".to_string());
    }

    let crew_o2 = num(&f, "/four_crew_linear_equivalence/oxygen_demand_kg_day")?;
    let density = num(&f, "/four_crew_linear_equivalence/nssdc_mean_density_kg_m3")?;
    let feed_ratio = inlet / o2;
    let feed_kg_day = feed_ratio * crew_o2;
    let feed_m3_day = feed_kg_day / density;
    let ideal_feed = num(&f, "/four_crew_linear_equivalence/ideal_stoichiometric_feed_kg_day")?;
    let feed_to_ideal = feed_kg_day / ideal_feed;

    let densities = f["rapp_hinterman_2023"]["adaptive_control"]["density_kg_m3"]
        .as_array().ok_or("missing adaptive densities")?;
    let rpms = f["rapp_hinterman_2023"]["adaptive_control"]["rpm"]
        .as_array().ok_or("missing adaptive RPMs")?;
    if densities.len() != 3 || rpms.len() != 3 {
        return Err("adaptive regression requires three published density/RPM points".to_string());
    }
    let mean_density = densities[1].as_f64().ok_or("invalid mean density")?;
    let mean_rpm = rpms[1].as_f64().ok_or("invalid mean RPM")?;
    let mut rpm_residuals = Vec::new();
    for (d, r) in densities.iter().zip(rpms.iter()) {
        let d = d.as_f64().ok_or("invalid density")?;
        let r = r.as_f64().ok_or("invalid rpm")?;
        let estimate = mean_rpm * mean_density / d;
        let error = (estimate - r).abs();
        if error > 2.0 {
            return Err("inverse-density adaptive RPM regression mismatch".to_string());
        }
        rpm_residuals.push(error);
    }

    let iasr = num(&f, "/rapp_hinterman_2023/iasr_start_ohm_cm2")?;
    let j = num(&f, "/rapp_hinterman_2023/current_density_a_cm2")?;
    let v_start = 0.901 + 0.015 + iasr * j;
    let iasr_end = num(&f, "/rapp_hinterman_2023/iasr_end_reported_ohm_cm2")?;
    let v_end = 0.901 + 0.015 + iasr_end * j;
    let carbon_limit = num(&f, "/rapp_hinterman_2023/carbon_formation_nernst_voltage_v")?;
    let adaptive_vmax = num(&f, "/rapp_hinterman_2023/adaptive_control/cell_voltage_v/max")?;
    let fixed_2a_vmax = num(&f, "/rapp_hinterman_2023/fixed_rpm_option_2a/cell_voltage_v/max")?;
    let adaptive_margin = carbon_limit - adaptive_vmax;
    let fixed_2a_margin = carbon_limit - fixed_2a_vmax;
    if adaptive_margin < 0.05 || fixed_2a_margin <= 0.0 {
        return Err("published cell-voltage margin regression failed".to_string());
    }

    let adaptive_peak = num(&f, "/rapp_hinterman_2023/adaptive_control/total_power_kw/max")?;
    let adaptive_mean = num(&f, "/rapp_hinterman_2023/adaptive_control/total_power_kw/mean")?;
    let fixed_peak = num(&f, "/rapp_hinterman_2023/fixed_rpm_option_2b/total_power_kw/max")?;
    let fixed_mean = num(&f, "/rapp_hinterman_2023/fixed_rpm_option_2b/total_power_kw/mean")?;
    let peak_reduction = (fixed_peak - adaptive_peak) / fixed_peak;
    let mean_power_delta = (adaptive_mean - fixed_mean) / fixed_mean;
    if peak_reduction < 0.10 || mean_power_delta < 0.10 {
        return Err("published adaptive/fixed power trade-off was not preserved".to_string());
    }

    let mut digest = Sha256::new();
    digest.update(fixture_text.as_bytes());
    let fixture_sha256 = format!("{:x}", digest.finalize());

    Ok(json!({
        "result": "pass",
        "fixture_id": f["fixture_id"],
        "fixture_sha256": fixture_sha256,
        "source_commit": source_commit,
        "moxie": {
            "inlet_g_h": inlet,
            "o2_g_h": o2,
            "co2_exhaust_g_h": co2,
            "co_exhaust_g_h": co,
            "inert_g_h": inert,
            "mass_residual_g_h": residual,
            "mass_balance_pass": true,
            "reported_utilization_fraction": utilization
        },
        "four_crew_linear_equivalence": {
            "o2_demand_kg_day": crew_o2,
            "feed_kg_day": feed_kg_day,
            "feed_m3_day": feed_m3_day,
            "ideal_feed_kg_day": ideal_feed,
            "reference_to_ideal_feed_ratio": feed_to_ideal,
            "claim_ceiling": "linear_equivalence_not_full_scale_sizing"
        },
        "adaptive_control": {
            "inverse_density_rpm_residuals": rpm_residuals,
            "cell_voltage_start_formula_v": v_start,
            "cell_voltage_end_formula_v": v_end,
            "adaptive_carbon_margin_v": adaptive_margin,
            "fixed_2a_carbon_margin_v": fixed_2a_margin,
            "adaptive_peak_power_kw": adaptive_peak,
            "fixed_2b_peak_power_kw": fixed_peak,
            "adaptive_peak_reduction_fraction": peak_reduction,
            "adaptive_mean_power_kw": adaptive_mean,
            "fixed_2b_mean_power_kw": fixed_mean,
            "adaptive_mean_power_delta_fraction": mean_power_delta,
            "full_meda_series_reproduced": false
        },
        "evidence_status": {
            "moxie": "published_operating_reference",
            "rapp_hinterman": "published_simulation_regression",
            "physical_qualification": false,
            "full_meda_time_series_replay": false
        },
        "claim_ceiling": "published_operating_point_and_published_control_regression_only"
    }))
}

fn main() -> ExitCode {
    let args: Vec<String> = env::args().collect();
    let commit = args.windows(2).find(|a| a[0] == "--source-commit")
        .map(|a| a[1].as_str()).unwrap_or("unbound-local");
    match run(FIXTURE, commit) {
        Ok(receipt) => {
            println!("{}", serde_json::to_string_pretty(&receipt).unwrap());
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("mars_soxe_ops_reference: {error}");
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const SHA: &str = "0123456789012345678901234567890123456789";

    #[test]
    fn fixture_has_expected_identity_and_full_series_boundary() {
        let f: Value = serde_json::from_str(FIXTURE).unwrap();
        assert_eq!(f["fixture_id"], "MARS_SOXE_OPERATING_POINT_AND_ADAPTIVE_CONTROL_V0_1");
        assert!(f["rapp_hinterman_2023"]["source_data_status"].as_str().unwrap().contains("not_bundled"));
    }

    #[test]
    fn moxie_reference_flows_close_exactly() {
        let r = run(FIXTURE, SHA).unwrap();
        assert_eq!(r["moxie"]["mass_balance_pass"], true);
        assert_eq!(r["moxie"]["mass_residual_g_h"], 0.0);
    }

    #[test]
    fn published_moxie_utilization_is_retained() {
        let r = run(FIXTURE, SHA).unwrap();
        assert_eq!(r["moxie"]["reported_utilization_fraction"], 0.26);
    }

    #[test]
    fn four_crew_reference_feed_is_about_2279_cubic_metres_per_day() {
        let r = run(FIXTURE, SHA).unwrap();
        let v = r["four_crew_linear_equivalence"]["feed_m3_day"].as_f64().unwrap();
        assert!((v - 2278.9).abs() < 1.0);
    }

    #[test]
    fn separate_moxie_power_contexts_are_preserved() {
        let f: Value = serde_json::from_str(FIXTURE).unwrap();
        let p = &f["moxie_reference"]["power_context"];
        assert_eq!(p["production_table_compressor_w"], 106.0);
        assert_eq!(p["scale_up_discussion_compressor_w"], 120.0);
        assert_eq!(p["production_table_total_power_w"], 250.4);
        assert_eq!(p["whole_system_order_power_w"], 300.0);
    }

    #[test]
    fn adaptive_density_rpm_reference_matches() {
        let r = run(FIXTURE, SHA).unwrap();
        let errors = r["adaptive_control"]["inverse_density_rpm_residuals"].as_array().unwrap();
        assert_eq!(errors.len(), 3);
        assert!(errors.iter().all(|e| e.as_f64().unwrap() <= 2.0));
    }

    #[test]
    fn adaptive_voltage_margin_exceeds_fifty_millivolts() {
        let r = run(FIXTURE, SHA).unwrap();
        assert!(r["adaptive_control"]["adaptive_carbon_margin_v"].as_f64().unwrap() >= 0.05);
    }

    #[test]
    fn fixed_rpm_2a_near_boundary_is_retained() {
        let r = run(FIXTURE, SHA).unwrap();
        let margin = r["adaptive_control"]["fixed_2a_carbon_margin_v"].as_f64().unwrap();
        assert!(margin > 0.0 && margin < 0.02);
    }

    #[test]
    fn adaptive_control_has_lower_peak_but_higher_mean_power() {
        let r = run(FIXTURE, SHA).unwrap();
        assert!(r["adaptive_control"]["adaptive_peak_reduction_fraction"].as_f64().unwrap() > 0.13);
        assert!(r["adaptive_control"]["adaptive_mean_power_delta_fraction"].as_f64().unwrap() > 0.18);
    }

    #[test]
    fn full_meda_reproduction_is_not_claimed() {
        let r = run(FIXTURE, SHA).unwrap();
        assert_eq!(r["adaptive_control"]["full_meda_series_reproduced"], false);
        assert_eq!(r["evidence_status"]["physical_qualification"], false);
    }

    #[test]
    fn invalid_source_commit_is_rejected() {
        assert!(run(FIXTURE, "not-a-sha").is_err());
    }

    #[test]
    fn altered_moxie_mass_flow_is_rejected() {
        let mut fixture: Value = serde_json::from_str(FIXTURE).unwrap();
        fixture["moxie_reference"]["oxygen_product_g_h"] = json!(7.0);
        let mutated = serde_json::to_string(&fixture).unwrap();
        assert!(run(&mutated, SHA).is_err());
    }
}
