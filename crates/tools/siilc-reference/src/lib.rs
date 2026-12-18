// Copyright (C) 2024-2026 Tristan Stoltz / Luminous Dynamics
// SPDX-License-Identifier: Apache-2.0 OR MIT
#![forbid(unsafe_code)]

//! Inference-agnostic reference contracts for stochastic event authorization.
//!
//! This crate deliberately does not implement a PRNG, DRBG, hash, signature,
//! inference sampler, or durable ledger. Production adapters must supply those
//! through independently qualified interfaces. The in-memory types here are
//! a contract oracle and are not a security boundary against hostile code in
//! the same process.

use std::collections::{BTreeMap, BTreeSet};

/// A bounded ASCII identifier. Restricted bytes avoid Unicode-normalization
/// ambiguity in reference event identities. This is not a canonical wire codec.
#[derive(Clone, Debug, Eq, PartialEq, Ord, PartialOrd, Hash)]
pub struct Identifier(String);

impl Identifier {
    pub fn new(value: impl Into<String>) -> Result<Self, ContractError> {
        let value = value.into();
        let valid = !value.is_empty()
            && value.len() <= 64
            && value
                .bytes()
                .all(|byte| byte.is_ascii_alphanumeric() || b"-_.:".contains(&byte));
        if valid {
            Ok(Self(value))
        } else {
            Err(ContractError::InvalidIdentifier)
        }
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// Scope bound to an authority-issued generation. Policy digest is retained
/// in the event identity but deliberately excluded from quota keys, so policy
/// rotation cannot reset principal/generation budgets inside one broker epoch.
#[derive(Clone, Debug, Eq, PartialEq, Ord, PartialOrd, Hash)]
pub struct EventScope {
    tenant: Identifier,
    principal: Identifier,
    request: Identifier,
    generation: Identifier,
    policy_digest: [u8; 32],
}

impl EventScope {
    pub fn new(
        tenant: Identifier,
        principal: Identifier,
        request: Identifier,
        generation: Identifier,
        policy_digest: [u8; 32],
    ) -> Self {
        Self {
            tenant,
            principal,
            request,
            generation,
            policy_digest,
        }
    }

    pub fn tenant(&self) -> &Identifier {
        &self.tenant
    }

    pub fn principal(&self) -> &Identifier {
        &self.principal
    }

    pub fn request(&self) -> &Identifier {
        &self.request
    }

    pub fn generation(&self) -> &Identifier {
        &self.generation
    }

    pub fn policy_digest(&self) -> &[u8; 32] {
        &self.policy_digest
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd, Hash)]
pub enum Operation {
    DraftProposal,
    TargetEvaluation,
    AcceptanceDecision,
    ResidualResample,
    NativeSampling,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd, Hash)]
pub enum Purpose {
    DraftToken,
    TargetToken,
    AcceptanceUniform,
    ResidualToken,
    MainToken,
}

/// A semantic address for one stochastic operation. The same address is a
/// stable identity, not a promise that two engines produce the same random
/// value or token.
#[derive(Clone, Debug, Eq, PartialEq, Ord, PartialOrd, Hash)]
pub struct EventAddress {
    scope: EventScope,
    process_epoch: u64,
    logical_step: u64,
    operation: Operation,
    purpose: Purpose,
    draw_slot: u32,
}

impl EventAddress {
    pub fn new(
        scope: EventScope,
        process_epoch: u64,
        logical_step: u64,
        operation: Operation,
        purpose: Purpose,
        draw_slot: u32,
    ) -> Result<Self, ContractError> {
        let allowed = matches!(
            (operation, purpose),
            (Operation::DraftProposal, Purpose::DraftToken)
                | (Operation::TargetEvaluation, Purpose::TargetToken)
                | (Operation::AcceptanceDecision, Purpose::AcceptanceUniform)
                | (Operation::ResidualResample, Purpose::ResidualToken)
                | (Operation::NativeSampling, Purpose::MainToken)
        );
        if !allowed {
            return Err(ContractError::InvalidOperationPurpose);
        }
        Ok(Self {
            scope,
            process_epoch,
            logical_step,
            operation,
            purpose,
            draw_slot,
        })
    }

    pub fn scope(&self) -> &EventScope {
        &self.scope
    }

    pub fn process_epoch(&self) -> u64 {
        self.process_epoch
    }

    pub fn logical_step(&self) -> u64 {
        self.logical_step
    }

    pub fn operation(&self) -> Operation {
        self.operation
    }

    pub fn purpose(&self) -> Purpose {
        self.purpose
    }

    pub fn draw_slot(&self) -> u32 {
        self.draw_slot
    }
}

/// Identifier and digest of an authority-registered coupling plan.
/// The caller supplies only this reference; it does not supply the authority.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CouplingPlanRef {
    plan_id: Identifier,
    plan_digest: [u8; 32],
}

impl CouplingPlanRef {
    pub fn new(plan_id: Identifier, plan_digest: [u8; 32]) -> Self {
        Self {
            plan_id,
            plan_digest,
        }
    }

    pub fn plan_id(&self) -> &Identifier {
        &self.plan_id
    }

    pub fn plan_digest(&self) -> &[u8; 32] {
        &self.plan_digest
    }
}

/// Production implementations must resolve this exact identifier/digest in
/// an independently governed registry. Caller-provided plan content is never
/// accepted as proof of approval.
pub trait CouplingPlanAuthority {
    fn is_preapproved(&self, scope: &EventScope, plan: &CouplingPlanRef) -> bool;
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct QuotaPolicy {
    pub max_principal_events: u64,
    pub max_principal_draws: u64,
    pub max_generation_events: u64,
    pub max_generation_draws: u64,
}

#[derive(Clone, Copy, Debug, Default)]
struct Usage {
    events: u64,
    draws: u64,
}

#[derive(Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
struct PrincipalKey {
    tenant: Identifier,
    principal: Identifier,
    authority_epoch: u64,
}

#[derive(Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
struct GenerationKey {
    tenant: Identifier,
    principal: Identifier,
    request: Identifier,
    generation: Identifier,
    authority_epoch: u64,
}

impl EventScope {
    fn principal_key(&self, authority_epoch: u64) -> PrincipalKey {
        PrincipalKey {
            tenant: self.tenant.clone(),
            principal: self.principal.clone(),
            authority_epoch,
        }
    }

