// Copyright (C) 2026 Tristan Stoltz / Luminous Dynamics
// SPDX-License-Identifier: Apache-2.0 OR MIT

//! Engine-neutral render intent and capability negotiation.
//!
//! This crate describes what a scene requires and what a renderer can provide.
//! It deliberately does not depend on Bevy, wgpu, a GPU API, or a window system.
//! An engine adapter may translate a RenderPlan into concrete renderer settings,
//! but may not silently reinterpret a blocked or degraded plan as a pass.

use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;
use std::error::Error;
use std::fmt::{Display, Formatter};

pub const RENDER_PROFILE_SCHEMA_V1: &str = "symtropy.render-profile/1";
pub const BACKEND_CAPABILITIES_SCHEMA_V1: &str = "symtropy.render-backend-capabilities/1";
pub const RENDER_PLAN_SCHEMA_V1: &str = "symtropy.render-plan/1";

const RENDER_PROFILE_HASH_CONTEXT: &str = "symtropy.render.profile.v1";
const RENDER_BACKEND_HASH_CONTEXT: &str = "symtropy.render.backend.v1";
const RENDER_PLAN_HASH_CONTEXT: &str = "symtropy.render.plan.v1";

fn fingerprint_serializable<T: Serialize>(
    value: &T,
    context: &'static str,
) -> Result<String, RenderContractError> {
    let bytes = serde_json::to_vec(value).map_err(|error| {
        RenderContractError::new(format!("render contract serialization failed: {error}"))
    })?;
    let mut hasher = blake3::Hasher::new_derive_key(context);
    hasher.update(&bytes);
    Ok(hasher.finalize().to_hex().to_string())
}

/// Intended class of rendered work.
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq, PartialOrd, Ord)]
#[serde(rename_all = "snake_case")]
pub enum RenderProfileKind {
    Portable,
    DesktopBalanced,
    DesktopHighRefresh,
    MobileBalanced,
    Cinematic,
    ScientificInspection,
}

/// Deployment class for which a profile is qualified.
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq, PartialOrd, Ord)]
#[serde(rename_all = "snake_case")]
pub enum TargetPlatform {
    Web,
    Mobile,
    Desktop,
    Offline,
}

/// Whether the output is expected to meet a real-time frame deadline or is rendered offline.
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq, PartialOrd, Ord)]
#[serde(rename_all = "snake_case")]
pub enum PerformanceMode {
    Realtime,
    Offline,
}

/// Renderer features are capabilities, not promises that a particular backend implements them.
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq, PartialOrd, Ord)]
#[serde(rename_all = "snake_case")]
pub enum RenderFeature {
    RasterPbr,
    ScreenSpaceTransmission,
    MeshShaders,
    RayTracing,
    TemporalDenoising,
    CalibratedColorOutput,
    UnitsAndScaleOverlay,
    UncertaintyVisualization,
    GpuTimestampQueries,
    OffscreenCapture,
    ComputeShaders,
}

/// A feature that must exist or may be omitted with an explicit degraded result.
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq, PartialOrd, Ord)]
#[serde(rename_all = "snake_case")]
pub enum FeatureImportance {
    Required,
    Optional,
}

/// Requested output and performance envelope.
///
/// These are target budgets. They are not measured performance values.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct QualityBudget {
    pub resolution_px: [u32; 2],
    /// Output cadence. For offline profiles this does not imply a realtime render deadline.
    pub target_fps: u32,
    pub performance_mode: PerformanceMode,
    /// Present only for realtime profiles; None for offline rendering.
    pub p95_frame_budget_ms: Option<f32>,
    /// Present only for realtime profiles; None for offline rendering.
    pub p99_frame_budget_ms: Option<f32>,
    /// Fraction of reported GPU memory reserved for OS, driver, engine and transient work.
    pub reserve_gpu_memory_fraction: f64,
}

impl QualityBudget {
    pub fn validate(&self) -> Result<(), RenderContractError> {
        if self.resolution_px[0] == 0 || self.resolution_px[1] == 0 {
            return Err(RenderContractError::new(
                "render resolution must be non-zero",
            ));
        }
        if self.target_fps == 0 {
            return Err(RenderContractError::new("target_fps must be non-zero"));
        }
        match self.performance_mode {
            PerformanceMode::Realtime => {
                let (Some(p95), Some(p99)) = (self.p95_frame_budget_ms, self.p99_frame_budget_ms)
                else {
                    return Err(RenderContractError::new(
                        "realtime profiles require both p95 and p99 frame budgets",
                    ));
                };
                if !p95.is_finite() || !p99.is_finite() || p95 <= 0.0 || p99 < p95 {
                    return Err(RenderContractError::new(
                        "realtime frame budgets must be finite, positive, and p99 must be >= p95",
                    ));
                }
                let frame_period_ms = 1000.0 / self.target_fps as f32;
                if p95 > frame_period_ms * 1.001 {
                    return Err(RenderContractError::new(
                        "p95 frame budget exceeds the target frame period",
                    ));
                }
            }
            PerformanceMode::Offline => {
                if self.p95_frame_budget_ms.is_some() || self.p99_frame_budget_ms.is_some() {
                    return Err(RenderContractError::new(
                        "offline profiles must not claim realtime p95/p99 frame budgets",
                    ));
                }
            }
        }
        if !self.reserve_gpu_memory_fraction.is_finite()
            || !(0.0..1.0).contains(&self.reserve_gpu_memory_fraction)
        {
            return Err(RenderContractError::new(
                "GPU memory reserve fraction must be finite and in [0, 1)",
            ));
        }
        Ok(())
    }
}

