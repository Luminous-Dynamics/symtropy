// Copyright (C) 2024-2026 Tristan Stoltz / Luminous Dynamics
// SPDX-License-Identifier: Apache-2.0 OR MIT

//! Local, non-actuating admission of mission-scoped robot command proposals.
//!
//! This module answers only: "Is this proposal inside a previously verified
//! mission capability and the supplied local context?" It does not compute a
//! safe trajectory, collision-check the world, drive an actuator, authenticate
//! physical measurements, or replace a platform safety controller.
//!
//! The `MissionLeaseVerifier` is a trusted integration boundary. It must verify
//! the complete canonical lease, issuer authority, key validity/purpose,
//! robot-to-key binding, policy and revocation state. It is called when a lease
//! is installed, not on every high-rate command admission. The returned
//! receipt/policy binding is cached locally.
//!
//! The caller must provide current local interlock, watchdog, clock, sensor and
//! localization state. Missing or stale evidence never becomes permission.
//! The high-rate `admit` path performs no I/O or network calls.
//!
//! **Important:** ALLOW_BOUNDED is an authorization result, not a physical
//! safety certificate. A separate runtime-assurance/safety-control layer and
//! the robot's validated hardware safety functions remain authoritative.

use std::collections::{HashMap, HashSet};
use std::sync::Mutex;

/// Maximum number of lease revocation identifiers retained in this process.
/// Reaching this bound makes the gate fail closed until it is reconstructed
/// from an authoritative revocation snapshot.
const MAX_REVOKED_LEASE_IDS: usize = 4096;

/// Per-actuator admissible numeric interval in platform-native units.
///
/// These bounds must come from a separately validated platform profile.
/// This type does not infer torque, force, speed, or other physical units.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ActuatorBounds {
    /// Inclusive lower command bound.
    pub minimum: f64,
    /// Inclusive upper command bound.
    pub maximum: f64,
}

/// Immutable local profile for one robot hardware configuration.
#[derive(Clone, Debug, PartialEq)]
pub struct PlatformProfile {
    robot_id: String,
    hardware_profile_digest: String,
    actuator_bounds: Vec<ActuatorBounds>,
    max_sensor_age_ns: u64,
    max_localization_uncertainty_m: f64,
}

impl PlatformProfile {
    /// Construct a profile after validating identity, actuator dimensions and
    /// finite ordered bounds.
    pub fn new(
        robot_id: impl Into<String>,
        hardware_profile_digest: impl Into<String>,
        actuator_bounds: Vec<ActuatorBounds>,
        max_sensor_age_ns: u64,
        max_localization_uncertainty_m: f64,
    ) -> Result<Self, PlatformProfileError> {
        let profile = Self {
            robot_id: robot_id.into(),
            hardware_profile_digest: hardware_profile_digest.into(),
            actuator_bounds,
            max_sensor_age_ns,
            max_localization_uncertainty_m,
        };
        profile.validate()?;
        Ok(profile)
    }

    /// Robot identity bound to this local gate.
    pub fn robot_id(&self) -> &str {
        &self.robot_id
    }

    /// Hardware profile digest bound to this local gate.
    pub fn hardware_profile_digest(&self) -> &str {
        &self.hardware_profile_digest
    }

    /// Number of actuator command elements required by this profile.
    pub fn actuator_count(&self) -> usize {
        self.actuator_bounds.len()
    }

    fn validate(&self) -> Result<(), PlatformProfileError> {
        if self.robot_id.trim().is_empty() {
            return Err(PlatformProfileError::MissingRobotIdentity);
        }
        if self.hardware_profile_digest.trim().is_empty() {
            return Err(PlatformProfileError::MissingHardwareProfileDigest);
        }
        if self.actuator_bounds.is_empty() {
            return Err(PlatformProfileError::EmptyActuatorProfile);
        }
        for (index, bound) in self.actuator_bounds.iter().enumerate() {
            if !bound.minimum.is_finite()
                || !bound.maximum.is_finite()
                || bound.minimum > bound.maximum
            {
                return Err(PlatformProfileError::InvalidActuatorBounds(index));
            }
        }
        if !self.max_localization_uncertainty_m.is_finite()
            || self.max_localization_uncertainty_m < 0.0
        {
            return Err(PlatformProfileError::InvalidLocalizationLimit);
        }
        Ok(())
    }
}

/// Error returned while constructing a platform profile.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PlatformProfileError {
    /// Robot identity is empty.
    MissingRobotIdentity,
    /// Hardware profile digest is empty.
    MissingHardwareProfileDigest,
    /// No actuator dimensions were configured.
    EmptyActuatorProfile,
    /// One actuator interval is non-finite or reversed.
    InvalidActuatorBounds(usize),
    /// Localization uncertainty limit is negative or non-finite.
    InvalidLocalizationLimit,
}

/// Mission capability to be verified and cached by the local control plane.
///
/// The verifier must authenticate the complete serialized value. Callers must
/// not modify a lease after signing it; changing any field requires a new
/// lease identifier and new verification.
#[derive(Clone, Debug, PartialEq)]
pub struct MissionLease {
    /// Stable mission identifier.
    pub mission_id: String,
    /// Unique lease identifier; retries must not reset an installed sequence.
    pub lease_id: String,
    /// Robot identity to which the capability is issued.
    pub robot_id: String,
    /// Enrolled signing-key epoch.
    pub key_epoch: u64,
    /// Boot/session epoch; a reboot requires a newly bound lease.
    pub boot_epoch: String,
    /// Permitted task identifiers.
    pub task_scope: Vec<String>,
    /// Permitted workspace/region identifiers.
    pub workspace_scope: Vec<String>,
    /// Permitted operating modes.
    pub operating_modes: Vec<String>,
    /// Hardware profile digest.
    pub hardware_profile_digest: String,
    /// Map/environment profile digest.
    pub map_digest: String,
    /// Mission policy digest.
    pub policy_digest: String,
    /// Capability/catalog digest.
    pub catalog_digest: String,
    /// Sensor calibration profile digest.
    pub calibration_digest: String,
    /// Declared source/dependency profile digest.
    pub dependency_profile_digest: String,
    /// Revocation epoch against which this lease was issued.
    pub revocation_epoch: u64,
    /// Signed portable issue time (Unix nanoseconds).
    pub issued_at_unix_ns: u64,
    /// Signed portable expiry time (Unix nanoseconds).
    pub expires_at_unix_ns: u64,
    /// Signed maximum offline continuation duration in nanoseconds.
    pub offline_budget_ns: u64,
    /// Maximum allowed clock uncertainty when the verifier normalizes validity.
    pub max_clock_uncertainty_ns: u64,
}

impl MissionLease {
    fn validate_structure(&self) -> Result<(), LeaseInstallError> {
        for value in [
            self.mission_id.as_str(),
            self.lease_id.as_str(),
            self.robot_id.as_str(),
            self.boot_epoch.as_str(),
            self.hardware_profile_digest.as_str(),
            self.map_digest.as_str(),
            self.policy_digest.as_str(),
            self.catalog_digest.as_str(),
            self.calibration_digest.as_str(),
            self.dependency_profile_digest.as_str(),
        ] {
            if value.trim().is_empty() {
                return Err(LeaseInstallError::MalformedLease);
            }
        }
        if !valid_scope(&self.task_scope)
            || !valid_scope(&self.workspace_scope)
            || !valid_scope(&self.operating_modes)
        {
            return Err(LeaseInstallError::MalformedLease);
        }
        if self.issued_at_unix_ns == 0
            || self.expires_at_unix_ns <= self.issued_at_unix_ns
            || self.offline_budget_ns == 0
            || self.offline_budget_ns > self.expires_at_unix_ns - self.issued_at_unix_ns
        {
            return Err(LeaseInstallError::InvalidLeaseTimeBounds);
        }
        Ok(())
    }
}

