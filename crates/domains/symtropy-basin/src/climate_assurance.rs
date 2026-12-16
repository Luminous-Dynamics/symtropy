// Copyright (C) 2024-2026 Tristan Stoltz / Luminous Dynamics
// SPDX-License-Identifier: Apache-2.0 OR MIT

//! Unit-safe candidate carbon-removal accounting for environmental interventions.
//!
//! This module is deliberately separate from the basin simulator's SoilState.
//! Those state values are dimensionless simulation variables; they are not
//! measured carbon stocks or emissions.
//!
//! This is an accounting primitive, not a complete MRV system. It does not
//! authenticate observations, establish additionality, validate a
//! counterfactual, or independently verify a climate claim. Results are
//! always labelled as candidates.

use std::error::Error;
use std::fmt;

/// Exact molecular-mass conversion from carbon mass to carbon-dioxide mass.
pub const CARBON_TO_CO2_MASS_RATIO: f64 = 44.0 / 12.0;

const CORRELATION_DIMENSIONS: usize = 6;
const MATRIX_TOLERANCE: f64 = 1.0e-10;
const VARIANCE_TOLERANCE: f64 = 1.0e-12;

/// A mass of elemental carbon, in metric tonnes (tC).
///
/// The unit wrapper prevents accidental assignment to a CO2-equivalent value:
///
/// ```compile_fail
/// use symtropy_basin::climate_assurance::{TonnesCarbon, TonnesCo2e};
///
/// let carbon = TonnesCarbon(1.0);
/// let co2_equivalent: TonnesCo2e = carbon;
/// ```
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
pub struct TonnesCarbon(pub f64);

impl TonnesCarbon {
    pub const fn value(self) -> f64 {
        self.0
    }
}

/// A mass of carbon-dioxide equivalent, in metric tonnes (tCO2e).
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
pub struct TonnesCo2e(pub f64);

impl TonnesCo2e {
    pub const fn value(self) -> f64 {
        self.0
    }
}

/// Correlations among project and counterfactual stock changes, direct non-CO2
/// GHG emissions, lifecycle emissions, leakage emissions, and displacement emissions.
///
/// The matrix is accepted only when it is finite, symmetric, has a unit
/// diagonal, has entries in [-1, 1], and is positive semidefinite.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CorrelationMatrix6 {
    values: [[f64; CORRELATION_DIMENSIONS]; CORRELATION_DIMENSIONS],
}

impl CorrelationMatrix6 {
    /// Construct and validate a correlation matrix.
    pub fn new(
        values: [[f64; CORRELATION_DIMENSIONS]; CORRELATION_DIMENSIONS],
    ) -> Result<Self, ClimateAccountingError> {
        for (row_index, row) in values.iter().enumerate() {
            for (column_index, value) in row.iter().enumerate() {
                if !value.is_finite() || !(-1.0..=1.0).contains(value) {
                    return Err(ClimateAccountingError::CorrelationOutOfRange {
                        row: row_index,
                        column: column_index,
                    });
                }
                if (*value - values[column_index][row_index]).abs() > MATRIX_TOLERANCE {
                    return Err(ClimateAccountingError::CorrelationNotSymmetric {
                        row: row_index,
                        column: column_index,
                    });
                }
            }
            if (row[row_index] - 1.0).abs() > MATRIX_TOLERANCE {
                return Err(ClimateAccountingError::CorrelationDiagonalNotOne { index: row_index });
            }
        }

        if !is_positive_semidefinite(values) {
            return Err(ClimateAccountingError::CorrelationNotPositiveSemidefinite);
        }

        Ok(Self { values })
    }

    /// Return an explicit independence assumption.
    ///
    /// Calling this constructor is an analytical choice. Independence is not
    /// inferred from missing covariance data.
    pub const fn independent() -> Self {
        let mut values = [[0.0; CORRELATION_DIMENSIONS]; CORRELATION_DIMENSIONS];
        let mut index = 0;
        while index < CORRELATION_DIMENSIONS {
            values[index][index] = 1.0;
            index += 1;
        }
        Self { values }
    }