/// A portable description of the visual and performance intent for a scene.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct RenderProfile {
    pub schema: String,
    pub profile_id: String,
    pub kind: RenderProfileKind,
    pub target: TargetPlatform,
    pub quality: QualityBudget,
    pub required_features: BTreeSet<RenderFeature>,
    pub optional_features: BTreeSet<RenderFeature>,
    /// When false, a missing optional feature blocks the profile instead of producing a degraded plan.
    pub allow_degraded: bool,
}

impl RenderProfile {
    pub fn fingerprint(&self) -> Result<String, RenderContractError> {
        self.validate()?;
        fingerprint_serializable(self, RENDER_PROFILE_HASH_CONTEXT)
    }

    pub fn validate(&self) -> Result<(), RenderContractError> {
        if self.schema != RENDER_PROFILE_SCHEMA_V1 {
            return Err(RenderContractError::new(
                "unsupported render profile schema",
            ));
        }
        if self.profile_id.trim().is_empty() {
            return Err(RenderContractError::new("profile_id must not be empty"));
        }
        self.quality.validate()?;
        if self
            .required_features
            .intersection(&self.optional_features)
            .next()
            .is_some()
        {
            return Err(RenderContractError::new(
                "a render feature cannot be both required and optional",
            ));
        }
        if self.required_features.is_empty() && self.optional_features.is_empty() {
            return Err(RenderContractError::new(
                "render profile must declare at least one renderer capability",
            ));
        }
        Ok(())
    }

    /// Portable 720p profile. No vendor-specific or experimental feature is required.
    pub fn portable() -> Self {
        Self::new(
            "portable-720p",
            RenderProfileKind::Portable,
            TargetPlatform::Web,
            [1280, 720],
            60,
            PerformanceMode::Realtime,
            Some(16.67),
            Some(20.83),
            [RenderFeature::RasterPbr],
            [],
            true,
        )
    }

    /// Standard desktop gameplay profile.
    pub fn desktop_balanced() -> Self {
        Self::new(
            "desktop-balanced-1080p60",
            RenderProfileKind::DesktopBalanced,
            TargetPlatform::Desktop,
            [1920, 1080],
            60,
            PerformanceMode::Realtime,
            Some(16.67),
            Some(20.83),
            [RenderFeature::RasterPbr],
            [
                RenderFeature::ScreenSpaceTransmission,
                RenderFeature::GpuTimestampQueries,
                RenderFeature::ComputeShaders,
            ],
            true,
        )
    }

    /// High-refresh desktop target. Mesh shaders remain optional.
    pub fn desktop_high_refresh() -> Self {
        Self::new(
            "desktop-high-refresh-1440p120",
            RenderProfileKind::DesktopHighRefresh,
            TargetPlatform::Desktop,
            [2560, 1440],
            120,
            PerformanceMode::Realtime,
            Some(8.33),
            Some(10.42),
            [RenderFeature::RasterPbr],
            [
                RenderFeature::MeshShaders,
                RenderFeature::ScreenSpaceTransmission,
                RenderFeature::GpuTimestampQueries,
            ],
            true,
        )
    }

    /// Mobile/handheld profile. Compute-based effects are optional and may be omitted explicitly.
    pub fn mobile_balanced() -> Self {
        Self::new(
            "mobile-balanced-720p30",
            RenderProfileKind::MobileBalanced,
            TargetPlatform::Mobile,
            [1280, 720],
            30,
            PerformanceMode::Realtime,
            Some(33.33),
            Some(41.67),
            [RenderFeature::RasterPbr],
            [
                RenderFeature::ComputeShaders,
                RenderFeature::ScreenSpaceTransmission,
                RenderFeature::GpuTimestampQueries,
            ],
            true,
        )
    }

    /// Offline/cinematic output profile. Ray tracing and temporal denoising are optional experiments.
    pub fn cinematic() -> Self {
        Self::new(
            "cinematic-offline",
            RenderProfileKind::Cinematic,
            TargetPlatform::Offline,
            [3840, 2160],
            24,
            PerformanceMode::Offline,
            None,
            None,
            [RenderFeature::RasterPbr, RenderFeature::OffscreenCapture],
            [
                RenderFeature::RayTracing,
                RenderFeature::TemporalDenoising,
                RenderFeature::GpuTimestampQueries,
            ],
            true,
        )
    }

    /// Scientific visualization profile. Color, units and uncertainty semantics are required.
    pub fn scientific_inspection() -> Self {
        Self::new(
            "scientific-inspection-1440p60",
            RenderProfileKind::ScientificInspection,
            TargetPlatform::Desktop,
            [2560, 1440],
            60,
            PerformanceMode::Realtime,
            Some(16.67),
            Some(20.83),
            [
                RenderFeature::RasterPbr,
                RenderFeature::CalibratedColorOutput,
                RenderFeature::UnitsAndScaleOverlay,
                RenderFeature::UncertaintyVisualization,
            ],
            [
                RenderFeature::GpuTimestampQueries,
                RenderFeature::OffscreenCapture,
            ],
            true,
        )
    }