fn valid_scope(values: &[String]) -> bool {
    if values.is_empty() {
        return false;
    }
    let mut seen = HashSet::with_capacity(values.len());
    values
        .iter()
        .all(|value| !value.trim().is_empty() && seen.insert(value.as_str()))
}

/// Result of verifying a complete mission lease at installation time.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum LeaseVerification {
    /// The verifier authenticated and authorized this exact lease.
    ///
    /// `policy_digest` must echo the policy bound by the verified lease.
    /// `receipt_digest` identifies the durable verification/authority receipt.
    ///
    /// The three monotonic values are generated by the trusted verifier/time
    /// adapter for this robot boot. They are deliberately not fields in the
    /// signed portable lease: monotonic timestamps are local clock coordinates
    /// and cannot be meaningfully signed by a remote issuer.
    Verified {
        /// Digest of the verification receipt.
        receipt_digest: String,
        /// Policy digest under which the lease was accepted.
        policy_digest: String,
        /// Local monotonic time at which this lease was verified.
        verified_at_monotonic_ns: u64,
        /// Conservative local monotonic expiry, after clock uncertainty.
        expires_at_monotonic_ns: u64,
        /// Local monotonic offline-continuation deadline, no later than expiry.
        offline_budget_deadline_monotonic_ns: u64,
        /// Clock uncertainty measured by the trusted verifier/time adapter.
        clock_uncertainty_at_verification_ns: u64,
    },
    /// The signature or authorization is known to be invalid.
    Invalid,
    /// Verification could not be completed or authority is unknown.
    Unknown,
    /// The required verification algorithm/profile is unsupported.
    Unsupported,
}

/// Trusted adapter for Mycelix identity/authority or another governed issuer.
///
/// Implementations must verify all security-relevant signed lease fields and
/// return the receipt and policy binding for the exact lease presented. They
/// must also conservatively translate the signed Unix-time expiry and offline
/// duration into this boot's monotonic clock, accounting for clock uncertainty.
/// A structural check or signature-length check is not cryptographic verification.
pub trait MissionLeaseVerifier: Send + Sync {
    /// Verify the complete lease once, when it is installed.
    fn verify_lease(&self, lease: &MissionLease) -> LeaseVerification;
}

/// Failure to install a mission lease in the local gate.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum LeaseInstallError {
    /// Lease fields or scopes are malformed.
    MalformedLease,
    /// Expiry/offline deadlines are invalid or inconsistent.
    InvalidLeaseTimeBounds,
    /// Lease targets a different robot.
    RobotIdentityMismatch,
    /// Lease targets a different hardware profile.
    HardwareProfileMismatch,
    /// Issuer signature or authorization is invalid.
    AuthorityRejected,
    /// Authority verification is unknown or unavailable.
    AuthorityUnknown,
    /// Verification profile is unsupported.
    AuthorityUnsupported,
    /// Verification receipt is missing or does not bind the lease policy.
    ReceiptBindingMismatch,
    /// Verifier's clock uncertainty exceeds the signed lease limit.
    ClockUncertaintyExceeded,
    /// Local monotonic deadlines returned by the verifier are malformed.
    InvalidLocalTimeNormalization,
    /// Lease identifier is already installed; use a fresh identifier.
    DuplicateLeaseId,
    /// The lease identifier is present in the locally verified revocation set.
    LeaseAlreadyRevoked,
    /// A revocation identifier is empty or malformed.
    MalformedRevocationId,
    /// The bounded revocation tombstone cache is full; admission fails closed.
    RevocationCacheFull,
    /// Internal gate state is unavailable.
    GateStateUnavailable,
}

/// Three-valued revocation-state input from a locally cached authority source.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RevocationState {
    /// Current revocation snapshot and its epoch.
    Fresh(u64),
    /// Snapshot is known to be older than the local freshness policy allows.
    Stale,
    /// No trustworthy revocation state is available.
    Unknown,
}

/// State of an emergency-stop/interlock input.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum InterlockState {
    /// Interlock is clear.
    Clear,
    /// Interlock is active.
    Active,
    /// Interlock state is missing or invalid.
    Unknown,
}

/// State of the platform watchdog input.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum WatchdogState {
    /// Watchdog is healthy.
    Healthy,
    /// Watchdog reports a fault.
    Unhealthy,
    /// Watchdog state is missing or invalid.
    Unknown,
}

/// Local inputs sampled for one admission decision.
///
/// These values must come from the platform's trusted local integration.
/// This module does not read sensors, validate clocks, or authenticate them.
#[derive(Clone, Debug)]
pub struct GateContext<'a> {
    /// Local robot identity.
    pub robot_id: &'a str,
    /// Current platform hardware profile digest.
    pub hardware_profile_digest: &'a str,
    /// Currently active key epoch.
    pub key_epoch: u64,
    /// Current process/robot boot epoch.
    pub boot_epoch: &'a str,
    /// Local monotonic time in nanoseconds.
    pub now_monotonic_ns: u64,
    /// Current cached revocation status.
    pub revocation_state: RevocationState,
    /// Measured local monotonic clock uncertainty, if known.
    pub clock_uncertainty_ns: Option<u64>,
    /// Active mission policy digest.
    pub policy_digest: &'a str,
    /// Active capability/catalog digest.
    pub catalog_digest: &'a str,
    /// Active calibration digest.
    pub calibration_digest: &'a str,
    /// Active source/dependency profile digest.
    pub dependency_profile_digest: &'a str,
    /// Active map/environment digest.
    pub map_digest: &'a str,
    /// Monotonic timestamp of the sensor observation used for this decision.
    pub sensor_observed_at_monotonic_ns: Option<u64>,
    /// Current localization uncertainty in metres, if known.
    pub localization_uncertainty_m: Option<f64>,
    /// Emergency-stop/interlock state.
    pub emergency_stop: InterlockState,
    /// Watchdog state.
    pub watchdog: WatchdogState,
}

/// A proposed, non-actuating per-platform command.
#[derive(Clone, Debug)]
pub struct CommandProposal<'a> {
    /// Lease identifier authorizing the proposal.
    pub lease_id: &'a str,
    /// Mission identifier.
    pub mission_id: &'a str,
    /// Requested task identifier.
    pub task_id: &'a str,
    /// Requested workspace/region identifier.
    pub workspace_id: &'a str,
    /// Requested operating mode.
    pub operating_mode: &'a str,
    /// Strictly increasing sequence within the lease.
    pub command_sequence: u64,
    /// Platform-native actuator values. No clipping or conversion is performed.
    pub commands: &'a [f64],
    /// Planner identity.
    pub planner_id: &'a str,
    /// Planner version.
    pub planner_version: &'a str,
}

/// Result class for one local admission attempt.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum AdmissionStatus {
    /// Every required authority/context/envelope check passed.
    AllowBounded,
    /// A known policy, interlock, replay or command violation exists.
    Deny,
    /// Evidence or context is missing, stale or unverifiable.
    UnknownReconcile,
    /// Lease or offline continuation budget expired.
    Expired,
    /// Lease has been revoked or fenced.
    Revoked,
}

