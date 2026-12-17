// Copyright (C) 2026 Tristan Stoltz / Luminous Dynamics
// SPDX-License-Identifier: Apache-2.0 OR MIT

//! Deterministic, rights-aware asset manifest core.
//!
//! This crate is deliberately the first compiler slice, not a full Blender,
//! USD, glTF, texture, or rendering pipeline. It validates the declared asset
//! contract and computes content/recipe fingerprints before any build adapter
//! is allowed to mutate or publish artifacts.

use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use std::error::Error;
use std::fmt::{Display, Formatter};

pub const MANIFEST_SCHEMA_V1: &str = "symtropy.asset-manifest/1";
const MANIFEST_HASH_CONTEXT: &str = "symtropy.asset.manifest.v1";
const RECIPE_HASH_CONTEXT: &str = "symtropy.asset.recipe.v1";

/// A lowercase 256-bit BLAKE3 digest encoded as 64 hexadecimal characters.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq, PartialOrd, Ord)]
#[serde(transparent)]
pub struct Digest(String);

impl Digest {
    pub fn parse(value: impl Into<String>) -> Result<Self, AssetManifestError> {
        let value = value.into();
        if value.len() != 64
            || !value
                .bytes()
                .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
        {
            return Err(AssetManifestError::new(
                "digest must be 64 lowercase hexadecimal characters",
            ));
        }
        Ok(Self(value))
    }

    pub fn from_bytes(bytes: &[u8]) -> Self {
        Self(blake3::hash(bytes).to_hex().to_string())
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }

