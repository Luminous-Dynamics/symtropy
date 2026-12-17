//! Evidence-gated admission of candidate Mars repair/restoration routes.
//!
//! This is a deterministic reference contract, not a planner, factory scheduler,
//! robot controller, reliability model, repair authority, or physical certification.

use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum EvidenceStatus {
    VerifiedPass,
    VerifiedFail,
    Indeterminate,
    Stale,
    Revoked,
    Conflicted,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct EvidenceRecord {
    pub evidence_id: String,
    pub status: EvidenceStatus,
    pub subject_id: String,
    pub subject_revision: String,
    pub scope_id: String,
    pub sha256: String,
    pub issuer_org_id: String,
    pub verifier_org_id: String,
    pub independence_attestation_ref: String,
    pub reviewed_at_mars_sol: u64,
    pub valid_from_mars_sol: u64,
    pub valid_until_mars_sol: u64,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SupplyOrigin {
    InSitu,
    Imported,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SupplyNeed {
    pub inventory_key: String,
    pub quantity: u64,
    pub mass_g: u64,
    pub origin: SupplyOrigin,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ImportedSpareRoute {
    pub stock_key: String,
    pub supplier_lot_id: String,
    pub supplier_evidence: EvidenceRecord,
    pub part_acceptance_evidence: EvidenceRecord,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct LocalManufactureRoute {
    pub machine_id: String,
    pub machine_configuration_revision: String,
    pub process_id: String,
    pub recipe_revision: String,
    pub environment_profile: String,
    pub material_lot_id: String,
    pub material_grade: String,
    pub material_mass_g: u64,
    pub material_origin: SupplyOrigin,
    pub machine_capability_evidence: EvidenceRecord,
    pub process_qualification_evidence: EvidenceRecord,
    pub material_lot_evidence: EvidenceRecord,
    pub part_acceptance_evidence: EvidenceRecord,
    pub consumables: Vec<SupplyNeed>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum SourceRoute {
    ImportedSpare(ImportedSpareRoute),
    LocalManufacture(LocalManufactureRoute),
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CurrentAssetState {
    pub asset_id: String,
    pub asset_revision: String,
    pub component_id: String,
    pub component_revision: String,
    pub as_of_mars_sol: u64,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RepairPlan {
    pub route_id: String,
    pub asset_id: String,
    pub asset_revision_before: String,
    pub asset_revision_after: String,
    pub component_id: String,
    pub component_revision_before: String,
    pub component_revision_after: String,
    pub part_id: String,
    pub part_revision: String,
    pub part_mass_g: u64,
    pub repair_procedure_id: String,
    pub required_tools: Vec<String>,
    pub inspection_profile_id: String,
    pub post_repair_test_id: String,
    pub energy_wh: u64,
    pub robot_minutes: u64,
    pub elapsed_minutes: u64,
    pub source: SourceRoute,
    pub repair_receipt: EvidenceRecord,
    pub post_repair_test: EvidenceRecord,
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct ResourceState {
    /// Inventory quantities are keyed by immutable lot/part/consumable identifiers.
    pub items: BTreeMap<String, u64>,
    pub available_tools: BTreeSet<String>,
    pub available_machines: BTreeSet<String>,
    pub available_inspection_profiles: BTreeSet<String>,
    pub available_energy_wh: u64,
    pub available_robot_minutes: u64,
    pub available_elapsed_minutes: u64,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Disposition {
    QualifiedLocalRestorationCandidate,
    QualifiedImportedSpareCandidate,
    UnqualifiedRoute,
    ResourceInfeasible,
    InsufficientEvidence,
}

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum Reason {
    AssetIdentityMismatch,
    AssetRevisionMismatch,
    ComponentIdentityMismatch,
    ComponentRevisionMismatch,
    InvalidRevisionTransition,
    MissingRouteIdentity,
    MissingEvidenceIdentity,
    DuplicateEvidenceId,
    InvalidEvidenceDigest,
    EvidenceSubjectMismatch,
    EvidenceRevisionMismatch,
    EvidenceScopeMismatch,
    EvidenceNotCurrent,
    InvalidEvidenceWindow,
    ReviewerNotIndependent,
    EvidenceNotVerified,
    VerifiedNegativeEvidence,
    MachineUnavailable,
    ToolUnavailable,
    InspectionUnavailable,
    PartNotInInventory,
    StockIdentityMismatch,
    MaterialLotUnavailable,
    ConsumableUnavailable,
    EnergyBudgetExceeded,
    RobotTimeBudgetExceeded,
    ElapsedTimeBudgetExceeded,
    MassAccountingOverflow,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Evaluation {
    pub disposition: Disposition,
    pub reasons: Vec<Reason>,
    pub imported_mass_g: u64,
    pub required_energy_wh: u64,
    pub required_robot_minutes: u64,
    pub required_elapsed_minutes: u64,
}

fn nonempty(value: &str) -> bool {
    !value.trim().is_empty()
}

fn is_sha256(value: &str) -> bool {
    value.len() == 64
        && value
            .bytes()
            .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
}

fn validate_evidence(
    evidence: &EvidenceRecord,
    expected_subject: &str,
    expected_revision: &str,
    expected_scope: &str,
    as_of_mars_sol: u64,
    seen_ids: &mut BTreeSet<String>,
    reasons: &mut BTreeSet<Reason>,
    hard_unqualified: &mut bool,
    insufficient: &mut bool,
) {
    let mut metadata_valid = true;

    if !nonempty(&evidence.evidence_id) {
        reasons.insert(Reason::MissingEvidenceIdentity);
        metadata_valid = false;
    } else if !seen_ids.insert(evidence.evidence_id.clone()) {
        reasons.insert(Reason::DuplicateEvidenceId);
        metadata_valid = false;
    }

    if !is_sha256(&evidence.sha256) {
        reasons.insert(Reason::InvalidEvidenceDigest);
        metadata_valid = false;
    }
    if !nonempty(&evidence.issuer_org_id)
        || !nonempty(&evidence.verifier_org_id)
        || !nonempty(&evidence.independence_attestation_ref)
        || evidence.issuer_org_id == evidence.verifier_org_id
    {
        reasons.insert(Reason::ReviewerNotIndependent);
        metadata_valid = false;
    }
    if evidence.subject_id != expected_subject {
        reasons.insert(Reason::EvidenceSubjectMismatch);
        metadata_valid = false;
    }
    if evidence.subject_revision != expected_revision {
        reasons.insert(Reason::EvidenceRevisionMismatch);
        metadata_valid = false;
    }
    if evidence.scope_id != expected_scope {
        reasons.insert(Reason::EvidenceScopeMismatch);
        metadata_valid = false;
    }
    if evidence.valid_from_mars_sol > evidence.valid_until_mars_sol
        || evidence.reviewed_at_mars_sol < evidence.valid_from_mars_sol
        || evidence.reviewed_at_mars_sol > evidence.valid_until_mars_sol
    {
        reasons.insert(Reason::InvalidEvidenceWindow);
        metadata_valid = false;
    } else if evidence.reviewed_at_mars_sol > as_of_mars_sol
        || as_of_mars_sol < evidence.valid_from_mars_sol
        || as_of_mars_sol > evidence.valid_until_mars_sol
    {
        reasons.insert(Reason::EvidenceNotCurrent);
        metadata_valid = false;
    }

    if !metadata_valid {
        *insufficient = true;
        return;
    }

    match evidence.status {
        EvidenceStatus::VerifiedPass => {}
        EvidenceStatus::VerifiedFail => {
            reasons.insert(Reason::VerifiedNegativeEvidence);
            *hard_unqualified = true;
        }
        EvidenceStatus::Indeterminate
        | EvidenceStatus::Stale
        | EvidenceStatus::Revoked
        | EvidenceStatus::Conflicted => {
            reasons.insert(Reason::EvidenceNotVerified);
            *insufficient = true;
        }
    }
}

fn validate_common_identity(
    current: &CurrentAssetState,
    plan: &RepairPlan,
    reasons: &mut BTreeSet<Reason>,
    hard_unqualified: &mut bool,
    insufficient: &mut bool,
) {
    if !nonempty(&plan.route_id)
        || !nonempty(&plan.asset_id)
        || !nonempty(&plan.component_id)
        || !nonempty(&plan.part_id)
        || !nonempty(&plan.part_revision)
        || !nonempty(&plan.repair_procedure_id)
        || !nonempty(&plan.inspection_profile_id)
        || !nonempty(&plan.post_repair_test_id)
        || plan.part_mass_g == 0
    {
        reasons.insert(Reason::MissingRouteIdentity);
        *insufficient = true;
    }
    if current.asset_id != plan.asset_id {
        reasons.insert(Reason::AssetIdentityMismatch);
        *hard_unqualified = true;
    }
    if current.asset_revision != plan.asset_revision_before {
        reasons.insert(Reason::AssetRevisionMismatch);
        *hard_unqualified = true;
    }
    if current.component_id != plan.component_id {
        reasons.insert(Reason::ComponentIdentityMismatch);
        *hard_unqualified = true;
    }
    if current.component_revision != plan.component_revision_before {
        reasons.insert(Reason::ComponentRevisionMismatch);
        *hard_unqualified = true;
    }
    if !nonempty(&plan.asset_revision_after)
        || !nonempty(&plan.component_revision_after)
        || plan.asset_revision_after == plan.asset_revision_before
        || plan.component_revision_after == plan.component_revision_before
    {
        reasons.insert(Reason::InvalidRevisionTransition);
        *hard_unqualified = true;
    }
}

fn add_imported_mass(
    total: &mut u64,
    mass_g: u64,
    reasons: &mut BTreeSet<Reason>,
    insufficient: &mut bool,
) {
    match total.checked_add(mass_g) {
        Some(value) => *total = value,
        None => {
            reasons.insert(Reason::MassAccountingOverflow);
            *insufficient = true;
        }
    }
}

fn validate_common_resources(
    plan: &RepairPlan,
    resources: &ResourceState,
    reasons: &mut BTreeSet<Reason>,
    infeasible: &mut bool,
) {
    if plan.energy_wh > resources.available_energy_wh {
        reasons.insert(Reason::EnergyBudgetExceeded);
        *infeasible = true;
    }
    if plan.robot_minutes > resources.available_robot_minutes {
        reasons.insert(Reason::RobotTimeBudgetExceeded);
        *infeasible = true;
    }
    if plan.elapsed_minutes > resources.available_elapsed_minutes {
        reasons.insert(Reason::ElapsedTimeBudgetExceeded);
        *infeasible = true;
    }
    if !resources
        .available_inspection_profiles
        .contains(&plan.inspection_profile_id)
    {
        reasons.insert(Reason::InspectionUnavailable);
        *infeasible = true;
    }
    for tool in &plan.required_tools {
        if !resources.available_tools.contains(tool) {
            reasons.insert(Reason::ToolUnavailable);
            *infeasible = true;
        }
    }
}

fn validate_repair_and_requalification(
    plan: &RepairPlan,
    current: &CurrentAssetState,
    seen_ids: &mut BTreeSet<String>,
    reasons: &mut BTreeSet<Reason>,
    hard_unqualified: &mut bool,
    insufficient: &mut bool,
) {
    let repair_scope = format!(
        "repair:{}:{}:{}->{}",
        plan.repair_procedure_id,
        plan.component_id,
        plan.component_revision_before,
        plan.component_revision_after
    );
    validate_evidence(
        &plan.repair_receipt,
        &plan.asset_id,
        &plan.asset_revision_after,
        &repair_scope,
        current.as_of_mars_sol,
        seen_ids,
        reasons,
        hard_unqualified,
        insufficient,
    );

    let test_scope = format!("system-test:{}", plan.post_repair_test_id);
    validate_evidence(
        &plan.post_repair_test,
        &plan.asset_id,
        &plan.asset_revision_after,
        &test_scope,
        current.as_of_mars_sol,
        seen_ids,
        reasons,
        hard_unqualified,
        insufficient,
    );
}

/// Evaluate one declared route. The evaluator is read-only: it does not consume
/// inventory, dispatch machines, perform repair, or authorize physical actions.
pub fn evaluate_restoration(
    current: &CurrentAssetState,
    plan: &RepairPlan,
    resources: &ResourceState,
) -> Evaluation {
    let mut reasons = BTreeSet::new();
    let mut seen_ids = BTreeSet::new();
    let mut hard_unqualified = false;
    let mut insufficient = false;
    let mut infeasible = false;
    let mut imported_mass_g = 0;

    validate_common_identity(
        current,
        plan,
        &mut reasons,
        &mut hard_unqualified,
        &mut insufficient,
    );
    validate_common_resources(plan, resources, &mut reasons, &mut infeasible);

    let part_acceptance_scope = format!("part-acceptance:{}", plan.inspection_profile_id);

    match &plan.source {
        SourceRoute::ImportedSpare(route) => {
            if !nonempty(&route.stock_key) || !nonempty(&route.supplier_lot_id) {
                reasons.insert(Reason::MissingRouteIdentity);
                insufficient = true;
            }
            let expected_stock_key = format!(
                "part:{}@{}@{}",
                plan.part_id, plan.part_revision, route.supplier_lot_id
            );
            if route.stock_key != expected_stock_key {
                reasons.insert(Reason::StockIdentityMismatch);
                hard_unqualified = true;
            }
            if resources.items.get(&route.stock_key).copied().unwrap_or(0) == 0 {
                reasons.insert(Reason::PartNotInInventory);
                infeasible = true;
            }
            validate_evidence(
                &route.supplier_evidence,
                &route.supplier_lot_id,
                &plan.part_revision,
                &format!("supplier-lot:{}", plan.part_id),
                current.as_of_mars_sol,
                &mut seen_ids,
                &mut reasons,
                &mut hard_unqualified,
                &mut insufficient,
            );
            validate_evidence(
                &route.part_acceptance_evidence,
                &plan.part_id,
                &plan.part_revision,
                &part_acceptance_scope,
                current.as_of_mars_sol,
                &mut seen_ids,
                &mut reasons,
                &mut hard_unqualified,
                &mut insufficient,
            );
            add_imported_mass(
                &mut imported_mass_g,
                plan.part_mass_g,
                &mut reasons,
                &mut insufficient,
            );
        }
        SourceRoute::LocalManufacture(route) => {
            if !nonempty(&route.machine_id)
                || !nonempty(&route.machine_configuration_revision)
                || !nonempty(&route.process_id)
                || !nonempty(&route.recipe_revision)
                || !nonempty(&route.environment_profile)
                || !nonempty(&route.material_lot_id)
                || !nonempty(&route.material_grade)
                || route.material_mass_g == 0
            {
                reasons.insert(Reason::MissingRouteIdentity);
                insufficient = true;
            }
            if !resources.available_machines.contains(&route.machine_id) {
                reasons.insert(Reason::MachineUnavailable);
                infeasible = true;
            }
            let material_key = format!("material:{}", route.material_lot_id);
            if resources.items.get(&material_key).copied().unwrap_or(0) < route.material_mass_g {
                reasons.insert(Reason::MaterialLotUnavailable);
                infeasible = true;
            }
            if route.material_origin == SupplyOrigin::Imported {
                add_imported_mass(
                    &mut imported_mass_g,
                    route.material_mass_g,
                    &mut reasons,
                    &mut insufficient,
                );
            }
            let machine_scope = format!(
                "machine-capability:{}:{}:{}",
                route.process_id, route.material_grade, route.environment_profile
            );
            validate_evidence(
                &route.machine_capability_evidence,
                &route.machine_id,
                &route.machine_configuration_revision,
                &machine_scope,
                current.as_of_mars_sol,
                &mut seen_ids,
                &mut reasons,
                &mut hard_unqualified,
                &mut insufficient,
            );
            let process_scope = format!(
                "process-qualification:{}:{}:{}:{}",
                route.machine_id,
                route.machine_configuration_revision,
                route.material_grade,
                route.environment_profile
            );
            validate_evidence(
                &route.process_qualification_evidence,
                &route.process_id,
                &route.recipe_revision,
                &process_scope,
                current.as_of_mars_sol,
                &mut seen_ids,
                &mut reasons,
                &mut hard_unqualified,
                &mut insufficient,
            );
            let material_scope = format!("material-grade:{}:{}", plan.part_id, route.process_id);
            validate_evidence(
                &route.material_lot_evidence,
                &route.material_lot_id,
                &route.material_grade,
                &material_scope,
                current.as_of_mars_sol,
                &mut seen_ids,
                &mut reasons,
                &mut hard_unqualified,
                &mut insufficient,
            );
            validate_evidence(
                &route.part_acceptance_evidence,
                &plan.part_id,
                &plan.part_revision,
                &part_acceptance_scope,
                current.as_of_mars_sol,
                &mut seen_ids,
                &mut reasons,
                &mut hard_unqualified,
                &mut insufficient,
            );
            for need in &route.consumables {
                if !nonempty(&need.inventory_key) || need.quantity == 0 || need.mass_g == 0 {
                    reasons.insert(Reason::MissingRouteIdentity);
                    insufficient = true;
                    continue;
                }
                if resources
                    .items
                    .get(&need.inventory_key)
                    .copied()
                    .unwrap_or(0)
                    < need.quantity
                {
                    reasons.insert(Reason::ConsumableUnavailable);
                    infeasible = true;
                }
                if need.origin == SupplyOrigin::Imported {
                    add_imported_mass(
                        &mut imported_mass_g,
                        need.mass_g,
                        &mut reasons,
                        &mut insufficient,
                    );
                }
            }
        }
    }

    validate_repair_and_requalification(
        plan,
        current,
        &mut seen_ids,
        &mut reasons,
        &mut hard_unqualified,
        &mut insufficient,
    );

    let disposition = if hard_unqualified {
        Disposition::UnqualifiedRoute
    } else if insufficient {
        Disposition::InsufficientEvidence
    } else if infeasible {
        Disposition::ResourceInfeasible
    } else {
        match &plan.source {
            SourceRoute::ImportedSpare(_) => Disposition::QualifiedImportedSpareCandidate,
            SourceRoute::LocalManufacture(_) => Disposition::QualifiedLocalRestorationCandidate,
        }
    };

    Evaluation {
        disposition,
        reasons: reasons.into_iter().collect(),
        imported_mass_g,
        required_energy_wh: plan.energy_wh,
        required_robot_minutes: plan.robot_minutes,
        required_elapsed_minutes: plan.elapsed_minutes,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const NOW: u64 = 100;

    fn evidence(id: &str, subject: &str, revision: &str, scope: &str) -> EvidenceRecord {
        EvidenceRecord {
            evidence_id: id.to_string(),
            status: EvidenceStatus::VerifiedPass,
            subject_id: subject.to_string(),
            subject_revision: revision.to_string(),
            scope_id: scope.to_string(),
            sha256: "a".repeat(64),
            issuer_org_id: "independent-producer".to_string(),
            verifier_org_id: "independent-reviewer".to_string(),
            independence_attestation_ref: "attestation-1".to_string(),
            reviewed_at_mars_sol: 90,
            valid_from_mars_sol: 50,
            valid_until_mars_sol: 150,
        }
    }

    fn current() -> CurrentAssetState {
        CurrentAssetState {
            asset_id: "district-pump-1".to_string(),
            asset_revision: "asset-r4".to_string(),
            component_id: "valve-seat-1".to_string(),
            component_revision: "component-r1".to_string(),
            as_of_mars_sol: NOW,
        }
    }

    fn local_plan() -> RepairPlan {
        let part_id = "valve-seat-replacement";
        let part_revision = "part-r2";
        let machine_id = "mill-1";
        let machine_revision = "mill-config-r3";
        let process_id = "precision-milling";
        let material_grade = "316L-qualified";
        let environment = "ambient-controlled";
        let inspection = "dimensional-plus-material";
        let procedure = "replace-valve-seat";
        let after_asset = "asset-r5";
        let after_component = "component-r2";
        let repair_scope = format!(
            "repair:{}:{}:{}->{}",
            procedure, "valve-seat-1", "component-r1", after_component
        );

        RepairPlan {
            route_id: "route-local-1".to_string(),
            asset_id: "district-pump-1".to_string(),
            asset_revision_before: "asset-r4".to_string(),
            asset_revision_after: after_asset.to_string(),
            component_id: "valve-seat-1".to_string(),
            component_revision_before: "component-r1".to_string(),
            component_revision_after: after_component.to_string(),
            part_id: part_id.to_string(),
            part_revision: part_revision.to_string(),
            part_mass_g: 280,
            repair_procedure_id: procedure.to_string(),
            required_tools: vec![
                "fixture-valve-seat".to_string(),
                "metrology-kit".to_string(),
            ],
            inspection_profile_id: inspection.to_string(),
            post_repair_test_id: "pressure-hold-acceptance".to_string(),
            energy_wh: 420,
            robot_minutes: 55,
            elapsed_minutes: 95,
            source: SourceRoute::LocalManufacture(LocalManufactureRoute {
                machine_id: machine_id.to_string(),
                machine_configuration_revision: machine_revision.to_string(),
                process_id: process_id.to_string(),
                recipe_revision: "recipe-r7".to_string(),
                environment_profile: environment.to_string(),
                material_lot_id: "steel-lot-77".to_string(),
                material_grade: material_grade.to_string(),
                material_mass_g: 350,
                material_origin: SupplyOrigin::InSitu,
                machine_capability_evidence: evidence(
                    "ev-machine",
                    machine_id,
                    machine_revision,
                    &format!(
                        "machine-capability:{}:{}:{}",
                        process_id, material_grade, environment
                    ),
                ),
                process_qualification_evidence: evidence(
                    "ev-process",
                    process_id,
                    "recipe-r7",
                    &format!(
                        "process-qualification:{}:{}:{}:{}",
                        machine_id, machine_revision, material_grade, environment
                    ),
                ),
                material_lot_evidence: evidence(
                    "ev-material",
                    "steel-lot-77",
                    material_grade,
                    &format!("material-grade:{}:{}", part_id, process_id),
                ),
                part_acceptance_evidence: evidence(
                    "ev-part-acceptance",
                    part_id,
                    part_revision,
                    &format!("part-acceptance:{}", inspection),
                ),
                consumables: vec![
                    SupplyNeed {
                        inventory_key: "consumable:cutting-insert-lot-8".to_string(),
                        quantity: 1,
                        mass_g: 12,
                        origin: SupplyOrigin::Imported,
                    },
                    SupplyNeed {
                        inventory_key: "consumable:filter-cartridge-lot-2".to_string(),
                        quantity: 1,
                        mass_g: 5,
                        origin: SupplyOrigin::Imported,
                    },
                ],
            }),
            repair_receipt: evidence("ev-repair", "district-pump-1", after_asset, &repair_scope),
            post_repair_test: evidence(
                "ev-system-test",
                "district-pump-1",
                after_asset,
                "system-test:pressure-hold-acceptance",
            ),
        }
    }

    fn resources() -> ResourceState {
        ResourceState {
            items: BTreeMap::from([
                ("material:steel-lot-77".to_string(), 500),
                ("consumable:cutting-insert-lot-8".to_string(), 2),
                ("consumable:filter-cartridge-lot-2".to_string(), 1),
            ]),
            available_tools: BTreeSet::from([
                "fixture-valve-seat".to_string(),
                "metrology-kit".to_string(),
            ]),
            available_machines: BTreeSet::from(["mill-1".to_string()]),
            available_inspection_profiles: BTreeSet::from(
                ["dimensional-plus-material".to_string()],
            ),
            available_energy_wh: 1_000,
            available_robot_minutes: 120,
            available_elapsed_minutes: 180,
        }
    }

    fn imported_plan() -> RepairPlan {
        let mut plan = local_plan();
        plan.route_id = "route-imported-1".to_string();
        plan.source = SourceRoute::ImportedSpare(ImportedSpareRoute {
            stock_key: "part:valve-seat-replacement@part-r2@lot-import-9".to_string(),
            supplier_lot_id: "lot-import-9".to_string(),
            supplier_evidence: evidence(
                "ev-supplier",
                "lot-import-9",
                "part-r2",
                "supplier-lot:valve-seat-replacement",
            ),
            part_acceptance_evidence: evidence(
                "ev-part-acceptance",
                "valve-seat-replacement",
                "part-r2",
                "part-acceptance:dimensional-plus-material",
            ),
        });
        plan
    }

    #[test]
    fn qualified_local_manufacture_and_requalification_is_admitted() {
        let result = evaluate_restoration(&current(), &local_plan(), &resources());
        assert_eq!(
            result.disposition,
            Disposition::QualifiedLocalRestorationCandidate
        );
        assert_eq!(result.imported_mass_g, 17);
    }

    #[test]
    fn qualified_imported_spare_and_requalification_is_admitted() {
        let mut inventory = resources();
        inventory.items.insert(
            "part:valve-seat-replacement@part-r2@lot-import-9".to_string(),
            1,
        );
        let result = evaluate_restoration(&current(), &imported_plan(), &inventory);
        assert_eq!(
            result.disposition,
            Disposition::QualifiedImportedSpareCandidate
        );
        assert_eq!(result.imported_mass_g, 280);
    }

    #[test]
    fn local_machine_absence_is_resource_infeasible() {
        let mut inventory = resources();
        inventory.available_machines.clear();
        let result = evaluate_restoration(&current(), &local_plan(), &inventory);
        assert_eq!(result.disposition, Disposition::ResourceInfeasible);
        assert!(result.reasons.contains(&Reason::MachineUnavailable));
    }

    #[test]
    fn missing_feedstock_is_resource_infeasible() {
        let mut inventory = resources();
        inventory.items.remove("material:steel-lot-77");
        let result = evaluate_restoration(&current(), &local_plan(), &inventory);
        assert_eq!(result.disposition, Disposition::ResourceInfeasible);
        assert!(result.reasons.contains(&Reason::MaterialLotUnavailable));
    }

    #[test]
    fn missing_imported_consumable_blocks_local_route() {
        let mut inventory = resources();
        inventory.items.remove("consumable:cutting-insert-lot-8");
        let result = evaluate_restoration(&current(), &local_plan(), &inventory);
        assert_eq!(result.disposition, Disposition::ResourceInfeasible);
        assert!(result.reasons.contains(&Reason::ConsumableUnavailable));
    }

    #[test]
    fn insufficient_energy_blocks_route() {
        let mut inventory = resources();
        inventory.available_energy_wh = 100;
        let result = evaluate_restoration(&current(), &local_plan(), &inventory);
        assert_eq!(result.disposition, Disposition::ResourceInfeasible);
        assert!(result.reasons.contains(&Reason::EnergyBudgetExceeded));
    }

    #[test]
    fn missing_repair_tool_blocks_route() {
        let mut inventory = resources();
        inventory.available_tools.remove("metrology-kit");
        let result = evaluate_restoration(&current(), &local_plan(), &inventory);
        assert_eq!(result.disposition, Disposition::ResourceInfeasible);
        assert!(result.reasons.contains(&Reason::ToolUnavailable));
    }

    #[test]
    fn process_qualification_for_wrong_machine_revision_defers() {
        let mut plan = local_plan();
        if let SourceRoute::LocalManufacture(route) = &mut plan.source {
            route.process_qualification_evidence.subject_revision = "old-recipe-r2".to_string();
        }
        let result = evaluate_restoration(&current(), &plan, &resources());
        assert_eq!(result.disposition, Disposition::InsufficientEvidence);
        assert!(result.reasons.contains(&Reason::EvidenceRevisionMismatch));
    }

    #[test]
    fn expired_process_qualification_defers() {
        let mut plan = local_plan();
        if let SourceRoute::LocalManufacture(route) = &mut plan.source {
            route.process_qualification_evidence.valid_until_mars_sol = 99;
        }
        let result = evaluate_restoration(&current(), &plan, &resources());
        assert_eq!(result.disposition, Disposition::InsufficientEvidence);
        assert!(result.reasons.contains(&Reason::EvidenceNotCurrent));
    }

    #[test]
    fn old_asset_revision_cannot_be_repaired_by_current_case() {
        let mut plan = local_plan();
        plan.asset_revision_before = "asset-r3".to_string();
        let result = evaluate_restoration(&current(), &plan, &resources());
        assert_eq!(result.disposition, Disposition::UnqualifiedRoute);
        assert!(result.reasons.contains(&Reason::AssetRevisionMismatch));
    }

    #[test]
    fn negative_post_repair_test_rejects_restoration() {
        let mut plan = local_plan();
        plan.post_repair_test.status = EvidenceStatus::VerifiedFail;
        let result = evaluate_restoration(&current(), &plan, &resources());
        assert_eq!(result.disposition, Disposition::UnqualifiedRoute);
        assert!(result.reasons.contains(&Reason::VerifiedNegativeEvidence));
    }

    #[test]
    fn missing_post_repair_test_defers_restoration() {
        let mut plan = local_plan();
        plan.post_repair_test.status = EvidenceStatus::Indeterminate;
        let result = evaluate_restoration(&current(), &plan, &resources());
        assert_eq!(result.disposition, Disposition::InsufficientEvidence);
        assert!(result.reasons.contains(&Reason::EvidenceNotVerified));
    }

    #[test]
    fn part_acceptance_failure_cannot_be_overridden_by_system_test() {
        let mut plan = local_plan();
        if let SourceRoute::LocalManufacture(route) = &mut plan.source {
            route.part_acceptance_evidence.status = EvidenceStatus::VerifiedFail;
        }
        let result = evaluate_restoration(&current(), &plan, &resources());
        assert_eq!(result.disposition, Disposition::UnqualifiedRoute);
    }

    #[test]
    fn producer_and_verifier_must_be_distinct() {
        let mut plan = local_plan();
        plan.repair_receipt.verifier_org_id = plan.repair_receipt.issuer_org_id.clone();
        let result = evaluate_restoration(&current(), &plan, &resources());
        assert_eq!(result.disposition, Disposition::InsufficientEvidence);
        assert!(result.reasons.contains(&Reason::ReviewerNotIndependent));
    }

    #[test]
    fn duplicate_evidence_ids_are_not_independent_evidence() {
        let mut plan = local_plan();
        if let SourceRoute::LocalManufacture(route) = &mut plan.source {
            route.process_qualification_evidence.evidence_id =
                route.machine_capability_evidence.evidence_id.clone();
        }
        let result = evaluate_restoration(&current(), &plan, &resources());
        assert_eq!(result.disposition, Disposition::InsufficientEvidence);
        assert!(result.reasons.contains(&Reason::DuplicateEvidenceId));
    }

    #[test]
    fn wrong_component_revision_rejects_the_route() {
        let mut state = current();
        state.component_revision = "component-r0".to_string();
        let result = evaluate_restoration(&state, &local_plan(), &resources());
        assert_eq!(result.disposition, Disposition::UnqualifiedRoute);
        assert!(result.reasons.contains(&Reason::ComponentRevisionMismatch));
    }

    #[test]
    fn same_subject_does_not_make_a_machine_profile_valid_for_another_scope() {
        let mut plan = local_plan();
        if let SourceRoute::LocalManufacture(route) = &mut plan.source {
            route.machine_capability_evidence.scope_id =
                "machine-capability:other-process:316L-qualified:ambient-controlled".to_string();
        }
        let result = evaluate_restoration(&current(), &plan, &resources());
        assert_eq!(result.disposition, Disposition::InsufficientEvidence);
        assert!(result.reasons.contains(&Reason::EvidenceScopeMismatch));
    }

    #[test]
    fn time_and_resource_demands_are_not_hidden_in_a_composite_score() {
        let mut inventory = resources();
        inventory.available_robot_minutes = 20;
        inventory.available_elapsed_minutes = 60;
        let result = evaluate_restoration(&current(), &local_plan(), &inventory);
        assert_eq!(result.disposition, Disposition::ResourceInfeasible);
        assert!(result.reasons.contains(&Reason::RobotTimeBudgetExceeded));
        assert!(result.reasons.contains(&Reason::ElapsedTimeBudgetExceeded));
        assert_eq!(result.required_energy_wh, 420);
        assert_eq!(result.required_robot_minutes, 55);
        assert_eq!(result.required_elapsed_minutes, 95);
    }

    #[test]
    fn imported_stock_key_must_bind_exact_part_revision_and_supplier_lot() {
        let mut inventory = resources();
        let mut plan = imported_plan();
        if let SourceRoute::ImportedSpare(route) = &mut plan.source {
            route.stock_key = "part:other-component@part-r1@lot-import-9".to_string();
        }
        inventory
            .items
            .insert("part:other-component@part-r1@lot-import-9".to_string(), 1);
        let result = evaluate_restoration(&current(), &plan, &inventory);
        assert_eq!(result.disposition, Disposition::UnqualifiedRoute);
        assert!(result.reasons.contains(&Reason::StockIdentityMismatch));
    }

    #[test]
    fn missing_imported_spare_is_resource_infeasible() {
        let result = evaluate_restoration(&current(), &imported_plan(), &resources());
        assert_eq!(result.disposition, Disposition::ResourceInfeasible);
        assert!(result.reasons.contains(&Reason::PartNotInInventory));
    }

    #[test]
    fn imported_feedstock_and_consumables_are_visible_in_mass_boundary() {
        let mut plan = local_plan();
        if let SourceRoute::LocalManufacture(route) = &mut plan.source {
            route.material_origin = SupplyOrigin::Imported;
        }
        let result = evaluate_restoration(&current(), &plan, &resources());
        assert_eq!(
            result.disposition,
            Disposition::QualifiedLocalRestorationCandidate
        );
        assert_eq!(result.imported_mass_g, 367);
    }

    #[test]
    fn unknown_consumable_mass_defers_instead_of_being_counted_as_zero() {
        let mut plan = local_plan();
        if let SourceRoute::LocalManufacture(route) = &mut plan.source {
            route.consumables[0].mass_g = 0;
        }
        let result = evaluate_restoration(&current(), &plan, &resources());
        assert_eq!(result.disposition, Disposition::InsufficientEvidence);
        assert!(result.reasons.contains(&Reason::MissingRouteIdentity));
    }

    #[test]
    fn imported_mass_overflow_is_not_silently_wrapped() {
        let mut plan = local_plan();
        if let SourceRoute::LocalManufacture(route) = &mut plan.source {
            route.material_origin = SupplyOrigin::Imported;
            route.material_mass_g = u64::MAX;
            route.consumables[0].mass_g = 12;
        }
        let result = evaluate_restoration(&current(), &plan, &resources());
        assert_eq!(result.disposition, Disposition::InsufficientEvidence);
        assert!(result.reasons.contains(&Reason::MassAccountingOverflow));
    }

    #[test]
    fn consumable_input_order_does_not_change_the_result() {
        let mut first = local_plan();
        let mut second = local_plan();
        if let SourceRoute::LocalManufacture(route) = &mut second.source {
            route.consumables.reverse();
        }
        let a = evaluate_restoration(&current(), &first, &resources());
        let b = evaluate_restoration(&current(), &second, &resources());
        assert_eq!(a, b);
    }
}