/// Stable reason code for an admission outcome.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum AdmissionReason {
    /// All declared admission checks passed.
    AllChecksPassed,
    /// No verified lease with this identifier is installed.
    LeaseNotInstalled,
    /// Gate mutex was poisoned or unavailable.
    GateStateUnavailable,
    /// Revocation tombstone capacity was exhausted; the gate is fail-closed.
    RevocationCacheFull,
    /// Emergency-stop/interlock state is unknown.
    InterlockUnknown,
    /// Emergency stop is active.
    EmergencyStopActive,
    /// Watchdog state is unknown.
    WatchdogUnknown,
    /// Watchdog is unhealthy.
    WatchdogUnhealthy,
    /// Local robot identity does not match.
    RobotIdentityMismatch,
    /// Hardware profile does not match.
    HardwareProfileMismatch,
    /// Key epoch does not match.
    KeyEpochMismatch,
    /// Boot epoch does not match.
    BootEpochMismatch,
    /// Proposal mission does not match the lease.
    MissionMismatch,
    /// Requested task is outside the lease.
    TaskOutOfScope,
    /// Requested workspace is outside the lease.
    WorkspaceOutOfScope,
    /// Requested operating mode is outside the lease.
    OperatingModeOutOfScope,
    /// Clock moved backwards during this process/boot session.
    MonotonicClockRollback,
    /// Lease expiry deadline has passed.
    LeaseExpired,
    /// Offline continuation budget has elapsed.
    OfflineBudgetExhausted,
    /// Revocation state is missing, stale or unknown.
    RevocationStateUnknown,
    /// A newer revocation epoch fences this lease.
    LeaseRevoked,
    /// Cached revocation epoch is behind the lease issue epoch.
    RevocationEpochBehind,
    /// Clock uncertainty is missing.
    ClockUncertaintyUnknown,
    /// Clock uncertainty exceeds the lease limit.
    ClockUncertaintyExceeded,
    /// Policy digest differs from the verified lease.
    PolicyDigestMismatch,
    /// Catalog digest differs from the verified lease.
    CatalogDigestMismatch,
    /// Calibration digest differs from the verified lease.
    CalibrationDigestMismatch,
    /// Dependency profile digest differs from the verified lease.
    DependencyDigestMismatch,
    /// Map digest differs from the verified lease.
    MapDigestMismatch,
    /// Sensor timestamp is missing.
    SensorTimestampUnknown,
    /// Sensor timestamp is in the future.
    SensorTimestampInFuture,
    /// Sensor data is too old.
    SensorDataStale,
    /// Localization uncertainty is missing or malformed.
    LocalizationUnknown,
    /// Localization uncertainty exceeds the profile.
    LocalizationUncertaintyExceeded,
    /// Proposal planner identity/version is missing.
    PlannerIdentityUnknown,
    /// Command vector has the wrong number of elements.
    ActuatorDimensionMismatch,
    /// A command value is NaN or infinite.
    NonFiniteCommand,
    /// A command value is outside its configured interval.
    CommandOutOfBounds,
    /// Command sequence is not strictly increasing.
    CommandSequenceReplay,
}

/// Immutable admission result. Commands are present only for ALLOW_BOUNDED.
#[derive(Clone, Debug, PartialEq)]
pub struct AdmissionResult {
    status: AdmissionStatus,
    reason: AdmissionReason,
    admitted_commands: Option<Vec<f64>>,
}

impl AdmissionResult {
    fn new(status: AdmissionStatus, reason: AdmissionReason) -> Self {
        Self {
            status,
            reason,
            admitted_commands: None,
        }
    }

    fn allow(commands: &[f64]) -> Self {
        Self {
            status: AdmissionStatus::AllowBounded,
            reason: AdmissionReason::AllChecksPassed,
            admitted_commands: Some(commands.to_vec()),
        }
    }

    /// Admission status.
    pub fn status(&self) -> AdmissionStatus {
        self.status
    }

    /// Stable reason code.
    pub fn reason(&self) -> AdmissionReason {
        self.reason
    }

    /// Unchanged proposal values on ALLOW_BOUNDED; otherwise `None`.
    ///
    /// Returning these values does not apply them to a controller or imply that
    /// a downstream physical safety filter has accepted them.
    pub fn admitted_commands(&self) -> Option<&[f64]> {
        self.admitted_commands.as_deref()
    }
}

#[derive(Clone, Debug)]
struct CachedLease {
    lease: MissionLease,
    receipt_digest: String,
    verified_at_monotonic_ns: u64,
    expires_at_monotonic_ns: u64,
    offline_budget_deadline_monotonic_ns: u64,
    last_command_sequence: Option<u64>,
    revoked: bool,
}

#[derive(Default)]
struct GateState {
    leases: HashMap<String, CachedLease>,
    revoked_lease_ids: HashSet<String>,
    revocation_cache_full: bool,
    last_monotonic_ns: Option<u64>,
}

/// Single-robot local admission gate.
///
/// Install it once per process/boot session. Its replay sequence and clock
/// high-water marks are in-memory only; they are not durable across restart or
/// shared between processes. A new boot epoch and fresh authority receipt are
/// required after reboot. Distributed replay protection belongs in the
/// durable authority/event subsystem.
pub struct AdmissionGate {
    profile: PlatformProfile,
    state: Mutex<GateState>,
}

impl AdmissionGate {
    /// Construct a local gate for one validated platform profile.
    pub fn new(profile: PlatformProfile) -> Self {
        Self {
            profile,
            state: Mutex::new(GateState::default()),
        }
    }

    /// Verify and cache a new mission lease.
    ///
    /// Cryptographic/issuer verification happens here, not during each command
    /// tick. A lease ID cannot be reinstalled in the same gate, even after
    /// revocation; reissue must use a new lease ID.
    pub fn install_lease<V: MissionLeaseVerifier + ?Sized>(
        &self,
        lease: MissionLease,
        verifier: &V,
    ) -> Result<(), LeaseInstallError> {
        lease.validate_structure()?;
        if lease.robot_id != self.profile.robot_id {
            return Err(LeaseInstallError::RobotIdentityMismatch);
        }
        if lease.hardware_profile_digest != self.profile.hardware_profile_digest {
            return Err(LeaseInstallError::HardwareProfileMismatch);
        }

        {
            let state = self
                .state
                .lock()
                .map_err(|_| LeaseInstallError::GateStateUnavailable)?;
            if state.leases.contains_key(&lease.lease_id) {
                return Err(LeaseInstallError::DuplicateLeaseId);
            }
            if state.revocation_cache_full {
                return Err(LeaseInstallError::RevocationCacheFull);
            }
            if state.revoked_lease_ids.contains(&lease.lease_id) {
                return Err(LeaseInstallError::LeaseAlreadyRevoked);
            }
        }

        let (
            receipt_digest,
            policy_digest,
            verified_at_monotonic_ns,
            expires_at_monotonic_ns,
            offline_budget_deadline_monotonic_ns,
            clock_uncertainty_at_verification_ns,
        ) = match verifier.verify_lease(&lease) {
            LeaseVerification::Verified {
                receipt_digest,
                policy_digest,
                verified_at_monotonic_ns,
                expires_at_monotonic_ns,
                offline_budget_deadline_monotonic_ns,
                clock_uncertainty_at_verification_ns,
            } => (
                receipt_digest,
                policy_digest,
                verified_at_monotonic_ns,
                expires_at_monotonic_ns,
                offline_budget_deadline_monotonic_ns,
                clock_uncertainty_at_verification_ns,
            ),
            LeaseVerification::Invalid => return Err(LeaseInstallError::AuthorityRejected),
            LeaseVerification::Unknown => return Err(LeaseInstallError::AuthorityUnknown),
            LeaseVerification::Unsupported => {
                return Err(LeaseInstallError::AuthorityUnsupported);
            }
        };

        if receipt_digest.trim().is_empty() || policy_digest != lease.policy_digest {
            return Err(LeaseInstallError::ReceiptBindingMismatch);
        }
        if clock_uncertainty_at_verification_ns > lease.max_clock_uncertainty_ns {
            return Err(LeaseInstallError::ClockUncertaintyExceeded);
        }
        if expires_at_monotonic_ns <= verified_at_monotonic_ns
            || offline_budget_deadline_monotonic_ns <= verified_at_monotonic_ns
            || offline_budget_deadline_monotonic_ns > expires_at_monotonic_ns
        {
            return Err(LeaseInstallError::InvalidLocalTimeNormalization);
        }
        let local_lease_window_ns = expires_at_monotonic_ns - verified_at_monotonic_ns;
        let local_offline_window_ns =
            offline_budget_deadline_monotonic_ns - verified_at_monotonic_ns;
        let signed_lease_window_ns = lease.expires_at_unix_ns - lease.issued_at_unix_ns;
        if local_lease_window_ns > signed_lease_window_ns
            || local_offline_window_ns > lease.offline_budget_ns
        {
            return Err(LeaseInstallError::InvalidLocalTimeNormalization);
        }

        let mut state = self
            .state
            .lock()
            .map_err(|_| LeaseInstallError::GateStateUnavailable)?;
        if state.leases.contains_key(&lease.lease_id) {
            return Err(LeaseInstallError::DuplicateLeaseId);
        }
        if state.revocation_cache_full {
            return Err(LeaseInstallError::RevocationCacheFull);
        }
        // Recheck after the slow verifier call to close the race where a
        // verified revocation arrives while the lease is being installed.
        if state.revoked_lease_ids.contains(&lease.lease_id) {
            return Err(LeaseInstallError::LeaseAlreadyRevoked);
        }
        state.leases.insert(
            lease.lease_id.clone(),
            CachedLease {
                lease,
                receipt_digest,
                verified_at_monotonic_ns,
                expires_at_monotonic_ns,
                offline_budget_deadline_monotonic_ns,
                last_command_sequence: None,
                revoked: false,
            },
        );
        Ok(())
    }

