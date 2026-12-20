

/// Deterministic finite-corpus stress evaluation for loaded braking.
///
/// This is intentionally a finite declared-scenario screen. It is not a
/// continuous robust optimization certificate, a probability-of-failure
/// estimate, or a substitute for physical tests. Corner scenarios do not
/// prove all interior points of a parameter box.
pub mod scenario_envelope {
    use super::{BrakingCase, BrakingScreen, ModelError, braking_screen};
    use std::error::Error;
    use std::fmt;

    /// Evidence maturity for one scenario input family.
    #[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
    pub enum EvidenceClass {
        Synthetic,
        Assumption,
        VendorPublished,
        Measured,
        IndependentTest,
    }

    impl EvidenceClass {
        fn requires_reference(self) -> bool {
            matches!(
                self,
                Self::VendorPublished | Self::Measured | Self::IndependentTest
            )
        }
    }

    /// Evidence declaration for one scenario input family.
    ///
    /// A reference identifies the source artifact. It does not authenticate
    /// that source or establish that the source's value is correct.
    #[derive(Debug, Clone, PartialEq, Eq)]
    pub struct InputEvidence {
        pub class: EvidenceClass,
        pub reference: Option<String>,
    }

    impl InputEvidence {
        pub fn synthetic() -> Self {
            Self {
                class: EvidenceClass::Synthetic,
                reference: None,
            }
        }

        pub fn assumption() -> Self {
            Self {
                class: EvidenceClass::Assumption,
                reference: None,
            }
        }

        pub fn vendor_published(reference: impl Into<String>) -> Self {
            Self {
                class: EvidenceClass::VendorPublished,
                reference: Some(reference.into()),
            }
        }

        pub fn measured(reference: impl Into<String>) -> Self {
            Self {
                class: EvidenceClass::Measured,
                reference: Some(reference.into()),
            }
        }

        pub fn independent_test(reference: impl Into<String>) -> Self {
            Self {
                class: EvidenceClass::IndependentTest,
                reference: Some(reference.into()),
            }
        }
    }

    /// Evidence is separate for gradient, friction, mass/CG and brake split.
    #[derive(Debug, Clone, PartialEq, Eq)]
    pub struct ScenarioEvidence {
        pub grade: InputEvidence,
        pub friction: InputEvidence,
        pub mass_and_cg: InputEvidence,
        pub brake_split: InputEvidence,
    }

    impl ScenarioEvidence {
        pub fn synthetic() -> Self {
            Self {
                grade: InputEvidence::synthetic(),
                friction: InputEvidence::synthetic(),
                mass_and_cg: InputEvidence::synthetic(),
                brake_split: InputEvidence::synthetic(),
            }
        }
    }

    /// One named and fully specified braking stress scenario.
    #[derive(Debug, Clone, PartialEq)]
    pub struct NamedBrakingScenario {
        pub scenario_id: String,
        pub case: BrakingCase,
        pub evidence: ScenarioEvidence,
    }

    impl NamedBrakingScenario {
        pub fn new(
            scenario_id: impl Into<String>,
            case: BrakingCase,
            evidence: ScenarioEvidence,
        ) -> Self {
            Self {
                scenario_id: scenario_id.into(),
                case,
                evidence,
            }
        }
    }

    /// Input field whose published/measured evidence reference is absent.
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub enum EvidenceField {
        Grade,
        Friction,
        MassAndCg,
        BrakeSplit,
    }