    /// Borrow the validated correlation coefficients.
    pub const fn as_array(&self) -> &[[f64; CORRELATION_DIMENSIONS]; CORRELATION_DIMENSIONS] {
        &self.values
    }
}

/// Project and counterfactual changes in carbon stock, in metric tonnes of C.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CarbonStockChanges {
    /// Project stock change, in tC.
    pub project_delta_t_c: TonnesCarbon,
    /// Counterfactual stock change over the same boundary and window, in tC.
    pub counterfactual_delta_t_c: TonnesCarbon,
}

/// Emission deductions, each in metric tonnes of CO2-equivalent.
///
/// All tCO2e values in one input must use the same GWP assessment and horizon.
/// This type records the quantity unit, not the GWP convention metadata.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct EmissionComponents {
    /// Incremental direct non-CO2 project GHG emissions (e.g. methane and N2O), in tCO2e.
    pub site_non_co2_ghg_t_co2e: TonnesCo2e,
    /// Incremental lifecycle emissions, in tCO2e.
    pub lifecycle_t_co2e: TonnesCo2e,
    /// Leakage emissions attributable to the intervention, in tCO2e.
    pub leakage_t_co2e: TonnesCo2e,
    /// Displacement emissions attributable to the intervention, in tCO2e.
    pub displacement_t_co2e: TonnesCo2e,
}

/// Standard uncertainties for the six accounting inputs.
///
/// The first two entries are in tC; the last four are in tCO2e.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct StandardUncertainties {
    pub project_delta_t_c: TonnesCarbon,
    pub counterfactual_delta_t_c: TonnesCarbon,
    pub site_non_co2_ghg_t_co2e: TonnesCo2e,
    pub lifecycle_t_co2e: TonnesCo2e,
    pub leakage_t_co2e: TonnesCo2e,
    pub displacement_t_co2e: TonnesCo2e,
}

impl StandardUncertainties {
    fn as_array(self) -> [f64; CORRELATION_DIMENSIONS] {
        [
            self.project_delta_t_c.value(),
            self.counterfactual_delta_t_c.value(),
            self.site_non_co2_ghg_t_co2e.value(),
            self.lifecycle_t_co2e.value(),
            self.leakage_t_co2e.value(),
            self.displacement_t_co2e.value(),
        ]
    }
}

/// Fully specified numerical inputs for candidate net-removal accounting.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct NetRemovalInputs {
    stock_changes: CarbonStockChanges,
    emissions: EmissionComponents,
    standard_uncertainties: StandardUncertainties,
    correlations: CorrelationMatrix6,
}

impl NetRemovalInputs {
    /// Validate the accounting inputs and their uncertainty model.
    pub fn new(
        stock_changes: CarbonStockChanges,
        emissions: EmissionComponents,
        standard_uncertainties: StandardUncertainties,
        correlations: CorrelationMatrix6,
    ) -> Result<Self, ClimateAccountingError> {
        validate_finite(
            stock_changes.project_delta_t_c.value(),
            "project stock change",
        )?;
        validate_finite(
            stock_changes.counterfactual_delta_t_c.value(),
            "counterfactual stock change",
        )?;

        for (name, value) in [
            (
                "direct non-CO2 GHG emissions",
                emissions.site_non_co2_ghg_t_co2e.value(),
            ),
            ("lifecycle emissions", emissions.lifecycle_t_co2e.value()),
            ("leakage emissions", emissions.leakage_t_co2e.value()),
            (
                "displacement emissions",
                emissions.displacement_t_co2e.value(),
            ),
        ] {
            validate_finite(value, name)?;
            if value < 0.0 {
                return Err(ClimateAccountingError::NegativeEmission(name));
            }
        }

        for (name, value) in [
            (
                "project stock-change uncertainty",
                standard_uncertainties.project_delta_t_c.value(),
            ),
            (
                "counterfactual stock-change uncertainty",
                standard_uncertainties.counterfactual_delta_t_c.value(),
            ),
            (
                "direct non-CO2 GHG uncertainty",
                standard_uncertainties.site_non_co2_ghg_t_co2e.value(),
            ),
            (
                "lifecycle-emissions uncertainty",
                standard_uncertainties.lifecycle_t_co2e.value(),
            ),
            (
                "leakage-emissions uncertainty",
                standard_uncertainties.leakage_t_co2e.value(),
            ),
            (
                "displacement-emissions uncertainty",
                standard_uncertainties.displacement_t_co2e.value(),
            ),
        ] {
            validate_finite(value, name)?;
            if value < 0.0 {
                return Err(ClimateAccountingError::NegativeUncertainty(name));
            }
        }

        Ok(Self {
            stock_changes,
            emissions,
            standard_uncertainties,
            correlations,
        })
    }