    /// Locally fence an installed lease after the caller has independently
    /// verified the corresponding revocation event/receipt.
    ///
    /// This method does not authenticate a remote revocation message. Call it
    /// only from a trusted local revocation adapter. Revocations for unknown
    /// lease IDs are retained as tombstones so later installs cannot resurrect
    /// them. If the bounded tombstone cache fills, all admission fails closed.
    pub fn revoke_lease(&self, lease_id: &str) -> Result<bool, LeaseInstallError> {
        if lease_id.trim().is_empty() {
            return Err(LeaseInstallError::MalformedRevocationId);
        }
        let mut state = self
            .state
            .lock()
            .map_err(|_| LeaseInstallError::GateStateUnavailable)?;
        if !state.revoked_lease_ids.contains(lease_id)
            && state.revoked_lease_ids.len() >= MAX_REVOKED_LEASE_IDS
        {
            state.revocation_cache_full = true;
            return Err(LeaseInstallError::RevocationCacheFull);
        }
        state.revoked_lease_ids.insert(lease_id.to_owned());
        let Some(cached) = state.leases.get_mut(lease_id) else {
            // Retain an unknown-lease tombstone so a concurrent or later
            // install cannot resurrect a lease already revoked upstream.
            return Ok(false);
        };
        cached.revoked = true;
        Ok(true)
    }

    /// Return the cached receipt digest for audit correlation.
    pub fn verification_receipt_digest(&self, lease_id: &str) -> Option<String> {
        let state = self.state.lock().ok()?;
        state
            .leases
            .get(lease_id)
            .map(|cached| cached.receipt_digest.clone())
    }