    fn generation_key(&self, authority_epoch: u64) -> GenerationKey {
        GenerationKey {
            tenant: self.tenant.clone(),
            principal: self.principal.clone(),
            request: self.request.clone(),
            generation: self.generation.clone(),
            authority_epoch,
        }
    }
}

/// In-memory reference authority broker. Reservations are charged at grant
/// creation and are not refunded on drop. This prevents cheap retry/grinding
/// within this process, but does not survive restart or coordinate hosts.
pub struct AuthorityBroker {
    policy: QuotaPolicy,
    authority_epoch: u64,
    next_lease_id: u64,
    principal_usage: BTreeMap<PrincipalKey, Usage>,
    generation_usage: BTreeMap<GenerationKey, Usage>,
}

impl AuthorityBroker {
    pub fn new(policy: QuotaPolicy, authority_epoch: u64) -> Self {
        Self {
            policy,
            authority_epoch,
            next_lease_id: 1,
            principal_usage: BTreeMap::new(),
            generation_usage: BTreeMap::new(),
        }
    }

    /// Atomically reserve event and draw capacity at both principal and
    /// generation scope. No state is mutated if any quota would be exceeded.
    pub fn authorize(
        &mut self,
        scope: EventScope,
        process_epoch: u64,
        reserved_events: u64,
        reserved_draws: u64,
    ) -> Result<SamplerPermit, ContractError> {
        if reserved_events == 0 || reserved_draws == 0 {
            return Err(ContractError::EmptyReservation);
        }

        let principal_key = scope.principal_key(self.authority_epoch);
        let generation_key = scope.generation_key(self.authority_epoch);
        let principal = self
            .principal_usage
            .get(&principal_key)
            .copied()
            .unwrap_or_default();
        let generation = self
            .generation_usage
            .get(&generation_key)
            .copied()
            .unwrap_or_default();

        let next_principal = add_usage(principal, reserved_events, reserved_draws)?;
        let next_generation = add_usage(generation, reserved_events, reserved_draws)?;

        if next_principal.events > self.policy.max_principal_events
            || next_principal.draws > self.policy.max_principal_draws
            || next_generation.events > self.policy.max_generation_events
            || next_generation.draws > self.policy.max_generation_draws
        {
            return Err(ContractError::QuotaExceeded);
        }

        let lease_id = self.next_lease_id;
        let next_lease_id = lease_id
            .checked_add(1)
            .ok_or(ContractError::CounterOverflow)?;

        self.principal_usage.insert(principal_key, next_principal);
        self.generation_usage
            .insert(generation_key, next_generation);
        self.next_lease_id = next_lease_id;

        Ok(SamplerPermit {
            lease_id,
            scope,
            process_epoch,
            remaining_events: reserved_events,
            remaining_draws: reserved_draws,
            used_addresses: BTreeSet::new(),
        })
    }
}

fn add_usage(current: Usage, events: u64, draws: u64) -> Result<Usage, ContractError> {
    Ok(Usage {
        events: current
            .events
            .checked_add(events)
            .ok_or(ContractError::CounterOverflow)?,
        draws: current
            .draws
            .checked_add(draws)
            .ok_or(ContractError::CounterOverflow)?,
    })
}

/// A non-cloneable, broker-issued capability. Fields are private so callers
/// cannot synthesize a grant by constructing a struct literal.
pub struct SamplerPermit {
    lease_id: u64,
    scope: EventScope,
    process_epoch: u64,
    remaining_events: u64,
    remaining_draws: u64,
    used_addresses: BTreeSet<EventAddress>,
}

impl SamplerPermit {
    pub fn remaining_events(&self) -> u64 {
        self.remaining_events
    }

    pub fn remaining_draws(&self) -> u64 {
        self.remaining_draws
    }

    /// Reserve an event under an externally pre-approved coupling-plan
    /// reference. The authority resolves the exact plan identifier and digest;
    /// the caller cannot authorize its own coupling policy.
    pub fn reserve_coupled_event<A: CouplingPlanAuthority>(
        &mut self,
        address: EventAddress,
        plan: CouplingPlanRef,
        authority: &A,
    ) -> Result<AuthorizedEvent, ContractError> {
        if address.scope != self.scope {
            return Err(ContractError::ScopeMismatch);
        }
        if address.process_epoch != self.process_epoch {
            return Err(ContractError::ProcessEpochChanged);
        }
        if !authority.is_preapproved(&self.scope, &plan) {
            return Err(ContractError::CouplingPlanNotApproved);
        }
        let mut event = self.reserve_event(address)?;
        event.coupling_plan = Some(plan);
        Ok(event)
    }

    pub fn reserve_event(
        &mut self,
        address: EventAddress,
    ) -> Result<AuthorizedEvent, ContractError> {
        if address.scope != self.scope {
            return Err(ContractError::ScopeMismatch);
        }
        if address.process_epoch != self.process_epoch {
            return Err(ContractError::ProcessEpochChanged);
        }
        if self.remaining_events == 0 {
            return Err(ContractError::EventBudgetExhausted);
        }
        if self.used_addresses.contains(&address) {
            return Err(ContractError::DuplicateEventAddress);
        }

        self.remaining_events -= 1;
        self.used_addresses.insert(address.clone());
        Ok(AuthorizedEvent {
            lease_id: self.lease_id,
            address,
            coupling_plan: None,
            draw_outcome: DrawOutcome::NotAttempted,
        })
    }