    #[allow(clippy::too_many_arguments)]
    fn new<const REQUIRED: usize, const OPTIONAL: usize>(
        profile_id: &str,
        kind: RenderProfileKind,
        target: TargetPlatform,
        resolution_px: [u32; 2],
        target_fps: u32,
        performance_mode: PerformanceMode,
        p95_frame_budget_ms: Option<f32>,
        p99_frame_budget_ms: Option<f32>,
        required: [RenderFeature; REQUIRED],
        optional: [RenderFeature; OPTIONAL],
        allow_degraded: bool,
    ) -> Self {
        Self {
            schema: RENDER_PROFILE_SCHEMA_V1.to_owned(),
            profile_id: profile_id.to_owned(),
            kind,
            target,
            quality: QualityBudget {
                resolution_px,
                target_fps,
                performance_mode,
                p95_frame_budget_ms,
                p99_frame_budget_ms,
                reserve_gpu_memory_fraction: 0.20,
            },
            required_features: required.into_iter().collect(),
            optional_features: optional.into_iter().collect(),
            allow_degraded,
        }
    }

    /// Produce an explicit plan against a renderer capability report.
    ///
    /// This is capability negotiation, not a performance measurement. The plan
    /// does not claim that its frame-time or memory budgets have been met.
    pub fn plan(&self, backend: &BackendCapabilities) -> Result<RenderPlan, RenderContractError> {
        self.validate()?;
        backend.validate()?;

        let mut feature_decisions = Vec::new();
        let mut blocking_reasons = Vec::new();
        let mut degraded_reasons = Vec::new();

        for feature in &self.required_features {
            if backend.supported_features.contains(feature) {
                feature_decisions.push(FeatureDecision {
                    feature: *feature,
                    importance: FeatureImportance::Required,
                    state: FeatureDecisionState::Enabled,
                    explanation: "required feature is supported".to_owned(),
                });
            } else {
                let reason = format!("required feature {:?} is unavailable", feature);
                blocking_reasons.push(reason.clone());
                feature_decisions.push(FeatureDecision {
                    feature: *feature,
                    importance: FeatureImportance::Required,
                    state: FeatureDecisionState::Unavailable,
                    explanation: reason,
                });
            }
        }

        for feature in &self.optional_features {
            if backend.supported_features.contains(feature) {
                feature_decisions.push(FeatureDecision {
                    feature: *feature,
                    importance: FeatureImportance::Optional,
                    state: FeatureDecisionState::Enabled,
                    explanation: "optional feature is supported".to_owned(),
                });
            } else {
                let reason = format!("optional feature {:?} is unavailable", feature);
                if self.allow_degraded {
                    degraded_reasons.push(reason.clone());
                } else {
                    blocking_reasons.push(reason.clone());
                }
                feature_decisions.push(FeatureDecision {
                    feature: *feature,
                    importance: FeatureImportance::Optional,
                    state: FeatureDecisionState::Unavailable,
                    explanation: reason,
                });
            }
        }

        if self.target != backend.target {
            blocking_reasons.push(format!(
                "profile target {:?} does not match backend target {:?}",
                self.target, backend.target
            ));
        }

        if backend.identity.driver_version.is_none() {
            degraded_reasons.push(
                "backend did not report a driver version; renderer reproducibility is incomplete"
                    .to_owned(),
            );
        }

        if let Some(max_dimension) = backend.max_texture_dimension {
            if self.quality.resolution_px[0] > max_dimension
                || self.quality.resolution_px[1] > max_dimension
            {
                blocking_reasons.push(format!(
                    "requested resolution {:?} exceeds backend maximum texture dimension {}",
                    self.quality.resolution_px, max_dimension
                ));
            }
        } else {
            degraded_reasons.push("backend did not report a maximum texture dimension".to_owned());
        }

        let usable_gpu_memory_bytes = backend.gpu_memory_budget_bytes.map(|total| {
            ((total as f64) * (1.0 - self.quality.reserve_gpu_memory_fraction)).floor() as u64
        });
        if backend.gpu_memory_budget_bytes.is_none() {
            degraded_reasons.push("backend did not report a GPU memory budget".to_owned());
        }

        let status = if !blocking_reasons.is_empty() {
            RenderPlanStatus::Blocked
        } else if !degraded_reasons.is_empty() {
            RenderPlanStatus::Degraded
        } else {
            RenderPlanStatus::Ready
        };

        feature_decisions.sort_by_key(|decision| decision.feature);

        Ok(RenderPlan {
            schema: RENDER_PLAN_SCHEMA_V1.to_owned(),
            profile_id: self.profile_id.clone(),
            profile_kind: self.kind,
            allow_degraded: self.allow_degraded,
            target: self.target,
            required_features: self.required_features.clone(),
            optional_features: self.optional_features.clone(),
            backend_target: backend.target,
            backend: backend.identity.clone(),
            backend_supported_features: backend.supported_features.clone(),
            backend_max_texture_dimension: backend.max_texture_dimension,
            backend_gpu_memory_budget_bytes: backend.gpu_memory_budget_bytes,
            status,
            quality_target: self.quality.clone(),
            feature_decisions,
            usable_gpu_memory_bytes,
            blocking_reasons,
            degraded_reasons,
            execution: ExecutionState::NotRun,
            performance_qualification: PerformanceQualification::NotMeasured,
        })
    }
}

impl Default for RenderProfile {
    fn default() -> Self {
        Self::desktop_balanced()
    }
}

/// Graphics API reported by a concrete renderer/device adapter.
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq, PartialOrd, Ord)]
#[serde(rename_all = "snake_case")]
pub enum GraphicsApi {
    Vulkan,
    Metal,
    Direct3d12,
    WebGpu,
    OpenGl,
    SoftwareRasterizer,
    Cpu,
    Other,
}