    /// Evaluate a proposal against the installed lease and local context.
    ///
    /// This method performs no I/O, signature verification, network request,
    /// clipping, transformation, planning, or actuation.
    pub fn admit(
        &self,
        context: &GateContext<'_>,
        proposal: &CommandProposal<'_>,
    ) -> AdmissionResult {
        let mut state = match self.state.lock() {
            Ok(state) => state,
            Err(_) => {
                return AdmissionResult::new(
                    AdmissionStatus::UnknownReconcile,
                    AdmissionReason::GateStateUnavailable,
                );
            }
        };

        // Borrow the two state fields separately so the monotonic clock
        // high-water mark can be checked/updated before the lease map is
        // mutably borrowed. The mark advances for every proposal observed
        // while the local gate is available, including denied proposals.
        if state.revocation_cache_full {
            return AdmissionResult::new(
                AdmissionStatus::UnknownReconcile,
                AdmissionReason::RevocationCacheFull,
            );
        }
        let GateState {
            leases,
            last_monotonic_ns,
            ..
        } = &mut *state;
        if let Some(previous_time) = *last_monotonic_ns {
            if context.now_monotonic_ns < previous_time {
                return AdmissionResult::new(
                    AdmissionStatus::UnknownReconcile,
                    AdmissionReason::MonotonicClockRollback,
                );
            }
        }
        *last_monotonic_ns = Some(context.now_monotonic_ns);

        let Some(cached) = leases.get_mut(proposal.lease_id) else {
            return AdmissionResult::new(
                AdmissionStatus::UnknownReconcile,
                AdmissionReason::LeaseNotInstalled,
            );
        };

        if cached.revoked {
            return AdmissionResult::new(AdmissionStatus::Revoked, AdmissionReason::LeaseRevoked);
        }

        let lease = &cached.lease;
        if context.now_monotonic_ns < cached.verified_at_monotonic_ns {
            return AdmissionResult::new(
                AdmissionStatus::UnknownReconcile,
                AdmissionReason::MonotonicClockRollback,
            );
        }

        match context.emergency_stop {
            InterlockState::Active => {
                return AdmissionResult::new(
                    AdmissionStatus::Deny,
                    AdmissionReason::EmergencyStopActive,
                );
            }
            InterlockState::Unknown => {
                return AdmissionResult::new(
                    AdmissionStatus::UnknownReconcile,
                    AdmissionReason::InterlockUnknown,
                );
            }
            InterlockState::Clear => {}
        }
        match context.watchdog {
            WatchdogState::Unhealthy => {
                return AdmissionResult::new(
                    AdmissionStatus::Deny,
                    AdmissionReason::WatchdogUnhealthy,
                );
            }
            WatchdogState::Unknown => {
                return AdmissionResult::new(
                    AdmissionStatus::UnknownReconcile,
                    AdmissionReason::WatchdogUnknown,
                );
            }
            WatchdogState::Healthy => {}
        }

        if context.robot_id != self.profile.robot_id || context.robot_id != lease.robot_id {
            return AdmissionResult::new(
                AdmissionStatus::Deny,
                AdmissionReason::RobotIdentityMismatch,
            );
        }
        if context.hardware_profile_digest != self.profile.hardware_profile_digest
            || context.hardware_profile_digest != lease.hardware_profile_digest
        {
            return AdmissionResult::new(
                AdmissionStatus::Deny,
                AdmissionReason::HardwareProfileMismatch,
            );
        }
        if context.key_epoch != lease.key_epoch {
            return AdmissionResult::new(AdmissionStatus::Deny, AdmissionReason::KeyEpochMismatch);
        }
        if context.boot_epoch != lease.boot_epoch {
            return AdmissionResult::new(AdmissionStatus::Deny, AdmissionReason::BootEpochMismatch);
        }
        if proposal.mission_id != lease.mission_id {
            return AdmissionResult::new(AdmissionStatus::Deny, AdmissionReason::MissionMismatch);
        }
        if !lease.task_scope.iter().any(|item| item == proposal.task_id) {
            return AdmissionResult::new(AdmissionStatus::Deny, AdmissionReason::TaskOutOfScope);
        }
        if !lease
            .workspace_scope
            .iter()
            .any(|item| item == proposal.workspace_id)
        {
            return AdmissionResult::new(
                AdmissionStatus::Deny,
                AdmissionReason::WorkspaceOutOfScope,
            );
        }
        if !lease
            .operating_modes
            .iter()
            .any(|item| item == proposal.operating_mode)
        {
            return AdmissionResult::new(
                AdmissionStatus::Deny,
                AdmissionReason::OperatingModeOutOfScope,
            );
        }

        if context.now_monotonic_ns >= cached.expires_at_monotonic_ns {
            return AdmissionResult::new(AdmissionStatus::Expired, AdmissionReason::LeaseExpired);
        }
        if context.now_monotonic_ns >= cached.offline_budget_deadline_monotonic_ns {
            return AdmissionResult::new(
                AdmissionStatus::Expired,
                AdmissionReason::OfflineBudgetExhausted,
            );
        }

        let revocation_epoch = match context.revocation_state {
            RevocationState::Fresh(epoch) => epoch,
            RevocationState::Stale | RevocationState::Unknown => {
                return AdmissionResult::new(
                    AdmissionStatus::UnknownReconcile,
                    AdmissionReason::RevocationStateUnknown,
                );
            }
        };
        if revocation_epoch > lease.revocation_epoch {
            return AdmissionResult::new(AdmissionStatus::Revoked, AdmissionReason::LeaseRevoked);
        }
        if revocation_epoch < lease.revocation_epoch {
            return AdmissionResult::new(
                AdmissionStatus::UnknownReconcile,
                AdmissionReason::RevocationEpochBehind,
            );
        }

        let Some(clock_uncertainty_ns) = context.clock_uncertainty_ns else {
            return AdmissionResult::new(
                AdmissionStatus::UnknownReconcile,
                AdmissionReason::ClockUncertaintyUnknown,
            );
        };
        if clock_uncertainty_ns > lease.max_clock_uncertainty_ns {
            return AdmissionResult::new(
                AdmissionStatus::UnknownReconcile,
                AdmissionReason::ClockUncertaintyExceeded,
            );
        }

        for (current, bound, reason) in [
            (
                context.policy_digest,
                lease.policy_digest.as_str(),
                AdmissionReason::PolicyDigestMismatch,
            ),
            (
                context.catalog_digest,
                lease.catalog_digest.as_str(),
                AdmissionReason::CatalogDigestMismatch,
            ),
            (
                context.calibration_digest,
                lease.calibration_digest.as_str(),
                AdmissionReason::CalibrationDigestMismatch,
            ),
            (
                context.dependency_profile_digest,
                lease.dependency_profile_digest.as_str(),
                AdmissionReason::DependencyDigestMismatch,
            ),
            (
                context.map_digest,
                lease.map_digest.as_str(),
                AdmissionReason::MapDigestMismatch,
            ),
        ] {
            if current.is_empty() || current != bound {
                return AdmissionResult::new(AdmissionStatus::UnknownReconcile, reason);
            }
        }

        let Some(sensor_time) = context.sensor_observed_at_monotonic_ns else {
            return AdmissionResult::new(
                AdmissionStatus::UnknownReconcile,
                AdmissionReason::SensorTimestampUnknown,
            );
        };
        if sensor_time > context.now_monotonic_ns {
            return AdmissionResult::new(
                AdmissionStatus::UnknownReconcile,
                AdmissionReason::SensorTimestampInFuture,
            );
        }
        if context.now_monotonic_ns - sensor_time > self.profile.max_sensor_age_ns {
            return AdmissionResult::new(
                AdmissionStatus::UnknownReconcile,
                AdmissionReason::SensorDataStale,
            );
        }

        let Some(localization_uncertainty_m) = context.localization_uncertainty_m else {
            return AdmissionResult::new(
                AdmissionStatus::UnknownReconcile,
                AdmissionReason::LocalizationUnknown,
            );
        };
        if !localization_uncertainty_m.is_finite() || localization_uncertainty_m < 0.0 {
            return AdmissionResult::new(
                AdmissionStatus::UnknownReconcile,
                AdmissionReason::LocalizationUnknown,
            );
        }
        if localization_uncertainty_m > self.profile.max_localization_uncertainty_m {
            return AdmissionResult::new(
                AdmissionStatus::UnknownReconcile,
                AdmissionReason::LocalizationUncertaintyExceeded,
            );
        }

        if proposal.planner_id.trim().is_empty() || proposal.planner_version.trim().is_empty() {
            return AdmissionResult::new(
                AdmissionStatus::UnknownReconcile,
                AdmissionReason::PlannerIdentityUnknown,
            );
        }
        if proposal.commands.len() != self.profile.actuator_bounds.len() {
            return AdmissionResult::new(
                AdmissionStatus::Deny,
                AdmissionReason::ActuatorDimensionMismatch,
            );
        }
        for (command, bound) in proposal.commands.iter().zip(&self.profile.actuator_bounds) {
            if !command.is_finite() {
                return AdmissionResult::new(
                    AdmissionStatus::Deny,
                    AdmissionReason::NonFiniteCommand,
                );
            }
            if *command < bound.minimum || *command > bound.maximum {
                return AdmissionResult::new(
                    AdmissionStatus::Deny,
                    AdmissionReason::CommandOutOfBounds,
                );
            }
        }
        if cached
            .last_command_sequence
            .is_some_and(|previous| proposal.command_sequence <= previous)
        {
            return AdmissionResult::new(
                AdmissionStatus::Deny,
                AdmissionReason::CommandSequenceReplay,
            );
        }

        cached.last_command_sequence = Some(proposal.command_sequence);
        AdmissionResult::allow(proposal.commands)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::{Arc, Barrier};
    use std::thread;

    struct StubVerifier {
        outcome: LeaseVerification,
    }

    impl MissionLeaseVerifier for StubVerifier {
        fn verify_lease(&self, lease: &MissionLease) -> LeaseVerification {
            match &self.outcome {
                LeaseVerification::Verified { .. } => LeaseVerification::Verified {
                    receipt_digest: "receipt-sha256".to_owned(),
                    policy_digest: lease.policy_digest.clone(),
                    verified_at_monotonic_ns: 100_000_000,
                    expires_at_monotonic_ns: 10_000_000_000,
                    offline_budget_deadline_monotonic_ns: 8_000_000_000,
                    clock_uncertainty_at_verification_ns: 100_000,
                },
                other => other.clone(),
            }
        }
    }

    fn verifier() -> StubVerifier {
        StubVerifier {
            outcome: LeaseVerification::Verified {
                receipt_digest: "unused".to_owned(),
                policy_digest: "unused".to_owned(),
                verified_at_monotonic_ns: 100_000_000,
                expires_at_monotonic_ns: 10_000_000_000,
                offline_budget_deadline_monotonic_ns: 8_000_000_000,
                clock_uncertainty_at_verification_ns: 100_000,
            },
        }
    }

    fn profile() -> PlatformProfile {
        PlatformProfile::new(
            "robot-01",
            "hardware-sha256",
            vec![
                ActuatorBounds {
                    minimum: -1.0,
                    maximum: 1.0,
                },
                ActuatorBounds {
                    minimum: -0.5,
                    maximum: 0.5,
                },
            ],
            50_000_000,
            0.25,
        )
        .expect("valid test profile")
    }

    fn lease() -> MissionLease {
        MissionLease {
            mission_id: "mission-01".to_owned(),
            lease_id: "lease-01".to_owned(),
            robot_id: "robot-01".to_owned(),
            key_epoch: 3,
            boot_epoch: "boot-a".to_owned(),
            task_scope: vec!["inspect".to_owned()],
            workspace_scope: vec!["zone-1".to_owned()],
            operating_modes: vec!["observe".to_owned()],
            hardware_profile_digest: "hardware-sha256".to_owned(),
            map_digest: "map-sha256".to_owned(),
            policy_digest: "policy-sha256".to_owned(),
            catalog_digest: "catalog-sha256".to_owned(),
            calibration_digest: "calibration-sha256".to_owned(),
            dependency_profile_digest: "dependency-sha256".to_owned(),
            revocation_epoch: 4,
            issued_at_unix_ns: 1_800_000_000_000_000_000,
            expires_at_unix_ns: 1_800_000_060_000_000_000,
            offline_budget_ns: 30_000_000_000,
            max_clock_uncertainty_ns: 2_000_000,
        }
    }

    fn context(now: u64) -> GateContext<'static> {
        GateContext {
            robot_id: "robot-01",
            hardware_profile_digest: "hardware-sha256",
            key_epoch: 3,
            boot_epoch: "boot-a",
            now_monotonic_ns: now,
            revocation_state: RevocationState::Fresh(4),
            clock_uncertainty_ns: Some(100_000),
            policy_digest: "policy-sha256",
            catalog_digest: "catalog-sha256",
            calibration_digest: "calibration-sha256",
            dependency_profile_digest: "dependency-sha256",
            map_digest: "map-sha256",
            sensor_observed_at_monotonic_ns: Some(now.saturating_sub(1_000_000)),
            localization_uncertainty_m: Some(0.1),
            emergency_stop: InterlockState::Clear,
            watchdog: WatchdogState::Healthy,
        }
    }