    /// Charge draw capacity before calling the source. A source error does not
    /// refund the reservation: it may have consumed state before failing.
    pub fn draw<S: DrawSource>(
        &mut self,
        event: &mut AuthorizedEvent,
        source: &mut S,
    ) -> Result<DrawRecord, ContractError> {
        if event.lease_id != self.lease_id {
            return Err(ContractError::GrantMismatch);
        }
        if event.address.scope != self.scope {
            return Err(ContractError::ScopeMismatch);
        }
        if event.draw_outcome != DrawOutcome::NotAttempted {
            return Err(ContractError::DrawAlreadyConsumed);
        }
        if self.remaining_draws == 0 {
            return Err(ContractError::DrawBudgetExhausted);
        }

        self.remaining_draws -= 1;
        // Once the source callback is entered, a failure may still have
        // advanced its internal state. Never refund or retry this address.
        event.draw_outcome = DrawOutcome::IndeterminateFailure;
        match source.draw(&event.address) {
            Ok(record) => {
                if record.counters.process_epoch != event.address.process_epoch {
                    return Err(ContractError::ProcessEpochChanged);
                }
                if record.counters.committed_draws > record.counters.generated_draws {
                    return Err(ContractError::CommittedExceedsGenerated);
                }
                event.draw_outcome = DrawOutcome::Succeeded;
                Ok(record)
            }
            Err(_) => Err(ContractError::DrawSourceFailure),
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum DrawOutcome {
    NotAttempted,
    Succeeded,
    IndeterminateFailure,
}

pub struct AuthorizedEvent {
    lease_id: u64,
    address: EventAddress,
    coupling_plan: Option<CouplingPlanRef>,
    draw_outcome: DrawOutcome,
}

impl AuthorizedEvent {
    pub fn address(&self) -> &EventAddress {
        &self.address
    }

    pub fn coupling_plan(&self) -> Option<&CouplingPlanRef> {
        self.coupling_plan.as_ref()
    }

    pub fn draw_outcome(&self) -> DrawOutcome {
        self.draw_outcome
    }

    pub fn draw_consumed(&self) -> bool {
        self.draw_outcome != DrawOutcome::NotAttempted
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct CounterSnapshot {
    pub process_epoch: u64,
    pub generated_draws: u64,
    pub committed_draws: u64,
}

/// Observation returned by a source adapter. The raw word is for immediate
/// sampler use only; it must not be emitted to normal telemetry or receipts.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct DrawRecord {
    pub word: u64,
    pub counters: CounterSnapshot,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct DrawSourceError;

pub trait DrawSource {
    fn draw(&mut self, address: &EventAddress) -> Result<DrawRecord, DrawSourceError>;
}

/// Adapter-side counter monitor. It intentionally does not assume a 1:1
/// mapping between RNG draws and committed tokens.
#[derive(Default)]
pub struct DrawCounterMonitor {
    process_epoch: Option<u64>,
    last_generated: u64,
    last_committed: u64,
}

impl DrawCounterMonitor {
    pub fn observe(&mut self, snapshot: CounterSnapshot) -> Result<(), ContractError> {
        if snapshot.committed_draws > snapshot.generated_draws {
            return Err(ContractError::CommittedExceedsGenerated);
        }

        match self.process_epoch {
            None => self.process_epoch = Some(snapshot.process_epoch),
            Some(epoch) if epoch != snapshot.process_epoch => {
                return Err(ContractError::ProcessEpochChanged);
            }
            Some(_) => {}
        }

        if snapshot.generated_draws < self.last_generated
            || snapshot.committed_draws < self.last_committed
        {
            return Err(ContractError::CounterRegression);
        }

        self.last_generated = snapshot.generated_draws;
        self.last_committed = snapshot.committed_draws;
        Ok(())
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum LifecycleState {
    Reserved,
    ReconciliationRequired,
    Derived,
    Proposed,
    Verified,
    Rejected,
    Committed,
}

/// In-memory lifecycle oracle. It is not a durable journal or a signed ledger.
#[derive(Default)]
pub struct EventLedger {
    states: BTreeMap<EventAddress, LifecycleState>,
    authorization_leases: BTreeMap<EventAddress, u64>,
    coupling_plans: BTreeMap<EventAddress, CouplingPlanRef>,
    outputs: BTreeMap<EventAddress, Identifier>,
    output_digests: BTreeMap<EventAddress, [u8; 32]>,
    output_owners: BTreeMap<Identifier, EventAddress>,
}

impl EventLedger {
    /// Persist the reservation only from a broker-issued capability and only
    /// before the source draw is entered. This is an in-memory ordering oracle,
    /// not durable pre-consumption authorization.
    pub fn reserve(&mut self, authorization: &AuthorizedEvent) -> Result<(), ContractError> {
        if authorization.draw_outcome != DrawOutcome::NotAttempted {
            return Err(ContractError::AuthorizationAfterConsumption);
        }
        let address = authorization.address.clone();
        if self.states.contains_key(&address) {
            return Err(ContractError::DuplicateEventAddress);
        }
        self.authorization_leases
            .insert(address.clone(), authorization.lease_id);
        if let Some(plan) = authorization.coupling_plan.clone() {
            self.coupling_plans.insert(address.clone(), plan);
        }
        self.states.insert(address, LifecycleState::Reserved);
        Ok(())
    }

    pub fn authorization_lease(&self, address: &EventAddress) -> Option<u64> {
        self.authorization_leases.get(address).copied()
    }

    pub fn coupling_plan(&self, address: &EventAddress) -> Option<&CouplingPlanRef> {
        self.coupling_plans.get(address)
    }

    /// Advance only when the matching authorized capability reports a
    /// successful source draw. A mere reservation or indeterminate source
    /// failure cannot be treated as a derived stochastic value.
    pub fn mark_derived(&mut self, authorization: &AuthorizedEvent) -> Result<(), ContractError> {
        let address = &authorization.address;
        self.verify_authorization_lease(authorization)?;
        if authorization.draw_outcome != DrawOutcome::Succeeded {
            return Err(ContractError::DrawNotSuccessfullyProduced);
        }
        self.transition(address, LifecycleState::Reserved, LifecycleState::Derived)
    }

    /// Record an indeterminate source failure as terminal for this event.
    /// The reserved draw budget remains consumed; a new event/reconciliation
    /// decision is required rather than retrying this address.
    pub fn mark_draw_indeterminate(
        &mut self,
        authorization: &AuthorizedEvent,
    ) -> Result<(), ContractError> {
        let address = &authorization.address;
        self.verify_authorization_lease(authorization)?;
        if authorization.draw_outcome != DrawOutcome::IndeterminateFailure {
            return Err(ContractError::DrawFailureNotIndeterminate);
        }
        self.transition(
            address,
            LifecycleState::Reserved,
            LifecycleState::ReconciliationRequired,
        )
    }

    fn verify_authorization_lease(
        &self,
        authorization: &AuthorizedEvent,
    ) -> Result<(), ContractError> {
        match self.authorization_leases.get(&authorization.address) {
            Some(lease_id) if *lease_id == authorization.lease_id => Ok(()),
            Some(_) => Err(ContractError::GrantMismatch),
            None => Err(ContractError::UnknownEvent),
        }
    }

    pub fn propose(&mut self, address: &EventAddress) -> Result<(), ContractError> {
        self.transition(address, LifecycleState::Derived, LifecycleState::Proposed)
    }

    pub fn verify(&mut self, address: &EventAddress) -> Result<(), ContractError> {
        self.transition(address, LifecycleState::Proposed, LifecycleState::Verified)
    }

    pub fn reject(&mut self, address: &EventAddress) -> Result<(), ContractError> {
        self.transition(address, LifecycleState::Proposed, LifecycleState::Rejected)
    }

    pub fn commit(
        &mut self,
        address: &EventAddress,
        output_id: Identifier,
        output_digest: [u8; 32],
    ) -> Result<(), ContractError> {
        let state = self.state(address).ok_or(ContractError::UnknownEvent)?;
        if state != LifecycleState::Verified {
            return Err(ContractError::InvalidTransition);
        }
        if self.output_owners.contains_key(&output_id) {
            return Err(ContractError::DuplicateOutputCommitment);
        }

        self.outputs.insert(address.clone(), output_id.clone());
        self.output_digests.insert(address.clone(), output_digest);
        self.output_owners.insert(output_id, address.clone());
        self.states
            .insert(address.clone(), LifecycleState::Committed);
        Ok(())
    }

    pub fn state(&self, address: &EventAddress) -> Option<LifecycleState> {
        self.states.get(address).copied()
    }

    pub fn committed_output(&self, address: &EventAddress) -> Option<&Identifier> {
        self.outputs.get(address)
    }

    pub fn committed_output_digest(&self, address: &EventAddress) -> Option<&[u8; 32]> {
        self.output_digests.get(address)
    }

    fn transition(
        &mut self,
        address: &EventAddress,
        expected: LifecycleState,
        next: LifecycleState,
    ) -> Result<(), ContractError> {
        let state = self.state(address).ok_or(ContractError::UnknownEvent)?;
        if state != expected {
            return Err(ContractError::InvalidTransition);
        }
        self.states.insert(address.clone(), next);
        Ok(())
    }
}

/// Digest provider for output bytes. Production adapters must use an
/// established, independently qualified digest. This crate defines no
/// digest construction.
pub trait PayloadDigest {
    fn digest(&self, payload: &[u8]) -> [u8; 32];
}

pub trait ReceiptVerifier {
    /// Implement with an independently pinned signature/canonicalization
    /// verifier. It must authenticate the committed digest and associated
    /// payload; this reference crate provides no cryptography.
    fn verify(
        &self,
        address: &EventAddress,
        output_id: &Identifier,
        output_digest: &[u8; 32],
        payload: &[u8],
        receipt: &[u8],
    ) -> bool;
}

/// Combined output verifier used by the release gate. Keeping digest and
/// receipt verification on one injected implementation prevents callers from
/// accidentally supplying mismatched policies/providers.
pub trait OutputReleaseVerifier: PayloadDigest + ReceiptVerifier {}
impl<T: PayloadDigest + ReceiptVerifier> OutputReleaseVerifier for T {}

/// One-shot output gate. It releases only bytes that match a committed ledger
/// output and pass an externally supplied receipt verifier.
#[derive(Default)]
pub struct OutputReleaseGate {
    released: BTreeSet<Identifier>,
}

impl OutputReleaseGate {
    pub fn release<'a, V: OutputReleaseVerifier>(
        &mut self,
        ledger: &EventLedger,
        address: &EventAddress,
        output_id: &Identifier,
        payload: &'a [u8],
        receipt: &[u8],
        verifier: &V,
    ) -> Result<&'a [u8], ContractError> {
        if ledger.state(address) != Some(LifecycleState::Committed) {
            return Err(ContractError::OutputNotCommitted);
        }
        if ledger.committed_output(address) != Some(output_id) {
            return Err(ContractError::OutputBindingMismatch);
        }
        if self.released.contains(output_id) {
            return Err(ContractError::OutputAlreadyReleased);
        }
        let committed_digest = ledger
            .committed_output_digest(address)
            .ok_or(ContractError::OutputBindingMismatch)?;
        if verifier.digest(payload) != *committed_digest {
            return Err(ContractError::OutputDigestMismatch);
        }
        if !verifier.verify(address, output_id, committed_digest, payload, receipt) {
            return Err(ContractError::ReceiptVerificationFailed);
        }

        self.released.insert(output_id.clone());
        Ok(payload)
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SamplingAlgorithm {
    StandardRejection,
    Greedy,
    FlyRelaxed,
    Unknown,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum DistributionClaim {
    ExactTargetMarginal,
    GreedyEquivalent,
    Approximate,
    NoClaim,
}

/// Prevents an algorithm from inheriting a stronger guarantee than it
/// actually declares. This validates metadata, not the sampler mathematics.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct AlgorithmProfile {
    pub algorithm: SamplingAlgorithm,
    pub claim: DistributionClaim,
}

impl AlgorithmProfile {
    pub fn validate(self) -> Result<(), ContractError> {
        let valid = matches!(
            (self.algorithm, self.claim),
            (
                SamplingAlgorithm::StandardRejection,
                DistributionClaim::ExactTargetMarginal
            ) | (
                SamplingAlgorithm::Greedy,
                DistributionClaim::GreedyEquivalent
            ) | (
                SamplingAlgorithm::FlyRelaxed,
                DistributionClaim::Approximate
            ) | (SamplingAlgorithm::FlyRelaxed, DistributionClaim::NoClaim)
                | (SamplingAlgorithm::Unknown, DistributionClaim::NoClaim)
        );
        if valid {
            Ok(())
        } else {
            Err(ContractError::InvalidAssuranceClaim)
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ContractError {
    InvalidIdentifier,
    InvalidOperationPurpose,
    CouplingPlanNotApproved,
    EmptyReservation,
    AuthorizationAfterConsumption,
    DrawNotSuccessfullyProduced,
    DrawFailureNotIndeterminate,
    QuotaExceeded,
    CounterOverflow,
    ScopeMismatch,
    EventBudgetExhausted,
    DrawBudgetExhausted,
    DuplicateEventAddress,
    GrantMismatch,
    DrawAlreadyConsumed,
    DrawSourceFailure,
    CommittedExceedsGenerated,
    ProcessEpochChanged,
    CounterRegression,
    UnknownEvent,
    InvalidTransition,
    DuplicateOutputCommitment,
    OutputNotCommitted,
    OutputBindingMismatch,
    OutputDigestMismatch,
    OutputAlreadyReleased,
    ReceiptVerificationFailed,
    InvalidAssuranceClaim,
}

impl std::fmt::Display for ContractError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(formatter, "{self:?}")
    }
}

impl std::error::Error for ContractError {}

#[cfg(test)]
mod tests {
    use super::*;

    fn id(value: &str) -> Identifier {
        Identifier::new(value).expect("fixture identifier")
    }

    fn scope(
        tenant: &str,
        principal: &str,
        request: &str,
        generation: &str,
        digest_byte: u8,
    ) -> EventScope {
        EventScope::new(
            id(tenant),
            id(principal),
            id(request),
            id(generation),
            [digest_byte; 32],
        )
    }

    fn address(scope: EventScope, step: u64, slot: u32) -> EventAddress {
        EventAddress::new(
            scope,
            7,
            step,
            Operation::NativeSampling,
            Purpose::MainToken,
            slot,
        )
        .expect("valid event address")
    }

    struct FixedSource {
        next: u64,
        fail: bool,
    }

    impl DrawSource for FixedSource {
        fn draw(&mut self, _address: &EventAddress) -> Result<DrawRecord, DrawSourceError> {
            if self.fail {
                return Err(DrawSourceError);
            }
            self.next += 1;
            Ok(DrawRecord {
                word: self.next,
                counters: CounterSnapshot {
                    process_epoch: 7,
                    generated_draws: self.next,
                    committed_draws: self.next.saturating_sub(1),
                },
            })
        }
    }

    struct FixtureVerifier;

    impl PayloadDigest for FixtureVerifier {
        fn digest(&self, payload: &[u8]) -> [u8; 32] {
            let mut digest = [0u8; 32];
            for (index, byte) in payload.iter().enumerate() {
                let slot = index % digest.len();
                digest[slot] = digest[slot].wrapping_add(*byte).rotate_left(1);
            }
            digest
        }
    }

    impl ReceiptVerifier for FixtureVerifier {
        fn verify(
            &self,
            _address: &EventAddress,
            _output_id: &Identifier,
            output_digest: &[u8; 32],
            payload: &[u8],
            receipt: &[u8],
        ) -> bool {
            *output_digest == FixtureVerifier.digest(payload) && payload == receipt
        }
    }

    fn lifecycle(ledger: &mut EventLedger, event: &EventAddress) {
        let mut authorization = AuthorizedEvent {
            lease_id: 1,
            address: event.clone(),
            coupling_plan: None,
            draw_outcome: DrawOutcome::NotAttempted,
        };
        ledger.reserve(&authorization).expect("reserve");
        authorization.draw_outcome = DrawOutcome::Succeeded;
        ledger.mark_derived(&authorization).expect("derive");
        ledger.propose(event).expect("propose");
        ledger.verify(event).expect("verify");
    }

    fn policy() -> QuotaPolicy {
        QuotaPolicy {
            max_principal_events: 5,
            max_principal_draws: 10,
            max_generation_events: 3,
            max_generation_draws: 6,
        }
    }

    #[test]
    fn identifiers_reject_ambiguous_or_unbounded_values() {
        assert!(Identifier::new("").is_err());
        assert!(Identifier::new("contains space").is_err());
        assert!(Identifier::new("x".repeat(65)).is_err());
        assert!(Identifier::new("request-01.v2:green_1").is_ok());
    }

    #[test]
    fn event_address_rejects_wrong_operation_purpose_pair() {
        let result = EventAddress::new(
            scope("t", "p", "r", "g", 1),
            7,
            0,
            Operation::AcceptanceDecision,
            Purpose::MainToken,
            0,
        );
        assert_eq!(result, Err(ContractError::InvalidOperationPurpose));
    }

    #[test]
    fn event_address_contains_explicit_sampler_process_epoch() {
        let event = address(scope("t", "p", "r", "g", 1), 5, 0);
        assert_eq!(event.process_epoch(), 7);
        assert_eq!(event.logical_step(), 5);
    }

    struct AllowPlan {
        approved_id: Identifier,
        approved_digest: [u8; 32],
    }

    impl CouplingPlanAuthority for AllowPlan {
        fn is_preapproved(&self, _scope: &EventScope, plan: &CouplingPlanRef) -> bool {
            plan.plan_id() == &self.approved_id && plan.plan_digest() == &self.approved_digest
        }
    }

    #[test]
    fn coupled_event_requires_exact_preapproved_plan_reference() {
        let scope = scope("t", "p", "r", "g", 1);
        let approved = CouplingPlanRef::new(id("plan-a"), [9; 32]);
        let authority = AllowPlan {
            approved_id: id("plan-a"),
            approved_digest: [9; 32],
        };
        let mut broker = AuthorityBroker::new(policy(), 3);
        let mut permit = broker.authorize(scope.clone(), 7, 1, 1).expect("grant");

        let wrong_digest = CouplingPlanRef::new(id("plan-a"), [8; 32]);
        assert_eq!(
            permit
                .reserve_coupled_event(address(scope.clone(), 0, 0), wrong_digest, &authority)
                .err(),
            Some(ContractError::CouplingPlanNotApproved)
        );

        let event = permit
            .reserve_coupled_event(address(scope, 0, 0), approved.clone(), &authority)
            .expect("approved plan");
        let mut ledger = EventLedger::default();
        ledger.reserve(&event).expect("reserve");
        assert_eq!(ledger.coupling_plan(event.address()), Some(&approved));
    }

    #[test]
    fn quota_reservation_is_atomic_on_failure() {
        let mut broker = AuthorityBroker::new(policy(), 3);
        let s = scope("t", "p", "r", "g", 1);
        assert!(broker.authorize(s.clone(), 7, 2, 4).is_ok());
        assert_eq!(
            broker.authorize(s.clone(), 7, 2, 4).err(),
            Some(ContractError::QuotaExceeded)
        );
        assert!(broker.authorize(s, 7, 1, 2).is_ok());
    }

    #[test]
    fn principal_event_budget_survives_request_generation_and_policy_rotation() {
        let mut broker = AuthorityBroker::new(policy(), 3);
        assert!(
            broker
                .authorize(scope("t", "p", "r1", "g1", 1), 7, 2, 4)
                .is_ok()
        );
        assert!(
            broker
                .authorize(scope("t", "p", "r2", "g2", 2), 7, 2, 4)
                .is_ok()
        );
        assert_eq!(
            broker
                .authorize(scope("t", "p", "r3", "g3", 3), 7, 2, 1)
                .err(),
            Some(ContractError::QuotaExceeded)
        );
    }

    #[test]
    fn principal_draw_budget_survives_request_and_generation_changes() {
        let limited = QuotaPolicy {
            max_principal_events: 10,
            max_principal_draws: 8,
            max_generation_events: 4,
            max_generation_draws: 6,
        };
        let mut broker = AuthorityBroker::new(limited, 3);
        assert!(
            broker
                .authorize(scope("t", "p", "r1", "g1", 1), 7, 2, 4)
                .is_ok()
        );
        assert_eq!(
            broker
                .authorize(scope("t", "p", "r2", "g2", 2), 7, 1, 5)
                .err(),
            Some(ContractError::QuotaExceeded)
        );
    }

    #[test]
    fn generation_event_budget_survives_policy_rotation() {
        let mut broker = AuthorityBroker::new(policy(), 3);
        assert!(
            broker
                .authorize(scope("t", "p", "r", "g", 1), 7, 2, 4)
                .is_ok()
        );
        assert_eq!(
            broker
                .authorize(scope("t", "p", "r", "g", 9), 7, 2, 1)
                .err(),
            Some(ContractError::QuotaExceeded)
        );
    }

    #[test]
    fn generation_draw_budget_survives_policy_rotation() {
        let mut broker = AuthorityBroker::new(policy(), 3);
        assert!(
            broker
                .authorize(scope("t", "p", "r", "g", 1), 7, 2, 4)
                .is_ok()
        );
        assert_eq!(
            broker
                .authorize(scope("t", "p", "r", "g", 9), 7, 1, 3)
                .err(),
            Some(ContractError::QuotaExceeded)
        );
    }

    #[test]
    fn permit_rejects_event_address_from_another_process_epoch() {
        let mut broker = AuthorityBroker::new(policy(), 3);
        let scope = scope("t", "p", "r", "g", 1);
        let mut permit = broker.authorize(scope.clone(), 7, 1, 1).expect("grant");
        let wrong_epoch = EventAddress::new(
            scope,
            8,
            0,
            Operation::NativeSampling,
            Purpose::MainToken,
            0,
        )
        .expect("valid operation and purpose");

        assert_eq!(
            permit.reserve_event(wrong_epoch).err(),
            Some(ContractError::ProcessEpochChanged)
        );
        assert_eq!(permit.remaining_events(), 1);
        assert_eq!(permit.remaining_draws(), 1);
    }

    #[test]
    fn permit_rejects_wrong_scope_and_duplicate_address() {
        let mut broker = AuthorityBroker::new(policy(), 3);
        let s = scope("t", "p", "r", "g", 1);
        let mut permit = broker.authorize(s.clone(), 7, 2, 2).expect("grant");
        let wrong = address(scope("t", "p", "other", "g", 1), 0, 0);
        assert_eq!(
            permit.reserve_event(wrong).err(),
            Some(ContractError::ScopeMismatch)
        );

        let event = address(s, 0, 0);
        assert!(permit.reserve_event(event.clone()).is_ok());
        assert_eq!(
            permit.reserve_event(event).err(),
            Some(ContractError::DuplicateEventAddress)
        );
    }

    struct EpochMismatchSource;

    impl DrawSource for EpochMismatchSource {
        fn draw(&mut self, _address: &EventAddress) -> Result<DrawRecord, DrawSourceError> {
            Ok(DrawRecord {
                word: 99,
                counters: CounterSnapshot {
                    process_epoch: 8,
                    generated_draws: 1,
                    committed_draws: 0,
                },
            })
        }
    }

    #[test]
    fn draw_rejects_counter_snapshot_from_wrong_process_epoch() {
        let mut broker = AuthorityBroker::new(policy(), 3);
        let s = scope("t", "p", "r", "g", 1);
        let mut permit = broker.authorize(s.clone(), 7, 1, 1).expect("grant");
        let mut event = permit.reserve_event(address(s, 0, 0)).expect("event");

        assert_eq!(
            permit.draw(&mut event, &mut EpochMismatchSource),
            Err(ContractError::ProcessEpochChanged)
        );
        assert_eq!(event.draw_outcome(), DrawOutcome::IndeterminateFailure);
        assert!(event.draw_consumed());
    }

    #[test]
    fn draw_budget_is_charged_before_source_failure() {
        let mut broker = AuthorityBroker::new(policy(), 3);
        let s = scope("t", "p", "r", "g", 1);
        let mut permit = broker.authorize(s.clone(), 7, 1, 1).expect("grant");
        let mut event = permit.reserve_event(address(s, 0, 0)).expect("event");
        let mut source = FixedSource {
            next: 0,
            fail: true,
        };

        assert_eq!(
            permit.draw(&mut event, &mut source).err(),
            Some(ContractError::DrawSourceFailure)
        );
        assert_eq!(permit.remaining_draws(), 0);
        assert!(event.draw_consumed());
        assert_eq!(
            permit.draw(&mut event, &mut source).err(),
            Some(ContractError::DrawAlreadyConsumed)
        );
    }

    #[test]
    fn permit_enforces_reserved_event_and_draw_caps() {
        let mut broker = AuthorityBroker::new(policy(), 3);
        let s = scope("t", "p", "r", "g", 1);
        let mut permit = broker.authorize(s.clone(), 7, 2, 1).expect("grant");
        let mut first = permit
            .reserve_event(address(s.clone(), 0, 0))
            .expect("first");
        let mut second = permit.reserve_event(address(s, 0, 1)).expect("second");
        let mut source = FixedSource {
            next: 0,
            fail: false,
        };

        permit.draw(&mut first, &mut source).expect("first draw");
        assert_eq!(
            permit.draw(&mut second, &mut source).err(),
            Some(ContractError::DrawBudgetExhausted)
        );
        let exhausted_event = address(scope("t", "p", "r", "g", 1), 1, 0);
        assert_eq!(
            permit.reserve_event(exhausted_event).err(),
            Some(ContractError::EventBudgetExhausted)
        );
    }

    #[test]
    fn ledger_rejects_reservation_after_source_draw_is_entered() {
        let mut broker = AuthorityBroker::new(policy(), 3);
        let scope = scope("t", "p", "r", "g", 1);
        let event_address = address(scope.clone(), 0, 0);
        let mut permit = broker.authorize(scope, 7, 1, 1).expect("grant");
        let mut authorization = permit
            .reserve_event(event_address)
            .expect("authorized event");
        let mut source = FixedSource {
            next: 0,
            fail: true,
        };

        assert_eq!(
            permit.draw(&mut authorization, &mut source).err(),
            Some(ContractError::DrawSourceFailure)
        );

        let mut ledger = EventLedger::default();
        assert_eq!(
            ledger.reserve(&authorization),
            Err(ContractError::AuthorizationAfterConsumption)
        );
    }

    #[test]
    fn ledger_requires_successful_draw_before_derivation() {
        let mut broker = AuthorityBroker::new(policy(), 3);
        let scope = scope("t", "p", "r", "g", 1);
        let address = address(scope.clone(), 0, 0);
        let mut permit = broker.authorize(scope, 7, 1, 1).expect("grant");
        let mut authorization = permit
            .reserve_event(address.clone())
            .expect("authorized event");
        let mut ledger = EventLedger::default();

        ledger.reserve(&authorization).expect("reserve");
        assert_eq!(
            ledger.mark_derived(&authorization),
            Err(ContractError::DrawNotSuccessfullyProduced)
        );

        let mut source = FixedSource {
            next: 0,
            fail: false,
        };
        permit
            .draw(&mut authorization, &mut source)
            .expect("successful draw");
        ledger
            .mark_derived(&authorization)
            .expect("derive after draw");
        assert_eq!(
            ledger.authorization_lease(&address),
            Some(authorization.lease_id)
        );
    }

    #[test]
    fn indeterminate_draw_requires_reconciliation_and_cannot_commit() {
        let mut broker = AuthorityBroker::new(policy(), 3);
        let scope = scope("t", "p", "r", "g", 1);
        let address = address(scope.clone(), 0, 0);
        let mut permit = broker.authorize(scope, 7, 1, 1).expect("grant");
        let mut authorization = permit
            .reserve_event(address.clone())
            .expect("authorized event");
        let mut ledger = EventLedger::default();
        ledger.reserve(&authorization).expect("reserve");

        let mut source = FixedSource {
            next: 0,
            fail: true,
        };
        assert_eq!(
            permit.draw(&mut authorization, &mut source),
            Err(ContractError::DrawSourceFailure)
        );
        assert_eq!(
            ledger.mark_derived(&authorization),
            Err(ContractError::DrawNotSuccessfullyProduced)
        );
        ledger
            .mark_draw_indeterminate(&authorization)
            .expect("record indeterminate draw");
        assert_eq!(
            ledger.state(&address),
            Some(LifecycleState::ReconciliationRequired)
        );
        assert_eq!(
            ledger.commit(&address, id("must-not-commit"), [1; 32]),
            Err(ContractError::InvalidTransition)
        );
    }

    #[test]
    fn draw_returns_word_but_receipt_keeps_counters_separate() {
        let mut broker = AuthorityBroker::new(policy(), 3);
        let s = scope("t", "p", "r", "g", 1);
        let mut permit = broker.authorize(s.clone(), 7, 1, 1).expect("grant");
        let mut event = permit.reserve_event(address(s, 0, 0)).expect("event");
        let mut source = FixedSource {
            next: 0,
            fail: false,
        };

        let draw = permit.draw(&mut event, &mut source).expect("draw");
        assert_eq!(draw.word, 1);
        assert_eq!(draw.counters.generated_draws, 1);
        assert_eq!(draw.counters.committed_draws, 0);
    }

    #[test]
    fn counter_monitor_allows_generated_and_committed_counts_to_differ() {
        let mut monitor = DrawCounterMonitor::default();
        assert!(
            monitor
                .observe(CounterSnapshot {
                    process_epoch: 7,
                    generated_draws: 5,
                    committed_draws: 2,
                })
                .is_ok()
        );
        assert!(
            monitor
                .observe(CounterSnapshot {
                    process_epoch: 7,
                    generated_draws: 8,
                    committed_draws: 3,
                })
                .is_ok()
        );
    }

    #[test]
    fn counter_monitor_rejects_regression_and_epoch_change() {
        let mut monitor = DrawCounterMonitor::default();
        monitor
            .observe(CounterSnapshot {
                process_epoch: 7,
                generated_draws: 5,
                committed_draws: 2,
            })
            .expect("first observation");

        assert_eq!(
            monitor.observe(CounterSnapshot {
                process_epoch: 7,
                generated_draws: 4,
                committed_draws: 2,
            }),
            Err(ContractError::CounterRegression)
        );
        assert_eq!(
            monitor.observe(CounterSnapshot {
                process_epoch: 8,
                generated_draws: 6,
                committed_draws: 2,
            }),
            Err(ContractError::ProcessEpochChanged)
        );
    }

    #[test]
    fn counter_monitor_rejects_committed_greater_than_generated() {
        let mut monitor = DrawCounterMonitor::default();
        assert_eq!(
            monitor.observe(CounterSnapshot {
                process_epoch: 7,
                generated_draws: 1,
                committed_draws: 2,
            }),
            Err(ContractError::CommittedExceedsGenerated)
        );
    }

    #[test]
    fn lifecycle_rejects_skipped_and_reordered_transitions() {
        let event = address(scope("t", "p", "r", "g", 1), 0, 0);
        let mut ledger = EventLedger::default();
        let mut authorization = AuthorizedEvent {
            lease_id: 1,
            address: event.clone(),
            coupling_plan: None,
            draw_outcome: DrawOutcome::NotAttempted,
        };
        ledger.reserve(&authorization).expect("reserve");
        assert_eq!(ledger.verify(&event), Err(ContractError::InvalidTransition));
        authorization.draw_outcome = DrawOutcome::Succeeded;
        ledger.mark_derived(&authorization).expect("derive");
        assert_eq!(
            ledger.commit(&event, id("out-1"), [1; 32]),
            Err(ContractError::InvalidTransition)
        );
    }

    #[test]
    fn lifecycle_allows_one_verified_commit() {
        let event = address(scope("t", "p", "r", "g", 1), 0, 0);
        let mut ledger = EventLedger::default();
        lifecycle(&mut ledger, &event);
        ledger.commit(&event, id("out-1"), [1; 32]).expect("commit");
        assert_eq!(ledger.state(&event), Some(LifecycleState::Committed));
    }

    #[test]
    fn rejected_event_cannot_be_committed() {
        let event = address(scope("t", "p", "r", "g", 1), 0, 0);
        let mut ledger = EventLedger::default();
        let mut authorization = AuthorizedEvent {
            lease_id: 1,
            address: event.clone(),
            coupling_plan: None,
            draw_outcome: DrawOutcome::NotAttempted,
        };
        ledger.reserve(&authorization).expect("reserve");
        authorization.draw_outcome = DrawOutcome::Succeeded;
        ledger.mark_derived(&authorization).expect("derive");
        ledger.propose(&event).expect("propose");
        ledger.reject(&event).expect("reject");
        assert_eq!(
            ledger.commit(&event, id("out-1"), [1; 32]),
            Err(ContractError::InvalidTransition)
        );
    }

    #[test]
    fn duplicate_output_id_cannot_be_committed_to_two_events() {
        let scope = scope("t", "p", "r", "g", 1);
        let first = address(scope.clone(), 0, 0);
        let second = address(scope, 1, 0);
        let mut ledger = EventLedger::default();
        lifecycle(&mut ledger, &first);
        lifecycle(&mut ledger, &second);
        ledger
            .commit(&first, id("same-output"), [1; 32])
            .expect("first commit");
        assert_eq!(
            ledger.commit(&second, id("same-output"), [1; 32]),
            Err(ContractError::DuplicateOutputCommitment)
        );
    }

    #[test]
    fn release_requires_committed_output_and_matching_receipt() {
        let event = address(scope("t", "p", "r", "g", 1), 0, 0);
        let mut ledger = EventLedger::default();
        lifecycle(&mut ledger, &event);
        let payload = b"verified token";
        ledger
            .commit(&event, id("out-1"), FixtureVerifier.digest(payload))
            .expect("commit");

        let mut gate = OutputReleaseGate::default();
        assert_eq!(
            gate.release(
                &ledger,
                &event,
                &id("out-1"),
                payload,
                b"wrong",
                &FixtureVerifier
            ),
            Err(ContractError::ReceiptVerificationFailed)
        );
        assert_eq!(
            gate.release(
                &ledger,
                &event,
                &id("out-1"),
                payload,
                payload,
                &FixtureVerifier
            ),
            Ok(payload.as_slice())
        );
    }

    #[test]
    fn output_can_be_released_only_once() {
        let event = address(scope("t", "p", "r", "g", 1), 0, 0);
        let mut ledger = EventLedger::default();
        lifecycle(&mut ledger, &event);
        let payload = b"x";
        ledger
            .commit(&event, id("out-1"), FixtureVerifier.digest(payload))
            .expect("commit");

        let mut gate = OutputReleaseGate::default();
        gate.release(
            &ledger,
            &event,
            &id("out-1"),
            payload,
            payload,
            &FixtureVerifier,
        )
        .expect("first release");
        assert_eq!(
            gate.release(
                &ledger,
                &event,
                &id("out-1"),
                payload,
                payload,
                &FixtureVerifier
            ),
            Err(ContractError::OutputAlreadyReleased)
        );
    }

    #[test]
    fn output_release_rejects_payload_that_differs_from_committed_digest() {
        let event = address(scope("t", "p", "r", "g", 1), 0, 0);
        let mut ledger = EventLedger::default();
        lifecycle(&mut ledger, &event);
        ledger
            .commit(&event, id("out-1"), FixtureVerifier.digest(b"original"))
            .expect("commit");

        let mut gate = OutputReleaseGate::default();
        let altered = b"altered";
        assert_eq!(
            gate.release(
                &ledger,
                &event,
                &id("out-1"),
                altered,
                altered,
                &FixtureVerifier
            ),
            Err(ContractError::OutputDigestMismatch)
        );
    }

    #[test]
    fn output_release_rejects_uncommitted_event() {
        let event = address(scope("t", "p", "r", "g", 1), 0, 0);
        let mut ledger = EventLedger::default();
        lifecycle(&mut ledger, &event);
        let mut gate = OutputReleaseGate::default();
        let payload = b"x";
        assert_eq!(
            gate.release(
                &ledger,
                &event,
                &id("out-1"),
                payload,
                payload,
                &FixtureVerifier
            ),
            Err(ContractError::OutputNotCommitted)
        );
    }

    #[test]
    fn relaxed_algorithm_cannot_claim_exact_target_marginal() {
        assert_eq!(
            AlgorithmProfile {
                algorithm: SamplingAlgorithm::FlyRelaxed,
                claim: DistributionClaim::ExactTargetMarginal,
            }
            .validate(),
            Err(ContractError::InvalidAssuranceClaim)
        );
        assert!(
            AlgorithmProfile {
                algorithm: SamplingAlgorithm::FlyRelaxed,
                claim: DistributionClaim::Approximate,
            }
            .validate()
            .is_ok()
        );
    }

    #[test]
    fn unknown_algorithm_must_abstain_from_distribution_claim() {
        assert_eq!(
            AlgorithmProfile {
                algorithm: SamplingAlgorithm::Unknown,
                claim: DistributionClaim::ExactTargetMarginal,
            }
            .validate(),
            Err(ContractError::InvalidAssuranceClaim)
        );
        assert!(
            AlgorithmProfile {
                algorithm: SamplingAlgorithm::Unknown,
                claim: DistributionClaim::NoClaim,
            }
            .validate()
            .is_ok()
        );
    }

    #[test]
    fn standard_rejection_profile_can_declare_target_marginal() {
        assert!(
            AlgorithmProfile {
                algorithm: SamplingAlgorithm::StandardRejection,
                claim: DistributionClaim::ExactTargetMarginal,
            }
            .validate()
            .is_ok()
        );
    }
}