/// Identity of the renderer and the device/driver used for reproducible qualification.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct BackendIdentity {
    pub backend_id: String,
    pub renderer_name: String,
    pub renderer_version: String,
    pub graphics_api: GraphicsApi,
    pub device_id: String,
    /// Absent driver version is permitted for capability planning but degrades reproducibility.
    pub driver_version: Option<String>,
}

impl BackendIdentity {
    fn validate(&self) -> Result<(), RenderContractError> {
        if self.backend_id.trim().is_empty()
            || self.renderer_name.trim().is_empty()
            || self.renderer_version.trim().is_empty()
            || self.device_id.trim().is_empty()
        {
            return Err(RenderContractError::new(
                "backend identity requires backend, renderer, version and device identifiers",
            ));
        }
        if self
            .driver_version
            .as_deref()
            .is_some_and(|value| value.trim().is_empty())
        {
            return Err(RenderContractError::new(
                "driver_version must be non-empty when present",
            ));
        }
        Ok(())
    }
}

/// Declared capabilities for one concrete renderer/backend/device configuration.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct BackendCapabilities {
    pub schema: String,
    pub identity: BackendIdentity,
    pub target: TargetPlatform,
    pub supported_features: BTreeSet<RenderFeature>,
    pub max_texture_dimension: Option<u32>,
    /// Total GPU memory budget reported by the backend/device, not the currently free bytes.
    pub gpu_memory_budget_bytes: Option<u64>,
}

impl BackendCapabilities {
    pub fn fingerprint(&self) -> Result<String, RenderContractError> {
        self.validate()?;
        fingerprint_serializable(self, RENDER_BACKEND_HASH_CONTEXT)
    }

    pub fn validate(&self) -> Result<(), RenderContractError> {
        if self.schema != BACKEND_CAPABILITIES_SCHEMA_V1 {
            return Err(RenderContractError::new(
                "unsupported backend capabilities schema",
            ));
        }
        self.identity.validate()?;
        if self.max_texture_dimension == Some(0) {
            return Err(RenderContractError::new(
                "max_texture_dimension must be non-zero when present",
            ));
        }
        if self.gpu_memory_budget_bytes == Some(0) {
            return Err(RenderContractError::new(
                "GPU memory budget must be non-zero when present",
            ));
        }
        Ok(())
    }
}