    fn is_valid(&self) -> bool {
        self.0.len() == 64
            && self
                .0
                .bytes()
                .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
    }
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum SourceKind {
    Authored,
    Procedural,
    Photogrammetry,
    Scan,
    Licensed,
    AiAssisted,
    Composite,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct SourceRecord {
    pub kind: SourceKind,
    pub media_type: String,
    pub digest_blake3: Digest,
    /// Stable URI or repository-relative locator; not used as a substitute for the digest.
    pub origin: String,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum RightsStatus {
    Owned,
    ApprovedCc0,
    ApprovedAttribution,
    QuarantineReview,
    Rejected,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct RightsRecord {
    pub status: RightsStatus,
    pub license_id: String,
    pub license_url: Option<String>,
    pub evidence_digest_blake3: Digest,
    pub redistribution_allowed: bool,
    pub modification_allowed: bool,
    pub commercial_use_allowed: bool,
    pub attribution: Option<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(tag = "state", rename_all = "snake_case", deny_unknown_fields)]
pub enum AiProvenance {
    NotAi,
    Known {
        provider: String,
        model: Option<String>,
        terms_digest_blake3: Digest,
        input_digests_blake3: Vec<Digest>,
    },
    Unknown,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct BuildRecipe {
    pub compiler: String,
    pub profile: String,
    pub seed: Option<u64>,
    /// BTreeMap makes key order explicit in the canonical JSON representation.
    pub inputs: BTreeMap<String, Digest>,
    pub parameters: BTreeMap<String, String>,
    pub tools: BTreeMap<String, String>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq, PartialOrd, Ord)]
#[serde(deny_unknown_fields)]
pub struct RepresentationIntent {
    pub kind: String,
    pub target: String,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ReviewStatus {
    Pending,
    Approved,
    Rejected,
    NotApplicable,
    Inconclusive,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct ReviewRecord {
    pub rights: ReviewStatus,
    pub art_direction: ReviewStatus,
    pub technical: ReviewStatus,
    pub physical: ReviewStatus,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct AssetManifest {
    pub schema: String,
    pub asset_id: String,
    pub display_name: String,
    pub source: SourceRecord,
    pub rights: RightsRecord,
    pub ai_provenance: AiProvenance,
    pub recipe: BuildRecipe,
    pub representations: Vec<RepresentationIntent>,
    pub review: ReviewRecord,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AssetManifestError {
    message: String,
}

impl AssetManifestError {
    fn new(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
        }
    }
}

impl Display for AssetManifestError {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(&self.message)
    }
}

impl Error for AssetManifestError {}

impl AssetManifest {
    /// Validate manifest structure, rights eligibility, AI provenance and recipe.
    ///
    /// Pending art/technical reviews are valid for planning. Call
    /// validate_release_state before release; external qualification receipts
    /// remain required even when that policy-state check succeeds.
    pub fn validate(&self) -> Result<(), AssetManifestError> {
        if self.schema != MANIFEST_SCHEMA_V1 {
            return Err(AssetManifestError::new("unsupported manifest schema"));
        }
        if !valid_asset_id(&self.asset_id) {
            return Err(AssetManifestError::new(concat!(
                "asset_id must be lowercase namespaced ASCII using letters, digits, '.', '-' ",
                "or '_'"
            )));
        }
        if self.display_name.trim().is_empty() {
            return Err(AssetManifestError::new("display_name must not be empty"));
        }
        if self.source.media_type.trim().is_empty() || self.source.origin.trim().is_empty() {
            return Err(AssetManifestError::new(
                "source media_type and origin must not be empty",
            ));
        }
        if !self.source.digest_blake3.is_valid() {
            return Err(AssetManifestError::new("source digest is malformed"));
        }
        if !self.rights.evidence_digest_blake3.is_valid() {
            return Err(AssetManifestError::new(
                "rights evidence digest is malformed",
            ));
        }
        if self.rights.license_id.trim().is_empty() {
            return Err(AssetManifestError::new("license_id must not be empty"));
        }
        match self.rights.status {
            RightsStatus::Owned | RightsStatus::ApprovedCc0 | RightsStatus::ApprovedAttribution => {
                if !self.rights.redistribution_allowed
                    || !self.rights.modification_allowed
                    || !self.rights.commercial_use_allowed
                {
                    return Err(AssetManifestError::new(concat!(
                        "production rights must explicitly permit redistribution, modification, ",
                        "and commercial use"
                    )));
                }
                if self.rights.status == RightsStatus::ApprovedCc0
                    && self.rights.license_id != "CC0-1.0"
                {
                    return Err(AssetManifestError::new(
                        "approved_cc0 status requires the CC0-1.0 license identifier",
                    ));
                }
                if self.rights.status == RightsStatus::ApprovedAttribution
                    && self
                        .rights
                        .attribution
                        .as_deref()
                        .is_none_or(|value| value.trim().is_empty())
                {
                    return Err(AssetManifestError::new(
                        "approved attribution license requires attribution text",
                    ));
                }
            }
            RightsStatus::QuarantineReview => {
                return Err(AssetManifestError::new(
                    "asset is quarantined pending rights review",
                ));
            }
            RightsStatus::Rejected => {
                return Err(AssetManifestError::new("asset rights status is rejected"));
            }
        }

        match &self.ai_provenance {
            AiProvenance::NotAi => {
                if self.source.kind == SourceKind::AiAssisted {
                    return Err(AssetManifestError::new(
                        "AI-assisted source cannot be marked not_ai",
                    ));
                }
            }
            AiProvenance::Known {
                provider,
                terms_digest_blake3,
                input_digests_blake3,
                ..
            } => {
                if self.source.kind != SourceKind::AiAssisted {
                    return Err(AssetManifestError::new(
                        "known AI provenance requires source kind ai_assisted",
                    ));
                }
                if provider.trim().is_empty() || !terms_digest_blake3.is_valid() {
                    return Err(AssetManifestError::new(
                        "known AI provenance requires provider and valid terms digest",
                    ));
                }
                if input_digests_blake3.iter().any(|digest| !digest.is_valid()) {
                    return Err(AssetManifestError::new(
                        "AI input provenance contains a malformed digest",
                    ));
                }
            }
            AiProvenance::Unknown => {
                if self.source.kind != SourceKind::AiAssisted {
                    return Err(AssetManifestError::new(
                        "unknown AI provenance requires source kind ai_assisted",
                    ));
                }
                return Err(AssetManifestError::new(
                    "unknown AI provenance is quarantined from production",
                ));
            }
        }

        if self.recipe.compiler.trim().is_empty() || self.recipe.profile.trim().is_empty() {
            return Err(AssetManifestError::new(
                "recipe compiler and profile must not be empty",
            ));
        }
        if self.recipe.inputs.is_empty() || self.recipe.tools.is_empty() {
            return Err(AssetManifestError::new(
                "recipe requires declared input digests and pinned tool versions",
            ));
        }
        match self.recipe.inputs.get("source") {
            Some(digest) if digest == &self.source.digest_blake3 => {}
            Some(_) => {
                return Err(AssetManifestError::new(
                    "recipe source input digest does not match source record",
                ));
            }
            None => {
                return Err(AssetManifestError::new(
                    "recipe must include the source input digest",
                ));
            }
        }
        if self.recipe.inputs.values().any(|digest| !digest.is_valid()) {
            return Err(AssetManifestError::new(
                "recipe contains a malformed input digest",
            ));
        }
        if self
            .recipe
            .tools
            .iter()
            .any(|(name, version)| name.trim().is_empty() || version.trim().is_empty())
        {
            return Err(AssetManifestError::new(
                "every build tool must have a name and pinned version or digest",
            ));
        }
        if self.representations.is_empty() {
            return Err(AssetManifestError::new(
                "at least one output representation must be declared",
            ));
        }
        let mut unique = self.representations.clone();
        unique.sort();
        unique.dedup();
        if unique.len() != self.representations.len() {
            return Err(AssetManifestError::new(
                "duplicate representation intent is not permitted",
            ));
        }
        if self
            .representations
            .iter()
            .any(|item| item.kind.trim().is_empty() || item.target.trim().is_empty())
        {
            return Err(AssetManifestError::new(
                "representation kind and target must not be empty",
            ));
        }
        Ok(())
    }

    /// Check whether the manifest's declared review state is sufficient for release.
    ///
    /// This is only a policy-state check. It does not execute visual, topology,
    /// physics, runtime, or rights-evidence verification; those require separate
    /// qualification receipts.
    pub fn validate_release_state(&self) -> Result<(), AssetManifestError> {
        self.validate()?;
        for (name, status) in [
            ("rights", self.review.rights),
            ("art_direction", self.review.art_direction),
            ("technical", self.review.technical),
        ] {
            if status != ReviewStatus::Approved {
                return Err(AssetManifestError::new(format!(
                    "{name} review is not approved"
                )));
            }
        }
        let requires_physics = self
            .representations
            .iter()
            .any(|representation| representation.kind == "mass-properties");
        if requires_physics && self.review.physical != ReviewStatus::Approved {
            return Err(AssetManifestError::new(
                "physical review is not approved for a mass-properties representation",
            ));
        }
        if !requires_physics
            && !matches!(
                self.review.physical,
                ReviewStatus::Approved | ReviewStatus::NotApplicable
            )
        {
            return Err(AssetManifestError::new(
                "physical review must be approved or explicitly not_applicable",
            ));
        }
        Ok(())
    }

    /// Fingerprint the complete validated manifest.
    ///
    /// This is a versioned canonicalization contract: struct field order is
    /// fixed, maps are BTreeMaps, and the serde_json version is pinned by the
    /// workspace lockfile. Changing this representation requires a new hash
    /// context/schema version rather than silently changing existing keys.
    pub fn manifest_fingerprint(&self) -> Result<Digest, AssetManifestError> {
        self.validate()?;
        let mut canonical = self.clone();
        canonical.representations.sort();
        let bytes = serde_json::to_vec(&canonical).map_err(|error| {
            AssetManifestError::new(format!("manifest serialization failed: {error}"))
        })?;
        let mut hasher = blake3::Hasher::new_derive_key(MANIFEST_HASH_CONTEXT);
        hasher.update(&bytes);
        Ok(Digest(hasher.finalize().to_hex().to_string()))
    }

    /// Fingerprint only build-relevant inputs and parameters.
    pub fn recipe_fingerprint(&self) -> Result<Digest, AssetManifestError> {
        self.validate()?;
        let bytes = serde_json::to_vec(&self.recipe).map_err(|error| {
            AssetManifestError::new(format!("recipe serialization failed: {error}"))
        })?;
        let mut hasher = blake3::Hasher::new_derive_key(RECIPE_HASH_CONTEXT);
        hasher.update(&bytes);
        Ok(Digest(hasher.finalize().to_hex().to_string()))
    }
}

/// Hash source bytes with a domain-separated BLAKE3 context and length prefix.
pub fn source_digest(bytes: &[u8]) -> Digest {
    Digest::from_bytes(bytes)
}

fn valid_asset_id(value: &str) -> bool {
    let mut segments = value.split('.');
    let first = match segments.next() {
        Some(segment) if !segment.is_empty() => segment,
        _ => return false,
    };
    if !valid_id_segment(first) {
        return false;
    }
    segments.all(valid_id_segment)
}

fn valid_id_segment(value: &str) -> bool {
    !value.is_empty()
        && value.bytes().all(|byte| {
            byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-' || byte == b'_'
        })
}

pub const BUILD_GRAPH_SCHEMA_V1: &str = "symtropy.asset-build-graph/1";
const BUILD_NODE_HASH_CONTEXT: &str = "symtropy.asset.build-node.v1";
const BUILD_PLAN_HASH_CONTEXT: &str = "symtropy.asset.build-plan.v1";

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ReproducibilityClass {
    ByteDeterministic,
    SemanticDeterministic,
    PerceptualDeterministic,
    NonDeterministic,
}

/// One transformation in the asset build DAG.
///
/// A node only describes a transformation. It does not run the tool. All
/// external inputs are content digests, tool versions are explicit, and
/// dependencies refer to other node IDs in the same graph.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct BuildNode {
    pub node_id: String,
    pub transform: String,
    pub profile: String,
    pub source_inputs: BTreeMap<String, Digest>,
    pub dependencies: Vec<String>,
    pub parameters: BTreeMap<String, String>,
    pub tools: BTreeMap<String, String>,
    /// Explicit target/platform/render environment that can affect output.
    pub execution_environment: BTreeMap<String, String>,
    pub reproducibility: ReproducibilityClass,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct AssetBuildGraph {
    pub schema: String,
    pub nodes: Vec<BuildNode>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct PlannedBuildNode {
    pub node_id: String,
    pub dependencies: Vec<String>,
    pub fingerprint: Digest,
    /// False for nondeterministic nodes and every descendant of such a node.
    pub cacheable: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct AssetBuildPlan {
    pub schema: String,
    /// Deterministic topological order; ties are broken by node ID.
    pub nodes: Vec<PlannedBuildNode>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AssetBuildGraphError {
    message: String,
}

impl AssetBuildGraphError {
    fn new(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
        }
    }
}

impl Display for AssetBuildGraphError {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(&self.message)
    }
}

impl Error for AssetBuildGraphError {}

#[derive(Serialize)]
struct BuildNodeFingerprintPayload<'a> {
    schema: &'static str,
    node_id: &'a str,
    transform: &'a str,
    profile: &'a str,
    source_inputs: &'a BTreeMap<String, Digest>,
    dependency_fingerprints: BTreeMap<String, Digest>,
    parameters: &'a BTreeMap<String, String>,
    tools: &'a BTreeMap<String, String>,
    execution_environment: &'a BTreeMap<String, String>,
    reproducibility: ReproducibilityClass,
}

impl AssetBuildGraph {
    /// Validate the graph and return its deterministic topological plan.
    ///
    /// This function performs no IO and executes no transformations. It rejects
    /// missing dependencies, duplicate IDs, invalid digests and dependency
    /// cycles. A nondeterministic node makes all descendants non-cacheable.
    pub fn plan(&self) -> Result<AssetBuildPlan, AssetBuildGraphError> {
        if self.schema != BUILD_GRAPH_SCHEMA_V1 {
            return Err(AssetBuildGraphError::new(
                "unsupported asset build graph schema",
            ));
        }
        if self.nodes.is_empty() {
            return Err(AssetBuildGraphError::new(
                "asset build graph must contain at least one node",
            ));
        }

        let mut nodes_by_id = BTreeMap::<String, &BuildNode>::new();
        for node in &self.nodes {
            if !valid_asset_id(&node.node_id) {
                return Err(AssetBuildGraphError::new(format!(
                    "invalid build node ID: {}",
                    node.node_id
                )));
            }
            if node.transform.trim().is_empty() || node.profile.trim().is_empty() {
                return Err(AssetBuildGraphError::new(format!(
                    "build node {} requires a transform and profile",
                    node.node_id
                )));
            }
            if node.source_inputs.is_empty() && node.dependencies.is_empty() {
                return Err(AssetBuildGraphError::new(format!(
                    "build node {} has no source inputs or dependencies",
                    node.node_id
                )));
            }
            let unique_dependencies: BTreeSet<&String> = node.dependencies.iter().collect();
            if unique_dependencies.len() != node.dependencies.len() {
                return Err(AssetBuildGraphError::new(format!(
                    "build node {} contains duplicate dependencies",
                    node.node_id
                )));
            }
            if node
                .source_inputs
                .iter()
                .any(|(name, digest)| name.trim().is_empty() || !digest.is_valid())
            {
                return Err(AssetBuildGraphError::new(format!(
                    "build node {} has an invalid source input",
                    node.node_id
                )));
            }
            if node.tools.is_empty()
                || node
                    .tools
                    .iter()
                    .any(|(name, version)| name.trim().is_empty() || version.trim().is_empty())
            {
                return Err(AssetBuildGraphError::new(format!(
                    "build node {} requires pinned tool identities",
                    node.node_id
                )));
            }
            if !node.execution_environment.contains_key("target")
                || node
                    .execution_environment
                    .iter()
                    .any(|(name, value)| name.trim().is_empty() || value.trim().is_empty())
            {
                return Err(AssetBuildGraphError::new(format!(
                    "build node {} requires an explicit execution environment including target",
                    node.node_id
                )));
            }
            if nodes_by_id.insert(node.node_id.clone(), node).is_some() {
                return Err(AssetBuildGraphError::new(format!(
                    "duplicate build node ID: {}",
                    node.node_id
                )));
            }
        }

        let mut indegree = BTreeMap::<String, usize>::new();
        let mut children = BTreeMap::<String, BTreeSet<String>>::new();
        for node in &self.nodes {
            indegree.insert(node.node_id.clone(), node.dependencies.len());
            for dependency in &node.dependencies {
                if dependency == &node.node_id {
                    return Err(AssetBuildGraphError::new(format!(
                        "build node {} depends on itself",
                        node.node_id
                    )));
                }
                if !nodes_by_id.contains_key(dependency) {
                    return Err(AssetBuildGraphError::new(format!(
                        "build node {} references missing dependency {}",
                        node.node_id, dependency
                    )));
                }
                children
                    .entry(dependency.clone())
                    .or_default()
                    .insert(node.node_id.clone());
            }
        }

        let mut ready: BTreeSet<String> = indegree
            .iter()
            .filter(|(_, degree)| **degree == 0)
            .map(|(node_id, _)| node_id.clone())
            .collect();
        let mut fingerprints = BTreeMap::<String, Digest>::new();
        let mut cacheable_by_node = BTreeMap::<String, bool>::new();
        let mut planned = Vec::with_capacity(self.nodes.len());

        while let Some(node_id) = ready.pop_first() {
            let node = nodes_by_id.get(&node_id).copied().ok_or_else(|| {
                AssetBuildGraphError::new(format!(
                    "internal planner error: node {} disappeared",
                    node_id
                ))
            })?;

            let mut dependency_fingerprints = BTreeMap::new();
            let mut dependencies_cacheable = true;
            for dependency in &node.dependencies {
                let fingerprint = fingerprints.get(dependency).cloned().ok_or_else(|| {
                    AssetBuildGraphError::new(format!(
                        "internal planner error: dependency {} was not planned",
                        dependency
                    ))
                })?;
                dependency_fingerprints.insert(dependency.clone(), fingerprint);
                dependencies_cacheable &=
                    cacheable_by_node.get(dependency).copied().unwrap_or(false);
            }

            let payload = BuildNodeFingerprintPayload {
                schema: BUILD_GRAPH_SCHEMA_V1,
                node_id: &node.node_id,
                transform: &node.transform,
                profile: &node.profile,
                source_inputs: &node.source_inputs,
                dependency_fingerprints,
                parameters: &node.parameters,
                tools: &node.tools,
                execution_environment: &node.execution_environment,
                reproducibility: node.reproducibility,
            };
            let bytes = serde_json::to_vec(&payload).map_err(|error| {
                AssetBuildGraphError::new(format!("build node serialization failed: {error}"))
            })?;
            let mut hasher = blake3::Hasher::new_derive_key(BUILD_NODE_HASH_CONTEXT);
            hasher.update(&bytes);
            let fingerprint = Digest(hasher.finalize().to_hex().to_string());
            let cacheable = node.reproducibility != ReproducibilityClass::NonDeterministic
                && dependencies_cacheable;

            fingerprints.insert(node_id.clone(), fingerprint.clone());
            cacheable_by_node.insert(node_id.clone(), cacheable);
            planned.push(PlannedBuildNode {
                node_id: node_id.clone(),
                dependencies: node
                    .dependencies
                    .iter()
                    .cloned()
                    .collect::<BTreeSet<_>>()
                    .into_iter()
                    .collect(),
                fingerprint,
                cacheable,
            });

            if let Some(dependents) = children.get(&node_id) {
                for dependent in dependents {
                    let remaining = indegree.get_mut(dependent).ok_or_else(|| {
                        AssetBuildGraphError::new(format!(
                            "internal planner error: missing indegree for {}",
                            dependent
                        ))
                    })?;
                    *remaining = (*remaining).saturating_sub(1);
                    if *remaining == 0 {
                        ready.insert(dependent.clone());
                    }
                }
            }
        }

        if planned.len() != self.nodes.len() {
            return Err(AssetBuildGraphError::new(
                "asset build graph contains a dependency cycle",
            ));
        }

        Ok(AssetBuildPlan {
            schema: BUILD_GRAPH_SCHEMA_V1.to_owned(),
            nodes: planned,
        })
    }
}

impl AssetBuildPlan {
    /// Fingerprint the complete ordered plan, excluding wall-clock data.
    pub fn fingerprint(&self) -> Result<Digest, AssetBuildGraphError> {
        let bytes = serde_json::to_vec(self).map_err(|error| {
            AssetBuildGraphError::new(format!("build plan serialization failed: {error}"))
        })?;
        let mut hasher = blake3::Hasher::new_derive_key(BUILD_PLAN_HASH_CONTEXT);
        hasher.update(&bytes);
        Ok(Digest(hasher.finalize().to_hex().to_string()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn build_node(
        node_id: &str,
        source_digest: Option<Digest>,
        dependencies: &[&str],
    ) -> BuildNode {
        let mut source_inputs = BTreeMap::new();
        if let Some(digest) = source_digest {
            source_inputs.insert("source".to_owned(), digest);
        }
        let mut tools = BTreeMap::new();
        tools.insert("symtropy-assetc".to_owned(), "0.1.0".to_owned());

        BuildNode {
            node_id: node_id.to_owned(),
            transform: "normalize-mesh".to_owned(),
            profile: "desktop-simulation".to_owned(),
            source_inputs,
            dependencies: dependencies
                .iter()
                .map(|value| (*value).to_owned())
                .collect(),
            parameters: BTreeMap::new(),
            tools,
            execution_environment: BTreeMap::from([
                ("target".to_owned(), "x86_64-unknown-linux-gnu".to_owned()),
                ("renderer".to_owned(), "bevy-0.19".to_owned()),
            ]),
            reproducibility: ReproducibilityClass::ByteDeterministic,
        }
    }

    fn test_build_graph() -> AssetBuildGraph {
        let root = build_node(
            "seedworks.source.pump",
            Some(source_digest(b"source mesh")),
            &[],
        );
        let mut derived = build_node(
            "seedworks.normalized.pump",
            None,
            &["seedworks.source.pump"],
        );
        derived.transform = "normalize-and-triangulate".to_owned();

        AssetBuildGraph {
            schema: BUILD_GRAPH_SCHEMA_V1.to_owned(),
            nodes: vec![derived, root],
        }
    }

    #[test]
    fn build_graph_plan_is_order_independent_and_topological() {
        let graph = test_build_graph();
        let first = graph.plan().expect("valid graph must plan");
        let mut shuffled = graph.clone();
        shuffled.nodes.reverse();
        let second = shuffled.plan().expect("shuffled graph must plan");

        assert_eq!(first, second);
        assert_eq!(first.nodes[0].node_id, "seedworks.source.pump");
        assert_eq!(first.nodes[1].node_id, "seedworks.normalized.pump");
        assert_eq!(first.fingerprint().unwrap(), second.fingerprint().unwrap());
    }

    #[test]
    fn build_graph_fingerprint_propagates_tool_changes() {
        let graph = test_build_graph();
        let before = graph.plan().unwrap();
        let mut changed = graph;
        changed.nodes[1]
            .tools
            .insert("symtropy-assetc".to_owned(), "0.1.1".to_owned());
        let after = changed.plan().unwrap();

        assert_ne!(before.nodes[0].fingerprint, after.nodes[0].fingerprint);
        assert_ne!(before.nodes[1].fingerprint, after.nodes[1].fingerprint);
    }

    #[test]
    fn build_graph_fingerprint_propagates_environment_changes() {
        let graph = test_build_graph();
        let before = graph.plan().unwrap();
        let mut changed = graph;
        changed.nodes[1]
            .execution_environment
            .insert("renderer".to_owned(), "bevy-0.20.1".to_owned());
        let after = changed.plan().unwrap();

        assert_ne!(before.nodes[0].fingerprint, after.nodes[0].fingerprint);
        assert_ne!(before.nodes[1].fingerprint, after.nodes[1].fingerprint);
    }

    #[test]
    fn nondeterministic_nodes_disable_descendant_caching() {
        let mut graph = test_build_graph();
        graph.nodes[1].reproducibility = ReproducibilityClass::NonDeterministic;
        let plan = graph.plan().unwrap();

        assert!(plan.nodes.iter().all(|node| !node.cacheable));
    }

    #[test]
    fn build_graph_rejects_duplicate_dependencies_and_missing_target_environment() {
        let mut duplicate = test_build_graph();
        duplicate.nodes[0]
            .dependencies
            .push("seedworks.source.pump".to_owned());
        assert!(duplicate.plan().is_err());

        let mut missing_target = test_build_graph();
        missing_target.nodes[1]
            .execution_environment
            .remove("target");
        assert!(missing_target.plan().is_err());
    }

    #[test]
    fn build_graph_rejects_missing_dependencies_and_cycles() {
        let mut missing = test_build_graph();
        missing.nodes[0]
            .dependencies
            .push("missing.node".to_owned());
        assert!(missing.plan().is_err());

        let mut cycle = test_build_graph();
        cycle.nodes[1]
            .dependencies
            .push("seedworks.normalized.pump".to_owned());
        assert!(cycle.plan().is_err());
    }

    fn test_manifest() -> AssetManifest {
        let source_digest = source_digest(b"fixture source");
        let evidence_digest = source_digest(b"rights evidence");
        let mut inputs = BTreeMap::new();
        inputs.insert("source".to_owned(), source_digest.clone());

        let mut parameters = BTreeMap::new();
        parameters.insert("meters_per_unit".to_owned(), "1".to_owned());

        let mut tools = BTreeMap::new();
        tools.insert("blender".to_owned(), "5.2.6".to_owned());
        tools.insert("symtropy-assetc".to_owned(), "0.1.0".to_owned());

        AssetManifest {
            schema: MANIFEST_SCHEMA_V1.to_owned(),
            asset_id: "seedworks.infrastructure.water-pump.v001".to_owned(),
            display_name: "Seedworks Water Pump".to_owned(),
            source: SourceRecord {
                kind: SourceKind::Procedural,
                media_type: "application/vnd.blender".to_owned(),
                digest_blake3: source_digest,
                origin: "repo://assets/water-pump.blend".to_owned(),
            },
            rights: RightsRecord {
                status: RightsStatus::Owned,
                license_id: "Apache-2.0 OR MIT".to_owned(),
                license_url: None,
                evidence_digest_blake3: evidence_digest,
                redistribution_allowed: true,
                modification_allowed: true,
                commercial_use_allowed: true,
                attribution: Some("Luminous Dynamics".to_owned()),
            },
            ai_provenance: AiProvenance::NotAi,
            recipe: BuildRecipe {
                compiler: "symtropy-assetc/0.1.0".to_owned(),
                profile: "desktop-simulation".to_owned(),
                seed: Some(184_467),
                inputs,
                parameters,
                tools,
            },
            representations: vec![
                RepresentationIntent {
                    kind: "visual".to_owned(),
                    target: "gltf2-glb".to_owned(),
                },
                RepresentationIntent {
                    kind: "mass-properties".to_owned(),
                    target: "closed-solid-uniform-density".to_owned(),
                },
            ],
            review: ReviewRecord {
                rights: ReviewStatus::Approved,
                art_direction: ReviewStatus::Pending,
                technical: ReviewStatus::Pending,
                physical: ReviewStatus::Pending,
            },
        }
    }

    #[test]
    fn release_state_requires_each_relevant_review() {
        let mut manifest = test_manifest();
        assert!(manifest.validate().is_ok());
        assert!(manifest.validate_release_state().is_err());

        manifest.review.art_direction = ReviewStatus::Approved;
        manifest.review.technical = ReviewStatus::Approved;
        manifest.review.physical = ReviewStatus::Approved;
        assert!(manifest.validate_release_state().is_ok());

        manifest.review.physical = ReviewStatus::NotApplicable;
        assert!(manifest.validate_release_state().is_err());
    }

    #[test]
    fn manifest_fingerprint_is_independent_of_representation_order() {
        let left = test_manifest();
        let mut right = test_manifest();
        right.representations.reverse();
        assert_eq!(
            left.manifest_fingerprint().unwrap(),
            right.manifest_fingerprint().unwrap()
        );
    }

    #[test]
    fn manifest_deserialization_rejects_unknown_fields() {
        let mut value = serde_json::to_value(test_manifest()).unwrap();
        value["unreviewed_release_override"] = serde_json::Value::Bool(true);
        assert!(serde_json::from_value::<AssetManifest>(value).is_err());
    }

    #[test]
    fn valid_owned_asset_passes() {
        assert!(test_manifest().validate().is_ok());
    }

    #[test]
    fn recipe_source_digest_mismatch_blocks() {
        let mut manifest = test_manifest();
        manifest
            .recipe
            .inputs
            .insert("source".to_owned(), source_digest(b"different source"));
        assert!(manifest.validate().is_err());
    }

    #[test]
    fn quarantine_and_unknown_ai_fail_closed() {
        let mut rights_blocked = test_manifest();
        rights_blocked.rights.status = RightsStatus::QuarantineReview;
        assert!(rights_blocked.validate().is_err());

        let mut ai_blocked = test_manifest();
        ai_blocked.ai_provenance = AiProvenance::Unknown;
        assert!(ai_blocked.validate().is_err());
    }

    #[test]
    fn ai_provenance_requires_ai_assisted_source_kind() {
        let mut manifest = test_manifest();
        manifest.ai_provenance = AiProvenance::Known {
            provider: "example-provider".to_owned(),
            model: Some("example-model".to_owned()),
            terms_digest_blake3: source_digest(b"generator terms"),
            input_digests_blake3: vec![source_digest(b"input image")],
        };
        assert!(manifest.validate().is_err());

        manifest.source.kind = SourceKind::AiAssisted;
        assert!(manifest.validate().is_ok());
    }

    #[test]
    fn commercial_use_permission_is_a_hard_rights_gate() {
        let mut manifest = test_manifest();
        manifest.rights.commercial_use_allowed = false;
        assert!(manifest.validate().is_err());
    }

    #[test]
    fn approved_cc0_requires_an_explicit_cc0_identifier() {
        let mut manifest = test_manifest();
        manifest.rights.status = RightsStatus::ApprovedCc0;
        manifest.rights.license_id = "CC-BY-4.0".to_owned();
        assert!(manifest.validate().is_err());

        manifest.rights.license_id = "CC0-1.0".to_owned();
        assert!(manifest.validate().is_ok());
    }

    #[test]
    fn approved_attribution_requires_credit() {
        let mut manifest = test_manifest();
        manifest.rights.status = RightsStatus::ApprovedAttribution;
        manifest.rights.attribution = None;
        assert!(manifest.validate().is_err());
    }

    #[test]
    fn ids_are_stable_and_restricted() {
        assert!(valid_asset_id("seedworks.infrastructure.water-pump.v001"));
        assert!(!valid_asset_id("Seedworks.water-pump"));
        assert!(!valid_asset_id("seedworks..water-pump"));
        assert!(!valid_asset_id("../outside"));
    }

    #[test]
    fn map_insertion_order_does_not_change_recipe_fingerprint() {
        let mut left = test_manifest();
        let mut right = test_manifest();
        let mut left_parameters = BTreeMap::new();
        left_parameters.insert("a".to_owned(), "1".to_owned());
        left_parameters.insert("z".to_owned(), "2".to_owned());
        let mut right_parameters = BTreeMap::new();
        right_parameters.insert("z".to_owned(), "2".to_owned());
        right_parameters.insert("a".to_owned(), "1".to_owned());
        left.recipe.parameters = left_parameters;
        right.recipe.parameters = right_parameters;

        assert_eq!(
            left.recipe_fingerprint().expect("left fingerprint"),
            right.recipe_fingerprint().expect("right fingerprint")
        );
    }

    #[test]
    fn changing_seed_changes_recipe_fingerprint() {
        let left = test_manifest();
        let mut right = test_manifest();
        right.recipe.seed = Some(184_468);
        assert_ne!(
            left.recipe_fingerprint().expect("left fingerprint"),
            right.recipe_fingerprint().expect("right fingerprint")
        );
    }

    #[test]
    fn source_hash_is_content_sensitive_and_fixed_width() {
        let first = source_digest(b"same");
        let second = source_digest(b"same");
        let third = source_digest(b"different");
        assert_eq!(first, second);
        assert_ne!(first, third);
        assert_eq!(first.as_str().len(), 64);
        assert!(Digest::parse(first.as_str()).is_ok());
        assert_eq!(first.as_str(), blake3::hash(b"same").to_hex().as_str());
    }
}