    impl fmt::Display for EvidenceField {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            match self {
                Self::Grade => write!(f, "grade"),
                Self::Friction => write!(f, "friction"),
                Self::MassAndCg => write!(f, "mass_and_cg"),
                Self::BrakeSplit => write!(f, "brake_split"),
            }
        }
    }

    /// Scenario corpus or model-input validation failure.
    #[derive(Debug, Clone, PartialEq)]
    pub enum ScenarioEnvelopeError {
        EmptyScenarioSet,
        EmptyScenarioId,
        DuplicateScenarioId(String),
        MissingEvidenceReference {
            scenario_id: String,
            field: EvidenceField,
        },
        EmptyEvidenceReference {
            scenario_id: String,
            field: EvidenceField,
        },
        InvalidScenario {
            scenario_id: String,
            source: ModelError,
        },
    }

    impl fmt::Display for ScenarioEnvelopeError {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            match self {
                Self::EmptyScenarioSet => write!(f, "scenario set is empty"),
                Self::EmptyScenarioId => write!(f, "scenario ID must not be empty"),
                Self::DuplicateScenarioId(id) => {
                    write!(f, "duplicate scenario ID: {id}")
                }
                Self::MissingEvidenceReference { scenario_id, field } => {
                    write!(f, "scenario {scenario_id} has no reference for {field}")
                }
                Self::EmptyEvidenceReference { scenario_id, field } => {
                    write!(f, "scenario {scenario_id} has an empty reference for {field}")
                }
                Self::InvalidScenario { scenario_id, source } => {
                    write!(f, "scenario {scenario_id} is invalid: {source}")
                }
            }
        }
    }

    impl Error for ScenarioEnvelopeError {}

    /// The complete result for one scenario. Infeasible outcomes are retained.
    #[derive(Debug, Clone, PartialEq)]
    pub struct ScenarioOutcome {
        pub scenario_id: String,
        pub evidence: ScenarioEvidence,
        pub screen: BrakingScreen,
        pub hard_gate_pass: bool,
    }

    /// Worst-case summary over the supplied finite scenario corpus.
    ///
    /// Minimum margins may be negative. Scenario IDs identify the exact
    /// supplied cases that attain each minimum. No probability is inferred.
    #[derive(Debug, Clone, PartialEq)]
    pub struct ScenarioEnvelopeReport {
        pub scenario_count: usize,
        pub feasible_scenario_count: usize,
        pub infeasible_scenario_count: usize,
        pub all_scenarios_feasible: bool,
        pub minimum_front_normal_force_n: f64,
        pub minimum_rear_normal_force_n: f64,
        pub minimum_front_brake_margin_n: f64,
        pub minimum_rear_brake_margin_n: f64,
        pub minimum_front_normal_scenario_id: String,
        pub minimum_rear_normal_scenario_id: String,
        pub minimum_front_margin_scenario_id: String,
        pub minimum_rear_margin_scenario_id: String,
        pub outcomes: Vec<ScenarioOutcome>,
    }

    fn validate_evidence(
        scenario_id: &str,
        evidence: &ScenarioEvidence,
    ) -> Result<(), ScenarioEnvelopeError> {
        let fields = [
            (EvidenceField::Grade, &evidence.grade),
            (EvidenceField::Friction, &evidence.friction),
            (EvidenceField::MassAndCg, &evidence.mass_and_cg),
            (EvidenceField::BrakeSplit, &evidence.brake_split),
        ];

        for (field, input) in fields {
            if let Some(reference) = input.reference.as_deref() {
                if reference.trim().is_empty() {
                    return Err(ScenarioEnvelopeError::EmptyEvidenceReference {
                        scenario_id: scenario_id.to_owned(),
                        field,
                    });
                }
            } else if input.class.requires_reference() {
                return Err(ScenarioEnvelopeError::MissingEvidenceReference {
                    scenario_id: scenario_id.to_owned(),
                    field,
                });
            }
        }

        Ok(())
    }

    /// Evaluate all named scenarios in stable identifier order.
    ///
    /// Any invalid scenario rejects the entire report; no row is silently
    /// dropped. A single hard-gate failure makes the complete finite-corpus
    /// result fail. This function does not extrapolate beyond supplied cases.
    pub fn evaluate_scenarios(
        scenarios: &[NamedBrakingScenario],
    ) -> Result<ScenarioEnvelopeReport, ScenarioEnvelopeError> {
        if scenarios.is_empty() {
            return Err(ScenarioEnvelopeError::EmptyScenarioSet);
        }

        let mut ordered: Vec<&NamedBrakingScenario> = scenarios.iter().collect();
        if ordered.iter().any(|scenario| scenario.scenario_id.trim().is_empty()) {
            return Err(ScenarioEnvelopeError::EmptyScenarioId);
        }

        ordered.sort_by(|left, right| left.scenario_id.cmp(&right.scenario_id));
        for pair in ordered.windows(2) {
            if pair[0].scenario_id == pair[1].scenario_id {
                return Err(ScenarioEnvelopeError::DuplicateScenarioId(
                    pair[0].scenario_id.clone(),
                ));
            }
        }

        let mut outcomes = Vec::with_capacity(ordered.len());
        for scenario in ordered {
            validate_evidence(&scenario.scenario_id, &scenario.evidence)?;
            let screen = braking_screen(scenario.case).map_err(|source| {
                ScenarioEnvelopeError::InvalidScenario {
                    scenario_id: scenario.scenario_id.clone(),
                    source,
                }
            })?;
            let hard_gate_pass = screen.friction_feasible
                && screen.axle_loads.front_contact_retained
                && screen.axle_loads.rear_contact_retained;

            outcomes.push(ScenarioOutcome {
                scenario_id: scenario.scenario_id.clone(),
                evidence: scenario.evidence.clone(),
                screen,
                hard_gate_pass,
            });
        }

        let first = outcomes
            .first()
            .expect("non-empty input has at least one outcome");
        let mut minimum_front_normal_force_n =
            first.screen.axle_loads.front_normal_force_n;
        let mut minimum_rear_normal_force_n =
            first.screen.axle_loads.rear_normal_force_n;
        let mut minimum_front_brake_margin_n = first.screen.front_force_margin_n;
        let mut minimum_rear_brake_margin_n = first.screen.rear_force_margin_n;
        let mut minimum_front_normal_scenario_id = first.scenario_id.clone();
        let mut minimum_rear_normal_scenario_id = first.scenario_id.clone();
        let mut minimum_front_margin_scenario_id = first.scenario_id.clone();
        let mut minimum_rear_margin_scenario_id = first.scenario_id.clone();

        for outcome in outcomes.iter().skip(1) {
            let screen = outcome.screen;

            if screen.axle_loads.front_normal_force_n < minimum_front_normal_force_n {
                minimum_front_normal_force_n = screen.axle_loads.front_normal_force_n;
                minimum_front_normal_scenario_id = outcome.scenario_id.clone();
            }
            if screen.axle_loads.rear_normal_force_n < minimum_rear_normal_force_n {
                minimum_rear_normal_force_n = screen.axle_loads.rear_normal_force_n;
                minimum_rear_normal_scenario_id = outcome.scenario_id.clone();
            }
            if screen.front_force_margin_n < minimum_front_brake_margin_n {
                minimum_front_brake_margin_n = screen.front_force_margin_n;
                minimum_front_margin_scenario_id = outcome.scenario_id.clone();
            }
            if screen.rear_force_margin_n < minimum_rear_brake_margin_n {
                minimum_rear_brake_margin_n = screen.rear_force_margin_n;
                minimum_rear_margin_scenario_id = outcome.scenario_id.clone();
            }
        }

        let feasible_scenario_count =
            outcomes.iter().filter(|outcome| outcome.hard_gate_pass).count();
        let scenario_count = outcomes.len();
        let infeasible_scenario_count = scenario_count - feasible_scenario_count;

        Ok(ScenarioEnvelopeReport {
            scenario_count,
            feasible_scenario_count,
            infeasible_scenario_count,
            all_scenarios_feasible: infeasible_scenario_count == 0,
            minimum_front_normal_force_n,
            minimum_rear_normal_force_n,
            minimum_front_brake_margin_n,
            minimum_rear_brake_margin_n,
            minimum_front_normal_scenario_id,
            minimum_rear_normal_scenario_id,
            minimum_front_margin_scenario_id,
            minimum_rear_margin_scenario_id,
            outcomes,
        })
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        fn baseline_case() -> BrakingCase {
            BrakingCase {
                total_mass_kg: 180.0,
                geometry: super::super::AxleGeometry {
                    wheelbase_m: 1.35,
                    cg_x_from_rear_m: 0.72,
                    cg_height_m: 0.75,
                },
                grade_angle_rad: 0.0,
                net_deceleration_mps2: 2.5,
                front_brake_share: 0.65,
                front_tire_friction_coefficient: 0.8,
                rear_tire_friction_coefficient: 0.8,
                initial_speed_mps: 25.0 / 3.6,
                rider_reaction_time_s: 1.0,
            }
        }

        fn scenario(id: &str, case: BrakingCase) -> NamedBrakingScenario {
            NamedBrakingScenario::new(id, case, ScenarioEvidence::synthetic())
        }

        fn wet_downhill_case() -> BrakingCase {
            BrakingCase {
                total_mass_kg: 190.0,
                geometry: super::super::AxleGeometry {
                    wheelbase_m: 1.35,
                    cg_x_from_rear_m: 0.78,
                    cg_height_m: 0.85,
                },
                grade_angle_rad: 0.08,
                net_deceleration_mps2: 2.0,
                front_brake_share: 0.60,
                front_tire_friction_coefficient: 0.35,
                rear_tire_friction_coefficient: 0.30,
                initial_speed_mps: 6.0,
                rider_reaction_time_s: 1.0,
            }
        }

        #[test]
        fn finite_scenario_corpus_retains_failures_and_exact_binding_ids() {
            let scenarios = [
                scenario("dry-nominal", baseline_case()),
                scenario("wet-downhill", wet_downhill_case()),
            ];
            let report = evaluate_scenarios(&scenarios).unwrap();

            assert_eq!(report.scenario_count, 2);
            assert_eq!(report.feasible_scenario_count, 1);
            assert_eq!(report.infeasible_scenario_count, 1);
            assert!(!report.all_scenarios_feasible);
            assert_eq!(report.outcomes.len(), 2);
            assert_eq!(report.outcomes[0].scenario_id, "dry-nominal");
            assert_eq!(report.outcomes[1].scenario_id, "wet-downhill");
            assert!(!report.outcomes[1].hard_gate_pass);
            assert_eq!(report.minimum_rear_margin_scenario_id, "wet-downhill");
        }

        #[test]
        fn input_order_does_not_change_report_or_binding_scenarios() {
            let first = [
                scenario("wet-downhill", wet_downhill_case()),
                scenario("dry-nominal", baseline_case()),
            ];
            let second = [
                scenario("dry-nominal", baseline_case()),
                scenario("wet-downhill", wet_downhill_case()),
            ];

            assert_eq!(
                evaluate_scenarios(&first).unwrap(),
                evaluate_scenarios(&second).unwrap()
            );
        }

        #[test]
        fn duplicate_scenario_ids_reject_the_entire_corpus() {
            let scenarios = [
                scenario("same-id", baseline_case()),
                scenario("same-id", wet_downhill_case()),
            ];
            assert_eq!(
                evaluate_scenarios(&scenarios),
                Err(ScenarioEnvelopeError::DuplicateScenarioId(
                    "same-id".to_owned()
                ))
            );
        }

        #[test]
        fn empty_corpus_and_blank_ids_are_rejected() {
            assert_eq!(
                evaluate_scenarios(&[]),
                Err(ScenarioEnvelopeError::EmptyScenarioSet)
            );
            let blank = [scenario("  ", baseline_case())];
            assert_eq!(
                evaluate_scenarios(&blank),
                Err(ScenarioEnvelopeError::EmptyScenarioId)
            );
        }

        #[test]
        fn measured_and_independent_inputs_require_source_references() {
            let mut evidence = ScenarioEvidence::synthetic();
            evidence.friction = InputEvidence {
                class: EvidenceClass::Measured,
                reference: None,
            };
            let scenarios = [NamedBrakingScenario::new(
                "missing-friction-reference",
                baseline_case(),
                evidence,
            )];

            assert_eq!(
                evaluate_scenarios(&scenarios),
                Err(ScenarioEnvelopeError::MissingEvidenceReference {
                    scenario_id: "missing-friction-reference".to_owned(),
                    field: EvidenceField::Friction,
                })
            );
        }

        #[test]
        fn evidence_reference_must_not_be_blank() {
            let mut evidence = ScenarioEvidence::synthetic();
            evidence.grade = InputEvidence::vendor_published("   ");
            let scenarios = [NamedBrakingScenario::new(
                "blank-grade-reference",
                baseline_case(),
                evidence,
            )];

            assert_eq!(
                evaluate_scenarios(&scenarios),
                Err(ScenarioEnvelopeError::EmptyEvidenceReference {
                    scenario_id: "blank-grade-reference".to_owned(),
                    field: EvidenceField::Grade,
                })
            );
        }

        #[test]
        fn invalid_scenario_rejects_whole_report_instead_of_being_dropped() {
            let mut invalid = baseline_case();
            invalid.front_tire_friction_coefficient = f64::NAN;
            let scenarios = [
                scenario("valid", baseline_case()),
                scenario("invalid", invalid),
            ];

            assert_eq!(
                evaluate_scenarios(&scenarios),
                Err(ScenarioEnvelopeError::InvalidScenario {
                    scenario_id: "invalid".to_owned(),
                    source: ModelError::NonFinite("front_tire_friction_coefficient"),
                })
            );
        }

        #[test]
        fn a_single_rear_contact_loss_fails_the_complete_corpus() {
            let rear_lift = BrakingCase {
                total_mass_kg: 180.0,
                geometry: super::super::AxleGeometry {
                    wheelbase_m: 1.2,
                    cg_x_from_rear_m: 0.95,
                    cg_height_m: 1.0,
                },
                grade_angle_rad: 0.0,
                net_deceleration_mps2: 6.0,
                front_brake_share: 0.70,
                front_tire_friction_coefficient: 0.8,
                rear_tire_friction_coefficient: 0.8,
                initial_speed_mps: 5.0,
                rider_reaction_time_s: 1.0,
            };
            let scenarios = [
                scenario("dry-nominal", baseline_case()),
                scenario("rear-contact-loss", rear_lift),
            ];
            let report = evaluate_scenarios(&scenarios).unwrap();

            assert!(!report.all_scenarios_feasible);
            assert_eq!(report.infeasible_scenario_count, 1);
            assert!(report.minimum_rear_normal_force_n < 0.0);
            assert_eq!(
                report.minimum_rear_normal_scenario_id,
                "rear-contact-loss"
            );
        }

        #[test]
        fn independent_evidence_is_carried_without_promoting_the_result() {
            let evidence = ScenarioEvidence {
                grade: InputEvidence::independent_test("test://grade/001"),
                friction: InputEvidence::independent_test("test://surface/001"),
                mass_and_cg: InputEvidence::measured("test://mass-cg/001"),
                brake_split: InputEvidence::measured("test://brake-split/001"),
            };
            let scenarios = [NamedBrakingScenario::new(
                "instrument-labelled",
                baseline_case(),
                evidence.clone(),
            )];
            let report = evaluate_scenarios(&scenarios).unwrap();

            assert_eq!(report.outcomes[0].evidence, evidence);
            assert_eq!(report.outcomes[0].evidence.friction.class, EvidenceClass::IndependentTest);
            // Evidence labels are metadata; a passing analytic screen is not
            // an independent physical test or a product certification.
            assert!(report.all_scenarios_feasible);
        }
    }
}