    /// Compute a candidate net-removal estimate and propagated standard
    /// uncertainty. This method does not verify the underlying evidence.
    pub fn assess_candidate(&self) -> Result<CandidateNetRemovalEstimate, ClimateAccountingError> {
        let additional_stock_t_c = self.stock_changes.project_delta_t_c.value()
            - self.stock_changes.counterfactual_delta_t_c.value();
        let gross_additional_co2e = additional_stock_t_c * CARBON_TO_CO2_MASS_RATIO;
        let net_candidate_t_co2e = gross_additional_co2e
            - self.emissions.site_non_co2_ghg_t_co2e.value()
            - self.emissions.lifecycle_t_co2e.value()
            - self.emissions.leakage_t_co2e.value()
            - self.emissions.displacement_t_co2e.value();

        validate_finite(gross_additional_co2e, "gross additional CO2e")?;
        validate_finite(net_candidate_t_co2e, "net candidate CO2e")?;

        // Inputs: [project delta C, counterfactual delta C, direct non-CO2,
        // lifecycle, leakage, displacement]. Coefficients convert the first
        // two to CO2e and subtract the four emission deductions.
        let coefficients = [
            CARBON_TO_CO2_MASS_RATIO,
            -CARBON_TO_CO2_MASS_RATIO,
            -1.0,
            -1.0,
            -1.0,
            -1.0,
        ];
        let standard_uncertainties = self.standard_uncertainties.as_array();
        let correlation = self.correlations.as_array();

        let mut variance = 0.0;
        for (row, (&row_coefficient, &row_uncertainty)) in coefficients
            .iter()
            .zip(standard_uncertainties.iter())
            .enumerate()
        {
            for (column, (&column_coefficient, &column_uncertainty)) in coefficients
                .iter()
                .zip(standard_uncertainties.iter())
                .enumerate()
            {
                variance += row_coefficient
                    * column_coefficient
                    * row_uncertainty
                    * column_uncertainty
                    * correlation[row][column];
            }
        }

        if !variance.is_finite() || variance < -VARIANCE_TOLERANCE {
            return Err(ClimateAccountingError::InvalidPropagatedVariance);
        }

        let standard_uncertainty_t_co2e = variance.max(0.0).sqrt();
        let status = if net_candidate_t_co2e > 0.0 {
            CandidateOutcome::PositiveNetRemoval
        } else if net_candidate_t_co2e < 0.0 {
            CandidateOutcome::NetEmission
        } else {
            CandidateOutcome::NetZero
        };

        Ok(CandidateNetRemovalEstimate {
            additional_carbon_stock_t_c: TonnesCarbon(additional_stock_t_c),
            gross_additional_co2e_t: TonnesCo2e(gross_additional_co2e),
            net_candidate_t_co2e: TonnesCo2e(net_candidate_t_co2e),
            standard_uncertainty_t_co2e: TonnesCo2e(standard_uncertainty_t_co2e),
            status,
        })
    }
}

/// Sign of the numerical candidate. None of these states denotes verification.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CandidateOutcome {
    PositiveNetRemoval,
    NetZero,
    NetEmission,
}