/// Result for one feature requested by a profile.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct FeatureDecision {
    pub feature: RenderFeature,
    pub importance: FeatureImportance,
    pub state: FeatureDecisionState,
    pub explanation: String,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum FeatureDecisionState {
    Enabled,
    Unavailable,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum RenderPlanStatus {
    Ready,
    Degraded,
    Blocked,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ExecutionState {
    NotRun,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum PerformanceQualification {
    NotMeasured,
}

/// A deterministic plan. It does not execute a render or qualify frame-time performance.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct RenderPlan {
    pub schema: String,
    pub profile_id: String,
    pub profile_kind: RenderProfileKind,
    pub allow_degraded: bool,
    pub target: TargetPlatform,
    pub required_features: BTreeSet<RenderFeature>,
    pub optional_features: BTreeSet<RenderFeature>,
    pub backend_target: TargetPlatform,
    pub backend: BackendIdentity,
    pub backend_supported_features: BTreeSet<RenderFeature>,
    pub backend_max_texture_dimension: Option<u32>,
    pub backend_gpu_memory_budget_bytes: Option<u64>,
    pub status: RenderPlanStatus,
    pub quality_target: QualityBudget,
    pub feature_decisions: Vec<FeatureDecision>,
    pub usable_gpu_memory_bytes: Option<u64>,
    pub blocking_reasons: Vec<String>,
    pub degraded_reasons: Vec<String>,
    pub execution: ExecutionState,
    pub performance_qualification: PerformanceQualification,
}

impl RenderPlan {
    pub fn fingerprint(&self) -> Result<String, RenderContractError> {
        self.validate()?;
        fingerprint_serializable(self, RENDER_PLAN_HASH_CONTEXT)
    }

    pub fn validate(&self) -> Result<(), RenderContractError> {
        if self.schema != RENDER_PLAN_SCHEMA_V1 {
            return Err(RenderContractError::new("unsupported render plan schema"));
        }
        if self.profile_id.trim().is_empty() {
            return Err(RenderContractError::new("render plan requires profile_id"));
        }
        self.backend.validate()?;
        self.quality_target.validate()?;
        let expected_usable_memory = self.backend_gpu_memory_budget_bytes.map(|total| {
            ((total as f64) * (1.0 - self.quality_target.reserve_gpu_memory_fraction)).floor()
                as u64
        });
        if self.usable_gpu_memory_bytes != expected_usable_memory {
            return Err(RenderContractError::new(
                "usable GPU memory does not match the declared total and reserve fraction",
            ));
        }
        let resolution_exceeds_backend =
            self.backend_max_texture_dimension.is_some_and(|maximum| {
                self.quality_target.resolution_px[0] > maximum
                    || self.quality_target.resolution_px[1] > maximum
            });
        if resolution_exceeds_backend && self.status != RenderPlanStatus::Blocked {
            return Err(RenderContractError::new(
                "resolution above the backend texture limit must block the plan",
            ));
        }
        if self.status == RenderPlanStatus::Ready
            && (self.backend.driver_version.is_none()
                || self.backend_max_texture_dimension.is_none()
                || self.backend_gpu_memory_budget_bytes.is_none())
        {
            return Err(RenderContractError::new(
                "ready plan requires reported driver, texture dimension and GPU memory information",
            ));
        }
        if self
            .required_features
            .intersection(&self.optional_features)
            .next()
            .is_some()
        {
            return Err(RenderContractError::new("render plan feature sets overlap"));
        }
        let expected_features: BTreeSet<RenderFeature> = self
            .required_features
            .union(&self.optional_features)
            .copied()
            .collect();
        if expected_features.is_empty() {
            return Err(RenderContractError::new(
                "render plan must declare at least one capability",
            ));
        }
        if self.feature_decisions.len() != expected_features.len() {
            return Err(RenderContractError::new(
                "render plan feature decisions do not cover the declared profile feature sets",
            ));
        }
        let mut expected_blocking_reasons = Vec::new();
        let mut expected_degraded_reasons = Vec::new();

        for feature in &self.required_features {
            let supported = self.backend_supported_features.contains(feature);
            let decision = self
                .feature_decisions
                .iter()
                .find(|item| item.feature == *feature)
                .ok_or_else(|| RenderContractError::new("required feature decision is missing"))?;
            let expected_explanation = if supported {
                "required feature is supported".to_owned()
            } else {
                let reason = format!("required feature {:?} is unavailable", feature);
                expected_blocking_reasons.push(reason.clone());
                reason
            };
            let expected_state = if supported {
                FeatureDecisionState::Enabled
            } else {
                FeatureDecisionState::Unavailable
            };
            if decision.state != expected_state
                || decision.importance != FeatureImportance::Required
                || decision.explanation != expected_explanation
            {
                return Err(RenderContractError::new(
                    "required feature decision does not match backend evidence",
                ));
            }
        }

        for feature in &self.optional_features {
            let supported = self.backend_supported_features.contains(feature);
            let decision = self
                .feature_decisions
                .iter()
                .find(|item| item.feature == *feature)
                .ok_or_else(|| RenderContractError::new("optional feature decision is missing"))?;
            let expected_explanation = if supported {
                "optional feature is supported".to_owned()
            } else {
                let reason = format!("optional feature {:?} is unavailable", feature);
                if self.allow_degraded {
                    expected_degraded_reasons.push(reason.clone());
                } else {
                    expected_blocking_reasons.push(reason.clone());
                }
                reason
            };
            let expected_state = if supported {
                FeatureDecisionState::Enabled
            } else {
                FeatureDecisionState::Unavailable
            };
            if decision.state != expected_state
                || decision.importance != FeatureImportance::Optional
                || decision.explanation != expected_explanation
            {
                return Err(RenderContractError::new(
                    "optional feature decision does not match backend evidence",
                ));
            }
        }

        if self.target != self.backend_target {
            expected_blocking_reasons.push(format!(
                "profile target {:?} does not match backend target {:?}",
                self.target, self.backend_target
            ));
        }
        if self.backend.driver_version.is_none() {
            expected_degraded_reasons.push(
                "backend did not report a driver version; renderer reproducibility is incomplete"
                    .to_owned(),
            );
        }
        match self.backend_max_texture_dimension {
            Some(maximum)
                if self.quality_target.resolution_px[0] > maximum
                    || self.quality_target.resolution_px[1] > maximum =>
            {
                expected_blocking_reasons.push(format!(
                    "requested resolution {:?} exceeds backend maximum texture dimension {}",
                    self.quality_target.resolution_px, maximum
                ));
            }
            None => expected_degraded_reasons
                .push("backend did not report a maximum texture dimension".to_owned()),
            _ => {}
        }
        if self.backend_gpu_memory_budget_bytes.is_none() {
            expected_degraded_reasons.push("backend did not report a GPU memory budget".to_owned());
        }

        if self.blocking_reasons != expected_blocking_reasons
            || self.degraded_reasons != expected_degraded_reasons
        {
            return Err(RenderContractError::new(
                "render plan reasons do not match declared profile and backend evidence",
            ));
        }

        let expected_status = if !expected_blocking_reasons.is_empty() {
            RenderPlanStatus::Blocked
        } else if !expected_degraded_reasons.is_empty() {
            RenderPlanStatus::Degraded
        } else {
            RenderPlanStatus::Ready
        };
        if self.status != expected_status {
            return Err(RenderContractError::new(
                "render plan status does not match its recomputed qualification state",
            ));
        }
        match self.status {
            RenderPlanStatus::Ready
                if !self.blocking_reasons.is_empty() || !self.degraded_reasons.is_empty() =>
            {
                Err(RenderContractError::new(
                    "ready plan cannot contain blockers or degradation reasons",
                ))
            }
            RenderPlanStatus::Degraded if !self.blocking_reasons.is_empty() => Err(
                RenderContractError::new("degraded plan cannot contain blocking reasons"),
            ),
            RenderPlanStatus::Degraded if self.degraded_reasons.is_empty() => Err(
                RenderContractError::new("degraded plan must explain at least one degradation"),
            ),
            RenderPlanStatus::Blocked if self.blocking_reasons.is_empty() => Err(
                RenderContractError::new("blocked plan must contain at least one blocking reason"),
            ),
            _ => Ok(()),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RenderContractError {
    message: String,
}

impl RenderContractError {
    fn new(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
        }
    }
}

impl Display for RenderContractError {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(&self.message)
    }
}

impl Error for RenderContractError {}

#[cfg(test)]
mod tests {
    use super::*;

    fn backend_for(
        target: TargetPlatform,
        supported_features: impl IntoIterator<Item = RenderFeature>,
    ) -> BackendCapabilities {
        BackendCapabilities {
            schema: BACKEND_CAPABILITIES_SCHEMA_V1.to_owned(),
            identity: BackendIdentity {
                backend_id: format!("test-adapter-{target:?}"),
                renderer_name: "test-renderer".to_owned(),
                renderer_version: "0.1.0".to_owned(),
                graphics_api: GraphicsApi::Vulkan,
                device_id: "test-device-001".to_owned(),
                driver_version: Some("test-driver-1".to_owned()),
            },
            target,
            supported_features: supported_features.into_iter().collect(),
            max_texture_dimension: Some(16_384),
            gpu_memory_budget_bytes: Some(8 * 1024 * 1024 * 1024),
        }
    }

    #[test]
    fn portable_profile_passes_on_minimum_raster_backend() {
        let profile = RenderProfile::portable();
        let plan = profile
            .plan(&backend_for(
                TargetPlatform::Web,
                [RenderFeature::RasterPbr],
            ))
            .expect("valid profile and backend must produce a plan");

        assert_eq!(plan.status, RenderPlanStatus::Ready);
        assert_eq!(plan.execution, ExecutionState::NotRun);
        assert_eq!(
            plan.performance_qualification,
            PerformanceQualification::NotMeasured
        );
        assert_eq!(plan.usable_gpu_memory_bytes, Some(6_871_947_673));
        assert_eq!(
            plan.backend_gpu_memory_budget_bytes,
            Some(8 * 1024 * 1024 * 1024)
        );
        assert_eq!(plan.backend_max_texture_dimension, Some(16_384));
        assert!(plan.validate().is_ok());
    }

    #[test]
    fn desktop_balanced_profile_has_explicit_realtime_frame_budgets() {
        let profile = RenderProfile::desktop_balanced();

        assert_eq!(profile.quality.performance_mode, PerformanceMode::Realtime);
        assert_eq!(profile.quality.p95_frame_budget_ms, Some(16.67));
        assert_eq!(profile.quality.p99_frame_budget_ms, Some(20.83));
        assert!(profile.validate().is_ok());
    }

    #[test]
    fn missing_optional_mesh_shaders_are_explicitly_degraded() {
        let profile = RenderProfile::desktop_high_refresh();
        let plan = profile
            .plan(&backend_for(
                TargetPlatform::Desktop,
                [RenderFeature::RasterPbr],
            ))
            .expect("backend should produce a capability plan");

        assert_eq!(plan.status, RenderPlanStatus::Degraded);
        let mesh_shader = plan
            .feature_decisions
            .iter()
            .find(|decision| decision.feature == RenderFeature::MeshShaders)
            .expect("mesh shader decision must be present");
        assert_eq!(mesh_shader.importance, FeatureImportance::Optional);
        assert_eq!(mesh_shader.state, FeatureDecisionState::Unavailable);
        assert!(mesh_shader.explanation.contains("unavailable"));
    }

    #[test]
    fn mobile_profile_is_valid_without_desktop_only_features() {
        let plan = RenderProfile::mobile_balanced()
            .plan(&backend_for(
                TargetPlatform::Mobile,
                [RenderFeature::RasterPbr],
            ))
            .expect("mobile profile should be valid");
        assert_eq!(plan.status, RenderPlanStatus::Degraded);
        assert_eq!(plan.quality_target.target_fps, 30);
    }

    #[test]
    fn profile_can_forbid_all_optional_fallbacks() {
        let mut profile = RenderProfile::desktop_balanced();
        profile.allow_degraded = false;
        let plan = profile
            .plan(&backend_for(
                TargetPlatform::Desktop,
                [RenderFeature::RasterPbr],
            ))
            .expect("valid profile should produce a blocked plan");
        assert_eq!(plan.status, RenderPlanStatus::Blocked);
        assert!(!plan.blocking_reasons.is_empty());
    }

    #[test]
    fn mismatched_target_platform_blocks_profile() {
        let profile = RenderProfile::portable();
        let plan = profile
            .plan(&backend_for(
                TargetPlatform::Desktop,
                [RenderFeature::RasterPbr],
            ))
            .expect("target mismatch should produce a blocked plan");

        assert_eq!(plan.status, RenderPlanStatus::Blocked);
        assert!(
            plan.blocking_reasons
                .iter()
                .any(|reason| reason.contains("does not match"))
        );
    }

    #[test]
    fn missing_scientific_semantics_block_instead_of_downgrade() {
        let profile = RenderProfile::scientific_inspection();
        let plan = profile
            .plan(&backend_for(
                TargetPlatform::Desktop,
                [RenderFeature::RasterPbr],
            ))
            .expect("valid profile should produce a blocked plan");

        assert_eq!(plan.status, RenderPlanStatus::Blocked);
        assert!(plan.blocking_reasons.len() >= 3);
        assert!(!plan.degraded_reasons.is_empty());
    }

    #[test]
    fn resolution_exceeding_backend_limit_blocks_plan() {
        let profile = RenderProfile::cinematic();
        let backend = BackendCapabilities {
            max_texture_dimension: Some(2048),
            ..backend_for(
                TargetPlatform::Offline,
                [RenderFeature::RasterPbr, RenderFeature::OffscreenCapture],
            )
        };
        let plan = profile
            .plan(&backend)
            .expect("plan calculation should succeed");

        assert_eq!(plan.status, RenderPlanStatus::Blocked);
        assert!(
            plan.blocking_reasons
                .iter()
                .any(|reason| reason.contains("maximum texture dimension"))
        );
    }

    #[test]
    fn memory_reserve_is_applied_before_budget_is_exposed() {
        let profile = RenderProfile::desktop_balanced();
        let plan = profile
            .plan(&backend_for(
                TargetPlatform::Desktop,
                [RenderFeature::RasterPbr],
            ))
            .expect("plan should resolve");

        assert_eq!(plan.usable_gpu_memory_bytes, Some(6_871_947_673));
    }

    #[test]
    fn render_plan_is_self_contained_for_feature_negotiation() {
        let profile = RenderProfile::desktop_balanced();
        let plan = profile
            .plan(&backend_for(
                TargetPlatform::Desktop,
                [
                    RenderFeature::RasterPbr,
                    RenderFeature::GpuTimestampQueries,
                    RenderFeature::ComputeShaders,
                ],
            ))
            .unwrap();
        assert_eq!(plan.required_features, profile.required_features);
        assert_eq!(plan.optional_features, profile.optional_features);
        assert!(plan.validate().is_ok());
    }

    #[test]
    fn render_plan_rejects_fabricated_or_omitted_degradation_reasons() {
        let profile = RenderProfile::desktop_balanced();
        let mut plan = profile
            .plan(&backend_for(
                TargetPlatform::Desktop,
                [RenderFeature::RasterPbr],
            ))
            .unwrap();
        plan.degraded_reasons
            .push("made-up optimization fallback".to_owned());
        assert!(plan.validate().is_err());

        let mut missing = profile
            .plan(&backend_for(
                TargetPlatform::Desktop,
                [RenderFeature::RasterPbr],
            ))
            .unwrap();
        missing.degraded_reasons.pop();
        assert!(missing.validate().is_err());
    }

    #[test]
    fn render_plan_rejects_backend_capability_set_tampering() {
        let profile = RenderProfile::desktop_balanced();
        let mut plan = profile
            .plan(&backend_for(
                TargetPlatform::Desktop,
                [
                    RenderFeature::RasterPbr,
                    RenderFeature::GpuTimestampQueries,
                    RenderFeature::ComputeShaders,
                ],
            ))
            .unwrap();
        plan.backend_supported_features
            .remove(&RenderFeature::RasterPbr);
        assert!(plan.validate().is_err());
    }

    #[test]
    fn render_plan_rejects_feature_state_tampering() {
        let profile = RenderProfile::desktop_balanced();
        let mut plan = profile
            .plan(&backend_for(
                TargetPlatform::Desktop,
                [
                    RenderFeature::RasterPbr,
                    RenderFeature::GpuTimestampQueries,
                    RenderFeature::ComputeShaders,
                ],
            ))
            .unwrap();
        let decision = plan
            .feature_decisions
            .iter_mut()
            .find(|item| item.feature == RenderFeature::ComputeShaders)
            .unwrap();
        decision.state = FeatureDecisionState::Unavailable;
        assert!(plan.validate().is_err());
    }

    #[test]
    fn render_plan_rejects_omitted_or_undeclared_feature_decisions() {
        let profile = RenderProfile::desktop_balanced();
        let mut plan = profile
            .plan(&backend_for(
                TargetPlatform::Desktop,
                [
                    RenderFeature::RasterPbr,
                    RenderFeature::GpuTimestampQueries,
                    RenderFeature::ComputeShaders,
                ],
            ))
            .unwrap();
        plan.feature_decisions.pop();
        assert!(plan.validate().is_err());

        let mut extra = profile
            .plan(&backend_for(
                TargetPlatform::Desktop,
                [RenderFeature::RasterPbr],
            ))
            .unwrap();
        extra.feature_decisions.push(FeatureDecision {
            feature: RenderFeature::RayTracing,
            importance: FeatureImportance::Optional,
            state: FeatureDecisionState::Unavailable,
            explanation: "untrusted injected feature".to_owned(),
        });
        extra.degraded_reasons.push("injected reason".to_owned());
        extra.status = RenderPlanStatus::Degraded;
        assert!(extra.validate().is_err());
    }

    #[test]
    fn render_plan_validation_rejects_ready_status_with_missing_features() {
        let profile = RenderProfile::desktop_balanced();
        let mut plan = profile
            .plan(&backend_for(
                TargetPlatform::Desktop,
                [
                    RenderFeature::RasterPbr,
                    RenderFeature::ScreenSpaceTransmission,
                    RenderFeature::GpuTimestampQueries,
                    RenderFeature::ComputeShaders,
                ],
            ))
            .unwrap();
        plan.feature_decisions[0].state = FeatureDecisionState::Unavailable;
        assert!(plan.validate().is_err());
    }

    #[test]
    fn missing_driver_version_degrades_renderer_reproducibility() {
        let profile = RenderProfile::desktop_balanced();
        let mut backend = backend_for(TargetPlatform::Desktop, [RenderFeature::RasterPbr]);
        backend.identity.driver_version = None;
        let plan = profile.plan(&backend).unwrap();

        assert_eq!(plan.status, RenderPlanStatus::Degraded);
        assert!(
            plan.degraded_reasons
                .iter()
                .any(|reason| reason.contains("driver version"))
        );
        assert_eq!(plan.backend.device_id, "test-device-001");
    }

    #[test]
    fn offline_profile_rejects_realtime_frame_budgets() {
        let mut profile = RenderProfile::cinematic();
        profile.quality.p95_frame_budget_ms = Some(40.0);
        profile.quality.p99_frame_budget_ms = Some(50.0);
        assert!(profile.validate().is_err());
    }

    #[test]
    fn offline_profile_has_output_cadence_but_no_realtime_deadline() {
        let profile = RenderProfile::cinematic();
        assert_eq!(profile.quality.performance_mode, PerformanceMode::Offline);
        assert_eq!(profile.quality.target_fps, 24);
        assert_eq!(profile.quality.p95_frame_budget_ms, None);
        assert_eq!(profile.quality.p99_frame_budget_ms, None);
        assert!(profile.validate().is_ok());
    }

    #[test]
    fn invalid_frame_budget_order_is_rejected() {
        let mut profile = RenderProfile::desktop_balanced();
        profile.quality.p95_frame_budget_ms = Some(20.0);
        profile.quality.p99_frame_budget_ms = Some(10.0);
        assert!(profile.validate().is_err());
    }

    #[test]
    fn duplicate_required_and_optional_features_are_rejected() {
        let mut profile = RenderProfile::desktop_balanced();
        let optional_feature = *profile
            .optional_features
            .iter()
            .next()
            .expect("desktop-balanced profile must declare an optional feature");
        profile.required_features.insert(optional_feature);
        assert!(profile.validate().is_err());
    }

    #[test]
    fn backend_without_reported_memory_is_degraded_not_assumed() {
        let profile = RenderProfile::desktop_balanced();
        let backend = BackendCapabilities {
            gpu_memory_budget_bytes: None,
            ..backend_for(TargetPlatform::Desktop, [RenderFeature::RasterPbr])
        };
        let plan = profile.plan(&backend).unwrap();
        assert_eq!(plan.status, RenderPlanStatus::Degraded);
        assert_eq!(plan.usable_gpu_memory_bytes, None);
    }

    #[test]
    fn canonical_profile_fixtures_parse_and_validate() {
        let fixtures = [
            include_str!("../../../../benchmarks/rendering/profiles/portable-720p60.json"),
            include_str!("../../../../benchmarks/rendering/profiles/mobile-balanced-720p30.json"),
            include_str!("../../../../benchmarks/rendering/profiles/desktop-balanced-1080p60.json"),
            include_str!(
                "../../../../benchmarks/rendering/profiles/desktop-high-refresh-1440p120.json"
            ),
            include_str!("../../../../benchmarks/rendering/profiles/cinematic-offline-4k24.json"),
            include_str!(
                "../../../../benchmarks/rendering/profiles/scientific-inspection-1440p60.json"
            ),
        ];

        let mut profile_ids = BTreeSet::new();
        for fixture in fixtures {
            let profile: RenderProfile =
                serde_json::from_str(fixture).expect("profile fixture JSON must parse");
            profile.validate().expect("profile fixture must validate");
            assert!(
                profile_ids.insert(profile.profile_id.clone()),
                "profile IDs in canonical fixtures must be unique"
            );
            assert_eq!(profile.fingerprint().unwrap().len(), 64);
        }
        let cinematic: RenderProfile = serde_json::from_str(fixtures[4]).unwrap();
        assert_eq!(cinematic.quality.performance_mode, PerformanceMode::Offline);
        assert_eq!(cinematic.quality.p95_frame_budget_ms, None);
    }

    #[test]
    fn fingerprints_are_deterministic_and_domain_separated() {
        let profile = RenderProfile::desktop_balanced();
        let backend = backend_for(
            TargetPlatform::Desktop,
            [
                RenderFeature::RasterPbr,
                RenderFeature::ScreenSpaceTransmission,
                RenderFeature::GpuTimestampQueries,
                RenderFeature::ComputeShaders,
            ],
        );
        let plan = profile.plan(&backend).unwrap();

        let profile_hash = profile.fingerprint().unwrap();
        let backend_hash = backend.fingerprint().unwrap();
        let plan_hash = plan.fingerprint().unwrap();
        assert_eq!(profile_hash, profile.fingerprint().unwrap());
        assert_eq!(backend_hash, backend.fingerprint().unwrap());
        assert_eq!(plan_hash, plan.fingerprint().unwrap());
        assert_ne!(profile_hash, backend_hash);
        assert_ne!(backend_hash, plan_hash);
        assert_ne!(profile_hash, plan_hash);

        let mut changed = profile.clone();
        changed.quality.target_fps = 55;
        assert_ne!(profile_hash, changed.fingerprint().unwrap());
    }

    #[test]
    fn render_plan_fingerprint_binds_device_and_driver_identity() {
        let profile = RenderProfile::desktop_balanced();
        let first_backend = backend_for(TargetPlatform::Desktop, [RenderFeature::RasterPbr]);
        let mut second_backend = first_backend.clone();
        second_backend.identity.device_id = "different-device".to_owned();

        let first = profile.plan(&first_backend).unwrap();
        let second = profile.plan(&second_backend).unwrap();
        assert_ne!(first.fingerprint().unwrap(), second.fingerprint().unwrap());
    }

    #[test]
    fn render_profile_and_plan_round_trip_as_versioned_json() {
        let profile = RenderProfile::desktop_balanced();
        let encoded = serde_json::to_vec(&profile).unwrap();
        let decoded: RenderProfile = serde_json::from_slice(&encoded).unwrap();
        assert_eq!(profile, decoded);

        let plan = profile
            .plan(&backend_for(
                TargetPlatform::Desktop,
                [
                    RenderFeature::RasterPbr,
                    RenderFeature::ScreenSpaceTransmission,
                    RenderFeature::GpuTimestampQueries,
                    RenderFeature::ComputeShaders,
                ],
            ))
            .unwrap();
        let encoded = serde_json::to_vec(&plan).unwrap();
        let decoded: RenderPlan = serde_json::from_slice(&encoded).unwrap();
        assert_eq!(plan, decoded);
        assert!(decoded.validate().is_ok());
    }
}