    fn proposal<'a>(commands: &'a [f64], sequence: u64) -> CommandProposal<'a> {
        CommandProposal {
            lease_id: "lease-01",
            mission_id: "mission-01",
            task_id: "inspect",
            workspace_id: "zone-1",
            operating_mode: "observe",
            command_sequence: sequence,
            commands,
            planner_id: "planner-alpha",
            planner_version: "1.2.0",
        }
    }

    fn installed_gate() -> AdmissionGate {
        let gate = AdmissionGate::new(profile());
        gate.install_lease(lease(), &verifier())
            .expect("lease installation");
        gate
    }

    #[test]
    fn valid_proposal_is_admitted_unchanged() {
        let gate = installed_gate();
        let commands = [0.25, -0.1];
        let result = gate.admit(&context(1_000_000_000), &proposal(&commands, 1));
        assert_eq!(result.status(), AdmissionStatus::AllowBounded);
        assert_eq!(result.admitted_commands(), Some(commands.as_slice()));
    }

    #[test]
    fn authority_is_verified_at_install_not_per_command() {
        let gate = installed_gate();
        let result = gate.admit(&context(1_000_000_000), &proposal(&[0.0, 0.0], 1));
        assert_eq!(result.status(), AdmissionStatus::AllowBounded);
        assert_eq!(
            gate.verification_receipt_digest("lease-01").as_deref(),
            Some("receipt-sha256")
        );
    }

    #[test]
    fn unknown_invalid_and_unsupported_authority_never_install() {
        for (outcome, expected) in [
            (
                LeaseVerification::Unknown,
                LeaseInstallError::AuthorityUnknown,
            ),
            (
                LeaseVerification::Invalid,
                LeaseInstallError::AuthorityRejected,
            ),
            (
                LeaseVerification::Unsupported,
                LeaseInstallError::AuthorityUnsupported,
            ),
        ] {
            let gate = AdmissionGate::new(profile());
            let stub = StubVerifier { outcome };
            assert_eq!(gate.install_lease(lease(), &stub), Err(expected));
            let result = gate.admit(&context(1_000_000_000), &proposal(&[0.0, 0.0], 1));
            assert_eq!(result.status(), AdmissionStatus::UnknownReconcile);
        }
    }

    #[test]
    fn policy_mismatch_in_verification_receipt_never_installs() {
        struct WrongPolicyVerifier;
        impl MissionLeaseVerifier for WrongPolicyVerifier {
            fn verify_lease(&self, _lease: &MissionLease) -> LeaseVerification {
                LeaseVerification::Verified {
                    receipt_digest: "receipt".to_owned(),
                    policy_digest: "wrong-policy".to_owned(),
                    verified_at_monotonic_ns: 100_000_000,
                    expires_at_monotonic_ns: 10_000_000_000,
                    offline_budget_deadline_monotonic_ns: 8_000_000_000,
                    clock_uncertainty_at_verification_ns: 100_000,
                }
            }
        }
        let gate = AdmissionGate::new(profile());
        assert_eq!(
            gate.install_lease(lease(), &WrongPolicyVerifier),
            Err(LeaseInstallError::ReceiptBindingMismatch)
        );
    }

    #[test]
    fn duplicate_lease_identifier_cannot_reset_sequence() {
        let gate = installed_gate();
        let commands = [0.1, 0.1];
        assert_eq!(
            gate.admit(&context(1_000_000_000), &proposal(&commands, 1))
                .status(),
            AdmissionStatus::AllowBounded
        );
        assert_eq!(
            gate.install_lease(lease(), &verifier()),
            Err(LeaseInstallError::DuplicateLeaseId)
        );
        assert_eq!(
            gate.admit(&context(1_000_000_000), &proposal(&commands, 1))
                .status(),
            AdmissionStatus::Deny
        );
    }

    #[test]
    fn revocation_tombstone_prevents_later_lease_install() {
        let gate = AdmissionGate::new(profile());
        assert_eq!(gate.revoke_lease("lease-01"), Ok(false));
        assert_eq!(
            gate.install_lease(lease(), &verifier()),
            Err(LeaseInstallError::LeaseAlreadyRevoked)
        );
    }

    #[test]
    fn revocation_arriving_during_verification_prevents_lease_install() {
        struct BlockingVerifier {
            entered: Arc<Barrier>,
            release: Arc<Barrier>,
        }

        impl MissionLeaseVerifier for BlockingVerifier {
            fn verify_lease(&self, lease: &MissionLease) -> LeaseVerification {
                self.entered.wait();
                self.release.wait();
                LeaseVerification::Verified {
                    receipt_digest: "receipt-sha256".to_owned(),
                    policy_digest: lease.policy_digest.clone(),
                    verified_at_monotonic_ns: 100_000_000,
                    expires_at_monotonic_ns: 10_000_000_000,
                    offline_budget_deadline_monotonic_ns: 8_000_000_000,
                    clock_uncertainty_at_verification_ns: 100_000,
                }
            }
        }

        let gate = Arc::new(AdmissionGate::new(profile()));
        let entered = Arc::new(Barrier::new(2));
        let release = Arc::new(Barrier::new(2));
        let worker_gate = Arc::clone(&gate);
        let worker_entered = Arc::clone(&entered);
        let worker_release = Arc::clone(&release);
        let worker = thread::spawn(move || {
            let verifier = BlockingVerifier {
                entered: worker_entered,
                release: worker_release,
            };
            worker_gate.install_lease(lease(), &verifier)
        });

        entered.wait();
        assert_eq!(gate.revoke_lease("lease-01"), Ok(false));
        release.wait();
        assert_eq!(
            worker.join().expect("installer thread completed"),
            Err(LeaseInstallError::LeaseAlreadyRevoked)
        );
    }

    #[test]
    fn revocation_cache_saturation_fails_closed() {
        let gate = installed_gate();
        for index in 0..MAX_REVOKED_LEASE_IDS {
            let lease_id = format!("revoked-{index}");
            assert_eq!(gate.revoke_lease(&lease_id), Ok(false));
        }
        assert_eq!(
            gate.revoke_lease("revocation-overflow"),
            Err(LeaseInstallError::RevocationCacheFull)
        );
        let result = gate.admit(&context(1_000_000_000), &proposal(&[0.0, 0.0], 1));
        assert_eq!(result.status(), AdmissionStatus::UnknownReconcile);
        assert_eq!(result.reason(), AdmissionReason::RevocationCacheFull);
        assert_eq!(
            gate.install_lease(lease(), &verifier()),
            Err(LeaseInstallError::RevocationCacheFull)
        );
    }

    #[test]
    fn explicit_local_revocation_fences_lease() {
        let gate = installed_gate();
        assert_eq!(gate.revoke_lease("lease-01"), Ok(true));
        let result = gate.admit(&context(1_000_000_000), &proposal(&[0.0, 0.0], 1));
        assert_eq!(result.status(), AdmissionStatus::Revoked);
        assert_eq!(result.admitted_commands(), None);
    }

    #[test]
    fn unknown_interlocks_and_watchdog_never_allow() {
        let gate = installed_gate();
        let mut ctx = context(1_000_000_000);
        ctx.emergency_stop = InterlockState::Unknown;
        assert_eq!(
            gate.admit(&ctx, &proposal(&[0.0, 0.0], 1)).status(),
            AdmissionStatus::UnknownReconcile
        );
        let mut ctx = context(1_000_000_000);
        ctx.emergency_stop = InterlockState::Active;
        assert_eq!(
            gate.admit(&ctx, &proposal(&[0.0, 0.0], 1)).status(),
            AdmissionStatus::Deny
        );
        let mut ctx = context(1_000_000_000);
        ctx.watchdog = WatchdogState::Unknown;
        assert_eq!(
            gate.admit(&ctx, &proposal(&[0.0, 0.0], 1)).status(),
            AdmissionStatus::UnknownReconcile
        );
        let mut ctx = context(1_000_000_000);
        ctx.watchdog = WatchdogState::Unhealthy;
        assert_eq!(
            gate.admit(&ctx, &proposal(&[0.0, 0.0], 1)).status(),
            AdmissionStatus::Deny
        );
    }

    #[test]
    fn identity_key_boot_and_platform_mismatches_deny() {
        let cases = [
            {
                let mut ctx = context(1_000_000_000);
                ctx.robot_id = "robot-02";
                ctx
            },
            {
                let mut ctx = context(1_000_000_000);
                ctx.hardware_profile_digest = "other-hardware";
                ctx
            },
            {
                let mut ctx = context(1_000_000_000);
                ctx.key_epoch = 99;
                ctx
            },
            {
                let mut ctx = context(1_000_000_000);
                ctx.boot_epoch = "boot-b";
                ctx
            },
        ];
        for ctx in cases {
            assert_eq!(
                installed_gate()
                    .admit(&ctx, &proposal(&[0.0, 0.0], 1))
                    .status(),
                AdmissionStatus::Deny
            );
        }
    }

    #[test]
    fn mission_and_capability_scope_mismatches_deny() {
        let gate = installed_gate();
        let commands = [0.0, 0.0];
        let mut p = proposal(&commands, 1);
        p.mission_id = "different";
        assert_eq!(
            gate.admit(&context(1_000_000_000), &p).status(),
            AdmissionStatus::Deny
        );
        let mut p = proposal(&commands, 1);
        p.task_id = "move";
        assert_eq!(
            gate.admit(&context(1_000_000_000), &p).status(),
            AdmissionStatus::Deny
        );
        let mut p = proposal(&commands, 1);
        p.workspace_id = "zone-2";
        assert_eq!(
            gate.admit(&context(1_000_000_000), &p).status(),
            AdmissionStatus::Deny
        );
        let mut p = proposal(&commands, 1);
        p.operating_mode = "navigate";
        assert_eq!(
            gate.admit(&context(1_000_000_000), &p).status(),
            AdmissionStatus::Deny
        );
    }

    #[test]
    fn expiry_offline_budget_and_clock_rollback_are_not_allowed() {
        let gate = installed_gate();
        assert_eq!(
            gate.admit(&context(10_000_000_000), &proposal(&[0.0, 0.0], 1))
                .status(),
            AdmissionStatus::Expired
        );

        let gate = installed_gate();
        assert_eq!(
            gate.admit(&context(8_000_000_000), &proposal(&[0.0, 0.0], 1))
                .status(),
            AdmissionStatus::Expired
        );

        let gate = installed_gate();
        assert_eq!(
            gate.admit(&context(2_000_000_000), &proposal(&[0.0, 0.0], 1))
                .status(),
            AdmissionStatus::AllowBounded
        );
        assert_eq!(
            gate.admit(&context(1_000_000_000), &proposal(&[0.0, 0.0], 2))
                .reason(),
            AdmissionReason::MonotonicClockRollback
        );
    }

    #[test]
    fn stale_unknown_ahead_and_newer_revocation_states_fail_closed() {
        let cases = [
            (RevocationState::Stale, AdmissionStatus::UnknownReconcile),
            (RevocationState::Unknown, AdmissionStatus::UnknownReconcile),
            (RevocationState::Fresh(3), AdmissionStatus::UnknownReconcile),
            (RevocationState::Fresh(5), AdmissionStatus::Revoked),
        ];
        for (revocation_state, expected) in cases {
            let gate = installed_gate();
            let mut ctx = context(1_000_000_000);
            ctx.revocation_state = revocation_state;
            assert_eq!(
                gate.admit(&ctx, &proposal(&[0.0, 0.0], 1)).status(),
                expected
            );
        }
    }

    #[test]
    fn missing_or_excessive_clock_uncertainty_never_allows() {
        let gate = installed_gate();
        let mut ctx = context(1_000_000_000);
        ctx.clock_uncertainty_ns = None;
        assert_eq!(
            gate.admit(&ctx, &proposal(&[0.0, 0.0], 1)).status(),
            AdmissionStatus::UnknownReconcile
        );

        let gate = installed_gate();
        let mut ctx = context(1_000_000_000);
        ctx.clock_uncertainty_ns = Some(3_000_000);
        assert_eq!(
            gate.admit(&ctx, &proposal(&[0.0, 0.0], 1)).status(),
            AdmissionStatus::UnknownReconcile
        );
    }

    #[test]
    fn digest_mismatches_and_sensor_freshness_fail_closed() {
        for field in 0..5 {
            let gate = installed_gate();
            let mut ctx = context(1_000_000_000);
            match field {
                0 => ctx.policy_digest = "other",
                1 => ctx.catalog_digest = "other",
                2 => ctx.calibration_digest = "other",
                3 => ctx.dependency_profile_digest = "other",
                _ => ctx.map_digest = "other",
            }
            assert_eq!(
                gate.admit(&ctx, &proposal(&[0.0, 0.0], 1)).status(),
                AdmissionStatus::UnknownReconcile
            );
        }

        let gate = installed_gate();
        let mut ctx = context(1_000_000_000);
        ctx.sensor_observed_at_monotonic_ns = None;
        assert_eq!(
            gate.admit(&ctx, &proposal(&[0.0, 0.0], 1)).status(),
            AdmissionStatus::UnknownReconcile
        );

        let gate = installed_gate();
        let mut ctx = context(1_000_000_000);
        ctx.sensor_observed_at_monotonic_ns = Some(2_000_000_000);
        assert_eq!(
            gate.admit(&ctx, &proposal(&[0.0, 0.0], 1)).status(),
            AdmissionStatus::UnknownReconcile
        );

        let gate = installed_gate();
        let mut ctx = context(1_000_000_000);
        ctx.sensor_observed_at_monotonic_ns = Some(0);
        assert_eq!(
            gate.admit(&ctx, &proposal(&[0.0, 0.0], 1)).reason(),
            AdmissionReason::SensorDataStale
        );
    }

    #[test]
    fn malformed_or_excessive_localization_never_allows() {
        for value in [
            None,
            Some(f64::NAN),
            Some(f64::INFINITY),
            Some(-0.1),
            Some(0.5),
        ] {
            let gate = installed_gate();
            let mut ctx = context(1_000_000_000);
            ctx.localization_uncertainty_m = value;
            assert_eq!(
                gate.admit(&ctx, &proposal(&[0.0, 0.0], 1)).status(),
                AdmissionStatus::UnknownReconcile
            );
        }
    }

    #[test]
    fn command_shape_finiteness_bounds_and_planner_identity_are_checked() {
        let gate = installed_gate();
        assert_eq!(
            gate.admit(&context(1_000_000_000), &proposal(&[0.0], 1))
                .reason(),
            AdmissionReason::ActuatorDimensionMismatch
        );

        for value in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
            let gate = installed_gate();
            assert_eq!(
                gate.admit(&context(1_000_000_000), &proposal(&[value, 0.0], 1))
                    .reason(),
                AdmissionReason::NonFiniteCommand
            );
        }

        let gate = installed_gate();
        assert_eq!(
            gate.admit(&context(1_000_000_000), &proposal(&[1.1, 0.0], 1))
                .reason(),
            AdmissionReason::CommandOutOfBounds
        );
        let gate = installed_gate();
        assert_eq!(
            gate.admit(&context(1_000_000_000), &proposal(&[0.0, -0.6], 1))
                .reason(),
            AdmissionReason::CommandOutOfBounds
        );

        let gate = installed_gate();
        let mut p = proposal(&[0.0, 0.0], 1);
        p.planner_id = "";
        assert_eq!(
            gate.admit(&context(1_000_000_000), &p).status(),
            AdmissionStatus::UnknownReconcile
        );
    }

    #[test]
    fn command_sequence_must_increase_strictly() {
        let gate = installed_gate();
        let commands = [0.0, 0.0];
        assert_eq!(
            gate.admit(&context(1_000_000_000), &proposal(&commands, 4))
                .status(),
            AdmissionStatus::AllowBounded
        );
        assert_eq!(
            gate.admit(&context(1_000_000_000), &proposal(&commands, 4))
                .reason(),
            AdmissionReason::CommandSequenceReplay
        );
        assert_eq!(
            gate.admit(&context(1_000_000_000), &proposal(&commands, 3))
                .reason(),
            AdmissionReason::CommandSequenceReplay
        );
        assert_eq!(
            gate.admit(&context(1_000_000_000), &proposal(&commands, 5))
                .status(),
            AdmissionStatus::AllowBounded
        );
    }

    #[test]
    fn concurrent_same_sequence_is_admitted_at_most_once() {
        let gate = Arc::new(installed_gate());
        let mut workers = Vec::new();
        for _ in 0..8 {
            let gate = Arc::clone(&gate);
            workers.push(thread::spawn(move || {
                let commands = [0.0, 0.0];
                gate.admit(&context(1_000_000_000), &proposal(&commands, 7))
                    .status()
            }));
        }
        let statuses: Vec<_> = workers
            .into_iter()
            .map(|worker| worker.join().expect("worker completed"))
            .collect();
        assert_eq!(
            statuses
                .iter()
                .filter(|status| **status == AdmissionStatus::AllowBounded)
                .count(),
            1
        );
        assert_eq!(
            statuses
                .iter()
                .filter(|status| **status == AdmissionStatus::Deny)
                .count(),
            7
        );
    }

    #[test]
    fn malformed_lease_scope_and_time_bounds_are_rejected() {
        let gate = AdmissionGate::new(profile());
        let mut malformed = lease();
        malformed.task_scope.clear();
        assert_eq!(
            gate.install_lease(malformed, &verifier()),
            Err(LeaseInstallError::MalformedLease)
        );

        let gate = AdmissionGate::new(profile());
        let mut malformed = lease();
        malformed.offline_budget_ns = 61_000_000_000;
        assert_eq!(
            gate.install_lease(malformed, &verifier()),
            Err(LeaseInstallError::InvalidLeaseTimeBounds)
        );
    }

    #[test]
    fn verifier_must_return_ordered_local_monotonic_deadlines() {
        struct InvalidNormalization;
        impl MissionLeaseVerifier for InvalidNormalization {
            fn verify_lease(&self, lease: &MissionLease) -> LeaseVerification {
                LeaseVerification::Verified {
                    receipt_digest: "receipt".to_owned(),
                    policy_digest: lease.policy_digest.clone(),
                    verified_at_monotonic_ns: 2_000_000_000,
                    expires_at_monotonic_ns: 1_000_000_000,
                    offline_budget_deadline_monotonic_ns: 1_500_000_000,
                    clock_uncertainty_at_verification_ns: 100_000,
                }
            }
        }

        let gate = AdmissionGate::new(profile());
        assert_eq!(
            gate.install_lease(lease(), &InvalidNormalization),
            Err(LeaseInstallError::InvalidLocalTimeNormalization)
        );
    }

    #[test]
    fn verifier_clock_uncertainty_must_be_within_signed_lease_limit() {
        struct UncertainClock;
        impl MissionLeaseVerifier for UncertainClock {
            fn verify_lease(&self, lease: &MissionLease) -> LeaseVerification {
                LeaseVerification::Verified {
                    receipt_digest: "receipt".to_owned(),
                    policy_digest: lease.policy_digest.clone(),
                    verified_at_monotonic_ns: 100_000_000,
                    expires_at_monotonic_ns: 10_000_000_000,
                    offline_budget_deadline_monotonic_ns: 8_000_000_000,
                    clock_uncertainty_at_verification_ns: 3_000_000,
                }
            }
        }

        let gate = AdmissionGate::new(profile());
        assert_eq!(
            gate.install_lease(lease(), &UncertainClock),
            Err(LeaseInstallError::ClockUncertaintyExceeded)
        );
    }

    #[test]
    fn local_command_time_before_lease_normalization_is_unknown() {
        let gate = installed_gate();
        let result = gate.admit(&context(99_000_000), &proposal(&[0.0, 0.0], 1));
        assert_eq!(result.status(), AdmissionStatus::UnknownReconcile);
        assert_eq!(result.reason(), AdmissionReason::MonotonicClockRollback);
    }

    #[test]
    fn verifier_cannot_extend_signed_lease_or_offline_duration() {
        struct ExtendedTimeMapping {
            expires_at_monotonic_ns: u64,
            offline_budget_deadline_monotonic_ns: u64,
        }
        impl MissionLeaseVerifier for ExtendedTimeMapping {
            fn verify_lease(&self, lease: &MissionLease) -> LeaseVerification {
                LeaseVerification::Verified {
                    receipt_digest: "receipt".to_owned(),
                    policy_digest: lease.policy_digest.clone(),
                    verified_at_monotonic_ns: 100_000_000,
                    expires_at_monotonic_ns: self.expires_at_monotonic_ns,
                    offline_budget_deadline_monotonic_ns: self.offline_budget_deadline_monotonic_ns,
                    clock_uncertainty_at_verification_ns: 100_000,
                }
            }
        }

        // Signed lease lifetime is 60 seconds; signed offline budget is 30 seconds.
        for verifier in [
            ExtendedTimeMapping {
                expires_at_monotonic_ns: 70_100_000_000,
                offline_budget_deadline_monotonic_ns: 8_000_000_000,
            },
            ExtendedTimeMapping {
                expires_at_monotonic_ns: 10_000_000_000,
                offline_budget_deadline_monotonic_ns: 30_100_000_000,
            },
        ] {
            let gate = AdmissionGate::new(profile());
            assert_eq!(
                gate.install_lease(lease(), &verifier),
                Err(LeaseInstallError::InvalidLocalTimeNormalization)
            );
        }
    }

    #[test]
    fn no_non_allow_result_carries_commands() {
        let gate = installed_gate();
        let mut ctx = context(1_000_000_000);
        ctx.emergency_stop = InterlockState::Active;
        let result = gate.admit(&ctx, &proposal(&[0.0, 0.0], 1));
        assert_ne!(result.status(), AdmissionStatus::AllowBounded);
        assert_eq!(result.admitted_commands(), None);
    }
}