/// Numerical result of the accounting primitive.
///
/// net_candidate_t_co2e is not a credit, certification, verified removal, or
/// probability-qualified lower bound. A downstream MRV protocol must qualify
/// evidence, additionality, boundaries, permanence, and independent review.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CandidateNetRemovalEstimate {
    pub additional_carbon_stock_t_c: TonnesCarbon,
    pub gross_additional_co2e_t: TonnesCo2e,
    pub net_candidate_t_co2e: TonnesCo2e,
    pub standard_uncertainty_t_co2e: TonnesCo2e,
    pub status: CandidateOutcome,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ClimateAccountingError {
    NonFiniteInput(&'static str),
    NegativeEmission(&'static str),
    NegativeUncertainty(&'static str),
    CorrelationOutOfRange { row: usize, column: usize },
    CorrelationNotSymmetric { row: usize, column: usize },
    CorrelationDiagonalNotOne { index: usize },
    CorrelationNotPositiveSemidefinite,
    InvalidPropagatedVariance,
}

impl fmt::Display for ClimateAccountingError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NonFiniteInput(name) => write!(formatter, "{name} must be finite"),
            Self::NegativeEmission(name) => write!(formatter, "{name} cannot be negative"),
            Self::NegativeUncertainty(name) => write!(formatter, "{name} cannot be negative"),
            Self::CorrelationOutOfRange { row, column } => {
                write!(
                    formatter,
                    "correlation [{row}, {column}] is outside [-1, 1]"
                )
            }
            Self::CorrelationNotSymmetric { row, column } => {
                write!(
                    formatter,
                    "correlation matrix is not symmetric at [{row}, {column}]"
                )
            }
            Self::CorrelationDiagonalNotOne { index } => {
                write!(formatter, "correlation diagonal at {index} must equal one")
            }
            Self::CorrelationNotPositiveSemidefinite => {
                write!(
                    formatter,
                    "correlation matrix must be positive semidefinite"
                )
            }
            Self::InvalidPropagatedVariance => {
                write!(formatter, "propagated variance is invalid")
            }
        }
    }
}

impl Error for ClimateAccountingError {}

fn validate_finite(value: f64, name: &'static str) -> Result<(), ClimateAccountingError> {
    if value.is_finite() {
        Ok(())
    } else {
        Err(ClimateAccountingError::NonFiniteInput(name))
    }
}

