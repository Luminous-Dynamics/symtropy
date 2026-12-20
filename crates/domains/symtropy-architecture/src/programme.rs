// Copyright (C) 2024-2026 Tristan Stoltz / Luminous Dynamics
// SPDX-License-Identifier: Apache-2.0 OR MIT

//! Typed spatial programme graphs and circulation-access validation.
//!
//! This module validates programme relationships and operational zoning. It is
//! not a substitute for code-based egress, fire, accessibility or security design.

use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd, Serialize, Deserialize)]
pub enum SpaceZone {
    #[serde(rename = "P")]
    Public,
    #[serde(rename = "R")]
    ControlledResearch,
    #[serde(rename = "C")]
    ProtectedCollections,
    #[serde(rename = "S")]
    StaffAndConservation,
    #[serde(rename = "L")]
    LogisticsAndServices,
    #[serde(rename = "O")]
    OutdoorPublic,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RelationshipPriority {
    Required,
    Preferred,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CirculationAccessClass {
    Public,
    ControlledResearch,
    Collections,
    Staff,
    Emergency,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ProgrammeSpace {
    pub id: String,
    pub zone: SpaceZone,
    pub purpose: String,
    pub requirements: Vec<String>,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ProgrammeRelationship {
    pub from: String,
    pub to: String,
    #[serde(rename = "type")]
    pub relationship_type: String,
    pub priority: RelationshipPriority,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ForbiddenRelationship {
    pub from: String,
    pub to: String,
    #[serde(rename = "type")]
    pub relationship_type: String,
    pub reason: String,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ProgrammeCirculationSystem {
    pub id: String,
    pub access_class: CirculationAccessClass,
    pub sequence: Vec<String>,
    pub rule: String,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SpatialProgrammeGraph {
    pub schema_version: String,
    pub programme: String,
    pub title: String,
    pub status: String,
    pub dimensions: String,
    pub zone_codes: BTreeMap<String, String>,
    pub spaces: Vec<ProgrammeSpace>,
    pub relationships: Vec<ProgrammeRelationship>,
    pub forbidden_relationships: Vec<ForbiddenRelationship>,
    pub circulation_systems: Vec<ProgrammeCirculationSystem>,
    pub unknowns_to_resolve: Vec<String>,
}

impl SpatialProgrammeGraph {
    pub fn validate(&self) -> Result<(), ProgrammeValidationIssue> {
        if self.schema_version.trim().is_empty()
            || self.programme.trim().is_empty()
            || self.title.trim().is_empty()
        {
            return Err(ProgrammeValidationIssue::new(
                "missing_programme_identity",
                "programme",
                "schema version, programme ID and title must be explicit",
            ));
        }

        for code in ["P", "R", "C", "S", "L", "O"] {
            if !self.zone_codes.contains_key(code) {
                return Err(ProgrammeValidationIssue::new(
                    "missing_zone_definition",
                    "zone_codes",
                    "all six standard access-zone codes must be defined",
                ));
            }
        }

        let mut spaces_by_id = BTreeMap::new();
        for space in &self.spaces {
            if space.id.trim().is_empty() || space.purpose.trim().is_empty() {
                return Err(ProgrammeValidationIssue::new(
                    "invalid_programme_space",
                    "spaces",
                    "space ID and purpose must be non-empty",
                ));
            }
            if spaces_by_id.insert(space.id.clone(), space.zone).is_some() {
                return Err(ProgrammeValidationIssue::new(
                    "duplicate_programme_space_id",
                    "spaces",
                    "programme space IDs must be unique",
                ));
            }
            for requirement in &space.requirements {
                if requirement.trim().is_empty() {
                    return Err(ProgrammeValidationIssue::new(
                        "empty_space_requirement",
                        "spaces.requirements",
                        "space requirements must not contain empty entries",
                    ));
                }
            }
        }

        let mut relationship_keys = BTreeSet::new();
        for relationship in &self.relationships {
            if relationship.from == relationship.to
                || !spaces_by_id.contains_key(relationship.from.as_str())
                || !spaces_by_id.contains_key(relationship.to.as_str())
                || relationship.relationship_type.trim().is_empty()
            {
                return Err(ProgrammeValidationIssue::new(
                    "invalid_programme_relationship",
                    "relationships",
                    "relationship endpoints must be distinct, known spaces with a named relationship type",
                ));
            }

            let key = (
                relationship.from.as_str(),
                relationship.to.as_str(),
                relationship.relationship_type.as_str(),
            );
            if !relationship_keys.insert(key) {
                return Err(ProgrammeValidationIssue::new(
                    "duplicate_programme_relationship",
                    "relationships",
                    "relationship triples must be unique",
                ));
            }

            let from_zone = spaces_by_id[relationship.from.as_str()];
            let to_zone = spaces_by_id[relationship.to.as_str()];
            if matches!(
                (from_zone, to_zone),
                (SpaceZone::Public, SpaceZone::ProtectedCollections)
                    | (SpaceZone::ProtectedCollections, SpaceZone::Public)
            ) {
                return Err(ProgrammeValidationIssue::new(
                    "public_collections_direct_relationship",
                    "relationships",
                    "public and protected collections must not have a direct relationship edge",
                ));
            }
        }

        for forbidden in &self.forbidden_relationships {
            if !spaces_by_id.contains_key(forbidden.from.as_str())
                || !spaces_by_id.contains_key(forbidden.to.as_str())
                || forbidden.reason.trim().is_empty()
                || forbidden.relationship_type.trim().is_empty()
            {
                return Err(ProgrammeValidationIssue::new(
                    "invalid_forbidden_relationship",
                    "forbidden_relationships",
                    "forbidden relationship must identify known endpoints, a type and a reason",
                ));
            }

            if relationship_keys.contains(&(
                forbidden.from.as_str(),
                forbidden.to.as_str(),
                forbidden.relationship_type.as_str(),
            )) {
                return Err(ProgrammeValidationIssue::new(
                    "forbidden_relationship_present",
                    "forbidden_relationships",
                    "a declared forbidden relationship is present in the programme graph",
                ));
            }
        }

        let mut circulation_ids = BTreeSet::new();
        for system in &self.circulation_systems {
            if system.id.trim().is_empty()
                || system.rule.trim().is_empty()
                || !circulation_ids.insert(system.id.as_str())
            {
                return Err(ProgrammeValidationIssue::new(
                    "invalid_circulation_system",
                    "circulation_systems",
                    "circulation system IDs must be unique and each system must have a rule",
                ));
            }

            if system.access_class != CirculationAccessClass::Emergency
                && system.sequence.is_empty()
            {
                return Err(ProgrammeValidationIssue::new(
                    "empty_operational_circulation",
                    "circulation_systems.sequence",
                    "non-emergency circulation systems require an explicit sequence",
                ));
            }

            for space_id in &system.sequence {
                if !spaces_by_id.contains_key(space_id.as_str()) {
                    return Err(ProgrammeValidationIssue::new(
                        "unknown_circulation_space",
                        "circulation_systems.sequence",
                        "circulation sequences may reference only declared programme spaces",
                    ));
                }
                let zone = spaces_by_id[space_id.as_str()];
                if !Self::zone_allowed(system.access_class, zone) {
                    return Err(ProgrammeValidationIssue::new(
                        "circulation_access_class_violation",
                        "circulation_systems.sequence",
                        "a circulation route crosses a zone outside its declared access class",
                    ));
                }
            }

            for pair in system.sequence.windows(2) {
                let connected = self.relationships.iter().any(|relationship| {
                    (relationship.from == pair[0] && relationship.to == pair[1])
                        || (relationship.from == pair[1] && relationship.to == pair[0])
                });
                if !connected {
                    return Err(ProgrammeValidationIssue::new(
                        "disconnected_circulation_sequence",
                        "circulation_systems.sequence",
                        "consecutive spaces in a circulation sequence need an explicit relationship",
                    ));
                }
            }

            if system.access_class == CirculationAccessClass::Collections
                && !system.sequence.iter().any(|space_id| {
                    spaces_by_id[space_id.as_str()] == SpaceZone::ProtectedCollections
                })
            {
                return Err(ProgrammeValidationIssue::new(
                    "collections_route_without_collections",
                    "circulation_systems.sequence",
                    "collections circulation must include a protected-collections space",
                ));
            }
        }

        Ok(())
    }

    fn zone_allowed(access: CirculationAccessClass, zone: SpaceZone) -> bool {
        match access {
            CirculationAccessClass::Public => {
                matches!(zone, SpaceZone::Public | SpaceZone::OutdoorPublic)
            }
            CirculationAccessClass::ControlledResearch => {
                matches!(zone, SpaceZone::Public | SpaceZone::ControlledResearch)
            }
            CirculationAccessClass::Collections => matches!(
                zone,
                SpaceZone::ProtectedCollections
                    | SpaceZone::StaffAndConservation
                    | SpaceZone::LogisticsAndServices
            ),
            CirculationAccessClass::Staff => matches!(
                zone,
                SpaceZone::StaffAndConservation
                    | SpaceZone::ProtectedCollections
                    | SpaceZone::LogisticsAndServices
            ),
            CirculationAccessClass::Emergency => true,
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ProgrammeValidationIssue {
    pub code: &'static str,
    pub path: &'static str,
    pub message: &'static str,
}

impl ProgrammeValidationIssue {
    fn new(code: &'static str, path: &'static str, message: &'static str) -> Self {
        Self {
            code,
            path,
            message,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fixture() -> SpatialProgrammeGraph {
        serde_json::from_str(include_str!(
            "../fixtures/great_archive_programme_graph.json"
        ))
        .expect("Great Archive programme fixture must match the typed graph model")
    }

    #[test]
    fn great_archive_programme_graph_fixture_validates() {
        let graph = fixture();
        assert_eq!(graph.spaces.len(), 19);
        assert_eq!(graph.relationships.len(), 19);
        assert!(graph.validate().is_ok());
    }

    #[test]
    fn public_to_protected_collections_relationship_is_rejected() {
        let mut graph = fixture();
        graph.relationships.push(ProgrammeRelationship {
            from: "hall_of_memory".to_owned(),
            to: "secure_collections".to_owned(),
            relationship_type: "uncontrolled_public_adjacency".to_owned(),
            priority: RelationshipPriority::Required,
        });

        let issue = graph
            .validate()
            .expect_err("unsafe direct relationship must fail");
        assert_eq!(issue.code, "public_collections_direct_relationship");
    }

    #[test]
    fn collections_route_cannot_cross_public_space() {
        let mut graph = fixture();
        let collections = graph
            .circulation_systems
            .iter_mut()
            .find(|system| system.access_class == CirculationAccessClass::Collections)
            .expect("collections route exists");
        collections.sequence.insert(1, "hall_of_memory".to_owned());

        let issue = graph.validate().expect_err("public crossing must fail");
        assert_eq!(issue.code, "circulation_access_class_violation");
    }

    #[test]
    fn disconnected_route_sequence_is_rejected() {
        let mut graph = fixture();
        let public = graph
            .circulation_systems
            .iter_mut()
            .find(|system| system.access_class == CirculationAccessClass::Public)
            .expect("public route exists");
        public.sequence = vec!["forecourt".to_owned(), "public_amenities".to_owned()];

        let issue = graph
            .validate()
            .expect_err("disconnected public route must fail");
        assert_eq!(issue.code, "circulation_access_class_violation");
    }
}