/// Jacobi diagonalization for a small real symmetric matrix.
///
/// This is used only for a fixed 6x6 correlation matrix. Index-based loops are
/// intentional because each rotation updates symmetric matrix coordinates.
#[allow(clippy::needless_range_loop)]
fn is_positive_semidefinite(
    mut matrix: [[f64; CORRELATION_DIMENSIONS]; CORRELATION_DIMENSIONS],
) -> bool {
    let max_iterations = CORRELATION_DIMENSIONS * CORRELATION_DIMENSIONS * 32;

    let mut converged = false;
    for _ in 0..max_iterations {
        let mut pivot_row = 0;
        let mut pivot_column = 1;
        let mut largest_off_diagonal: f64 = 0.0;

        for row in 0..CORRELATION_DIMENSIONS {
            for column in (row + 1)..CORRELATION_DIMENSIONS {
                let candidate = matrix[row][column].abs();
                if candidate > largest_off_diagonal {
                    largest_off_diagonal = candidate;
                    pivot_row = row;
                    pivot_column = column;
                }
            }
        }

        if largest_off_diagonal <= 1.0e-13 {
            converged = true;
            break;
        }

        let p = pivot_row;
        let q = pivot_column;
        let off_diagonal = matrix[p][q];
        let tau = (matrix[q][q] - matrix[p][p]) / (2.0 * off_diagonal);
        let tangent = if tau == 0.0 {
            1.0
        } else if tau > 0.0 {
            1.0 / (tau + (1.0 + tau * tau).sqrt())
        } else {
            -1.0 / (-tau + (1.0 + tau * tau).sqrt())
        };
        let cosine = 1.0 / (1.0 + tangent * tangent).sqrt();
        let sine = tangent * cosine;

        let diagonal_p = matrix[p][p];
        let diagonal_q = matrix[q][q];
        matrix[p][p] = diagonal_p - tangent * off_diagonal;
        matrix[q][q] = diagonal_q + tangent * off_diagonal;
        matrix[p][q] = 0.0;
        matrix[q][p] = 0.0;

        for index in 0..CORRELATION_DIMENSIONS {
            if index != p && index != q {
                let value_p = matrix[index][p];
                let value_q = matrix[index][q];
                let rotated_p = cosine * value_p - sine * value_q;
                let rotated_q = sine * value_p + cosine * value_q;

                matrix[index][p] = rotated_p;
                matrix[p][index] = rotated_p;
                matrix[index][q] = rotated_q;
                matrix[q][index] = rotated_q;
            }
        }
    }

    converged
        && (0..CORRELATION_DIMENSIONS).all(|index| matrix[index][index] >= -MATRIX_TOLERANCE)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn default_uncertainties() -> StandardUncertainties {
        StandardUncertainties {
            project_delta_t_c: TonnesCarbon(1.0),
            counterfactual_delta_t_c: TonnesCarbon(0.5),
            site_non_co2_ghg_t_co2e: TonnesCo2e(0.2),
            lifecycle_t_co2e: TonnesCo2e(0.3),
            leakage_t_co2e: TonnesCo2e(0.1),
            displacement_t_co2e: TonnesCo2e(0.05),
        }
    }

    fn inputs(
        stock_changes: CarbonStockChanges,
        emissions: EmissionComponents,
        uncertainties: StandardUncertainties,
        correlations: CorrelationMatrix6,
    ) -> NetRemovalInputs {
        NetRemovalInputs::new(stock_changes, emissions, uncertainties, correlations)
            .expect("fixture inputs must be valid")
    }

    #[test]
    fn net_removal_subtracts_counterfactual_stock_change() {
        let value = inputs(
            CarbonStockChanges {
                project_delta_t_c: TonnesCarbon(10.0),
                counterfactual_delta_t_c: TonnesCarbon(2.0),
            },
            EmissionComponents {
                site_non_co2_ghg_t_co2e: TonnesCo2e(0.0),
                lifecycle_t_co2e: TonnesCo2e(5.0),
                leakage_t_co2e: TonnesCo2e(1.0),
                displacement_t_co2e: TonnesCo2e(0.5),
            },
            default_uncertainties(),
            CorrelationMatrix6::independent(),
        )
        .assess_candidate()
        .expect("candidate calculation should succeed");

        assert!((value.additional_carbon_stock_t_c.value() - 8.0).abs() < 1.0e-12);
        assert!((value.gross_additional_co2e_t.value() - (8.0 * 44.0 / 12.0)).abs() < 1.0e-12);
        assert!((value.net_candidate_t_co2e.value() - (8.0 * 44.0 / 12.0 - 6.5)).abs() < 1.0e-12);
        assert_eq!(value.status, CandidateOutcome::PositiveNetRemoval);
    }

    #[test]
    fn direct_non_co2_project_ghg_is_deducted_separately() {
        let value = inputs(
            CarbonStockChanges {
                project_delta_t_c: TonnesCarbon(10.0),
                counterfactual_delta_t_c: TonnesCarbon(2.0),
            },
            EmissionComponents {
                site_non_co2_ghg_t_co2e: TonnesCo2e(2.0),
                lifecycle_t_co2e: TonnesCo2e(5.0),
                leakage_t_co2e: TonnesCo2e(1.0),
                displacement_t_co2e: TonnesCo2e(0.5),
            },
            default_uncertainties(),
            CorrelationMatrix6::independent(),
        )
        .assess_candidate()
        .expect("candidate calculation should succeed");

        assert!((value.net_candidate_t_co2e.value() - (8.0 * 44.0 / 12.0 - 8.5)).abs() < 1.0e-12);
    }

    #[test]
    fn negative_candidate_is_reported_as_net_emission() {
        let value = inputs(
            CarbonStockChanges {
                project_delta_t_c: TonnesCarbon(0.0),
                counterfactual_delta_t_c: TonnesCarbon(5.0),
            },
            EmissionComponents {
                site_non_co2_ghg_t_co2e: TonnesCo2e(0.0),
                lifecycle_t_co2e: TonnesCo2e(1.0),
                leakage_t_co2e: TonnesCo2e(0.0),
                displacement_t_co2e: TonnesCo2e(0.0),
            },
            default_uncertainties(),
            CorrelationMatrix6::independent(),
        )
        .assess_candidate()
        .expect("candidate calculation should succeed");

        assert!(value.net_candidate_t_co2e.value() < 0.0);
        assert_eq!(value.status, CandidateOutcome::NetEmission);
    }

    #[test]
    fn zero_candidate_is_distinct_from_positive_removal() {
        let value = inputs(
            CarbonStockChanges {
                project_delta_t_c: TonnesCarbon(3.0),
                counterfactual_delta_t_c: TonnesCarbon(3.0),
            },
            EmissionComponents {
                site_non_co2_ghg_t_co2e: TonnesCo2e(0.0),
                lifecycle_t_co2e: TonnesCo2e(0.0),
                leakage_t_co2e: TonnesCo2e(0.0),
                displacement_t_co2e: TonnesCo2e(0.0),
            },
            StandardUncertainties {
                project_delta_t_c: TonnesCarbon(0.0),
                counterfactual_delta_t_c: TonnesCarbon(0.0),
                site_non_co2_ghg_t_co2e: TonnesCo2e(0.0),
                lifecycle_t_co2e: TonnesCo2e(0.0),
                leakage_t_co2e: TonnesCo2e(0.0),
                displacement_t_co2e: TonnesCo2e(0.0),
            },
            CorrelationMatrix6::independent(),
        )
        .assess_candidate()
        .expect("candidate calculation should succeed");

        assert!(value.net_candidate_t_co2e.value().abs() < 1.0e-12);
        assert_eq!(value.status, CandidateOutcome::NetZero);
    }

    #[test]
    fn independent_uncertainty_matches_sum_of_variances() {
        let uncertainties = default_uncertainties();
        let value = inputs(
            CarbonStockChanges {
                project_delta_t_c: TonnesCarbon(10.0),
                counterfactual_delta_t_c: TonnesCarbon(2.0),
            },
            EmissionComponents {
                site_non_co2_ghg_t_co2e: TonnesCo2e(0.0),
                lifecycle_t_co2e: TonnesCo2e(5.0),
                leakage_t_co2e: TonnesCo2e(1.0),
                displacement_t_co2e: TonnesCo2e(0.5),
            },
            uncertainties,
            CorrelationMatrix6::independent(),
        )
        .assess_candidate()
        .expect("candidate calculation should succeed");

        let ratio = CARBON_TO_CO2_MASS_RATIO;
        let expected_variance = ratio
            * ratio
            * (uncertainties.project_delta_t_c.value().powi(2)
                + uncertainties.counterfactual_delta_t_c.value().powi(2))
            + uncertainties.site_non_co2_ghg_t_co2e.value().powi(2)
            + uncertainties.lifecycle_t_co2e.value().powi(2)
            + uncertainties.leakage_t_co2e.value().powi(2)
            + uncertainties.displacement_t_co2e.value().powi(2);
        assert!(
            (value.standard_uncertainty_t_co2e.value() - expected_variance.sqrt()).abs() < 1.0e-12
        );
    }

    #[test]
    fn perfectly_shared_stock_error_cancels_in_project_minus_counterfactual() {
        let mut values = CorrelationMatrix6::independent().values;
        values[0][1] = 1.0;
        values[1][0] = 1.0;
        let correlations =
            CorrelationMatrix6::new(values).expect("matrix is positive semidefinite");
        let uncertainties = StandardUncertainties {
            project_delta_t_c: TonnesCarbon(1.0),
            counterfactual_delta_t_c: TonnesCarbon(1.0),
            site_non_co2_ghg_t_co2e: TonnesCo2e(0.0),
            lifecycle_t_co2e: TonnesCo2e(0.0),
            leakage_t_co2e: TonnesCo2e(0.0),
            displacement_t_co2e: TonnesCo2e(0.0),
        };
        let value = inputs(
            CarbonStockChanges {
                project_delta_t_c: TonnesCarbon(10.0),
                counterfactual_delta_t_c: TonnesCarbon(2.0),
            },
            EmissionComponents {
                site_non_co2_ghg_t_co2e: TonnesCo2e(0.0),
                lifecycle_t_co2e: TonnesCo2e(0.0),
                leakage_t_co2e: TonnesCo2e(0.0),
                displacement_t_co2e: TonnesCo2e(0.0),
            },
            uncertainties,
            correlations,
        )
        .assess_candidate()
        .expect("candidate calculation should succeed");

        assert!(value.standard_uncertainty_t_co2e.value().abs() < 1.0e-10);
    }

    #[test]
    fn correlated_errors_change_the_propagated_uncertainty() {
        let mut values = CorrelationMatrix6::independent().values;
        values[0][1] = 0.5;
        values[1][0] = 0.5;
        let correlated_matrix = CorrelationMatrix6::new(values).expect("matrix should be valid");
        let independent = inputs(
            CarbonStockChanges {
                project_delta_t_c: TonnesCarbon(10.0),
                counterfactual_delta_t_c: TonnesCarbon(2.0),
            },
            EmissionComponents {
                site_non_co2_ghg_t_co2e: TonnesCo2e(0.0),
                lifecycle_t_co2e: TonnesCo2e(5.0),
                leakage_t_co2e: TonnesCo2e(1.0),
                displacement_t_co2e: TonnesCo2e(0.5),
            },
            default_uncertainties(),
            CorrelationMatrix6::independent(),
        )
        .assess_candidate()
        .expect("independent calculation");
        let correlated = inputs(
            CarbonStockChanges {
                project_delta_t_c: TonnesCarbon(10.0),
                counterfactual_delta_t_c: TonnesCarbon(2.0),
            },
            EmissionComponents {
                site_non_co2_ghg_t_co2e: TonnesCo2e(0.0),
                lifecycle_t_co2e: TonnesCo2e(5.0),
                leakage_t_co2e: TonnesCo2e(1.0),
                displacement_t_co2e: TonnesCo2e(0.5),
            },
            default_uncertainties(),
            correlated_matrix,
        )
        .assess_candidate()
        .expect("correlated calculation");

        assert!(
            correlated.standard_uncertainty_t_co2e.value()
                < independent.standard_uncertainty_t_co2e.value()
        );
    }

    #[test]
    fn negative_emissions_are_rejected() {
        let result = NetRemovalInputs::new(
            CarbonStockChanges {
                project_delta_t_c: TonnesCarbon(1.0),
                counterfactual_delta_t_c: TonnesCarbon(0.0),
            },
            EmissionComponents {
                site_non_co2_ghg_t_co2e: TonnesCo2e(0.0),
                lifecycle_t_co2e: TonnesCo2e(-1.0),
                leakage_t_co2e: TonnesCo2e(0.0),
                displacement_t_co2e: TonnesCo2e(0.0),
            },
            default_uncertainties(),
            CorrelationMatrix6::independent(),
        );

        assert_eq!(
            result,
            Err(ClimateAccountingError::NegativeEmission(
                "lifecycle emissions"
            ))
        );
    }

    #[test]
    fn negative_direct_non_co2_emissions_are_rejected() {
        let result = NetRemovalInputs::new(
            CarbonStockChanges {
                project_delta_t_c: TonnesCarbon(1.0),
                counterfactual_delta_t_c: TonnesCarbon(0.0),
            },
            EmissionComponents {
                site_non_co2_ghg_t_co2e: TonnesCo2e(-0.1),
                lifecycle_t_co2e: TonnesCo2e(0.0),
                leakage_t_co2e: TonnesCo2e(0.0),
                displacement_t_co2e: TonnesCo2e(0.0),
            },
            default_uncertainties(),
            CorrelationMatrix6::independent(),
        );

        assert_eq!(
            result,
            Err(ClimateAccountingError::NegativeEmission(
                "direct non-CO2 GHG emissions"
            ))
        );
    }

    #[test]
    fn negative_uncertainties_are_rejected() {
        let mut uncertainties = default_uncertainties();
        uncertainties.leakage_t_co2e = TonnesCo2e(-0.1);
        let result = NetRemovalInputs::new(
            CarbonStockChanges {
                project_delta_t_c: TonnesCarbon(1.0),
                counterfactual_delta_t_c: TonnesCarbon(0.0),
            },
            EmissionComponents {
                site_non_co2_ghg_t_co2e: TonnesCo2e(0.0),
                lifecycle_t_co2e: TonnesCo2e(0.0),
                leakage_t_co2e: TonnesCo2e(0.0),
                displacement_t_co2e: TonnesCo2e(0.0),
            },
            uncertainties,
            CorrelationMatrix6::independent(),
        );

        assert_eq!(
            result,
            Err(ClimateAccountingError::NegativeUncertainty(
                "leakage-emissions uncertainty"
            ))
        );
    }

    #[test]
    fn non_finite_inputs_are_rejected() {
        let result = NetRemovalInputs::new(
            CarbonStockChanges {
                project_delta_t_c: TonnesCarbon(f64::NAN),
                counterfactual_delta_t_c: TonnesCarbon(0.0),
            },
            EmissionComponents {
                site_non_co2_ghg_t_co2e: TonnesCo2e(0.0),
                lifecycle_t_co2e: TonnesCo2e(0.0),
                leakage_t_co2e: TonnesCo2e(0.0),
                displacement_t_co2e: TonnesCo2e(0.0),
            },
            default_uncertainties(),
            CorrelationMatrix6::independent(),
        );

        assert_eq!(
            result,
            Err(ClimateAccountingError::NonFiniteInput(
                "project stock change"
            ))
        );
    }

    #[test]
    fn correlation_matrix_rejects_asymmetry() {
        let mut values = CorrelationMatrix6::independent().values;
        values[0][1] = 0.2;
        let result = CorrelationMatrix6::new(values);

        assert_eq!(
            result,
            Err(ClimateAccountingError::CorrelationNotSymmetric { row: 0, column: 1 })
        );
    }

    #[test]
    fn correlation_matrix_rejects_non_unit_diagonal() {
        let mut values = CorrelationMatrix6::independent().values;
        values[3][3] = 0.9;
        let result = CorrelationMatrix6::new(values);

        assert_eq!(
            result,
            Err(ClimateAccountingError::CorrelationDiagonalNotOne { index: 3 })
        );
    }

    #[test]
    fn correlation_matrix_rejects_indefinite_values() {
        let mut values = CorrelationMatrix6::independent().values;
        values[0][1] = 0.9;
        values[1][0] = 0.9;
        values[0][2] = 0.9;
        values[2][0] = 0.9;
        values[1][2] = -0.9;
        values[2][1] = -0.9;
        let result = CorrelationMatrix6::new(values);

        assert_eq!(
            result,
            Err(ClimateAccountingError::CorrelationNotPositiveSemidefinite)
        );
    }

    #[test]
    fn correlation_matrix_accepts_singular_positive_semidefinite_values() {
        let mut values = CorrelationMatrix6::independent().values;
        values[0][1] = 1.0;
        values[1][0] = 1.0;

        assert!(CorrelationMatrix6::new(values).is_ok());
    }

    #[test]
    fn correlation_matrix_rejects_out_of_range_values() {
        let mut values = CorrelationMatrix6::independent().values;
        values[0][1] = 1.1;
        values[1][0] = 1.1;
        let result = CorrelationMatrix6::new(values);

        assert_eq!(
            result,
            Err(ClimateAccountingError::CorrelationOutOfRange { row: 0, column: 1 })
        );
    }

    #[test]
    fn correlation_matrix_rejects_non_finite_values() {
        let mut values = CorrelationMatrix6::independent().values;
        values[0][1] = f64::NAN;
        let result = CorrelationMatrix6::new(values);

        assert_eq!(
            result,
            Err(ClimateAccountingError::CorrelationOutOfRange {
                row: 0,
                column: 1
            })
        );
    }

    #[test]
    fn correlation_matrix_accepts_valid_equicorrelation() {
        let mut values = [[0.3; CORRELATION_DIMENSIONS]; CORRELATION_DIMENSIONS];
        for (index, row) in values.iter_mut().enumerate() {
            row[index] = 1.0;
        }

        assert!(CorrelationMatrix6::new(values).is_ok());
    }

    #[test]
    fn independent_constructor_has_identity_matrix() {
        let values = CorrelationMatrix6::independent().values;
        for (row_index, row) in values.iter().enumerate() {
            for (column_index, value) in row.iter().enumerate() {
                let expected = if row_index == column_index { 1.0 } else { 0.0 };
                assert!((value - expected).abs() < 1.0e-12);
            }
        }
    }
}
