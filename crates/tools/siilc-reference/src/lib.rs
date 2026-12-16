#![forbid(unsafe_code)]

//! Dependency-free reference model for inference-agnostic stochastic event
//! contracts. This crate is deliberately outside the root Symtropy workspace.
//!
//! The structural verifier in this crate is a test/reference implementation,
//! not a credential issuer, cryptographic verifier, RNG, or production policy
//! enforcement point. Production adapters must supply owner-controlled
//! verifiers and persistence.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

pub type Digest = [u8; 32];

#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd, Hash)]
pub enum Operation {
    DraftProposal,
    TargetSample,
    AcceptReject,
    ResidualSample,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd, Hash)]
pub enum Purpose {
    DraftProposal,
    TargetSelection,
    AcceptanceDecision,
    ResidualSelection,
}

impl Operation {
    pub fn permits(self, purpose: Purpose) -> bool {
        matches!(
            (self, purpose),
            (Self::DraftProposal, Purpose::DraftProposal)
                | (Self::TargetSample, Purpose::TargetSelection)
                | (Self::AcceptReject, Purpose::AcceptanceDecision)
                | (Self::ResidualSample, Purpose::ResidualSelection)
        )
    }
}

#[derive(Clone, Debug, Eq, PartialEq, Ord, PartialOrd, Hash)]
pub struct EventAddress {
    pub tenant_id: String,
    pub request_id: String,
    pub generation_id: String,
    pub policy_digest: Digest,
    pub process_epoch: u64,
    pub logical_step: u64,
    pub operation: Operation,
    pub purpose: Purpose,
    pub draw_slot: u32,
}

impl EventAddress {
    pub fn validate(&self) -> Result<(), ContractError> {
        if self.tenant_id.trim().is_empty()
            || self.request_id.trim().is_empty()
            || self.generation_id.trim().is_empty()
        {
            return Err(ContractError::InvalidAddress);
        }

        if !self.operation.permits(self.purpose) {
            return Err(ContractError::OperationPurposeMismatch);
        }

        Ok(())
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CapabilityGrant {
    pub grant_id: String,
    pub tenant_id: String,
    pub principal_id: String,
    pub request_id: String,
    pub generation_id: String,
    pub policy_digest: Digest,
    pub process_epoch: u64,
    pub first_logical_step: u64,
    pub last_logical_step: u64,
    pub allowed_operations: BTreeSet<(Operation, Purpose)>,
    pub max_events: u64,
    pub max_draws: u64,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct BudgetLimits {
    pub per_principal_events: u64,
    pub per_principal_draws: u64,
    pub per_generation_events: u64,
    pub per_generation_draws: u64,
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct BudgetUsage {
    pub events: u64,
    pub draws: u64,
}

#[derive(Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
struct GenerationKey {
    tenant_id: String,
    request_id: String,
    generation_id: String,
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct BudgetTracker {
    principal: BTreeMap<String, BudgetUsage>,
    generation: BTreeMap<GenerationKey, BudgetUsage>,
    grant: BTreeMap<String, BudgetUsage>,
}

impl BudgetTracker {
    pub fn reserve(
        &mut self,
        grant: &CapabilityGrant,
        address: &EventAddress,
        draw_capacity: u64,
        limits: BudgetLimits,
    ) -> Result<(), ContractError> {
        if draw_capacity == 0 {
            return Err(ContractError::ZeroDrawReservation);
        }

        let principal_next = checked_add_usage(
            self.principal
                .get(&grant.principal_id)
                .copied()
                .unwrap_or_default(),
            draw_capacity,
        )?;
        let generation_key = GenerationKey {
            tenant_id: address.tenant_id.clone(),
            request_id: address.request_id.clone(),
            generation_id: address.generation_id.clone(),
        };
        let generation_next = checked_add_usage(
            self.generation
                .get(&generation_key)
                .copied()
                .unwrap_or_default(),
            draw_capacity,
        )?;
        let grant_next = checked_add_usage(
            self.grant
                .get(&grant.grant_id)
                .copied()
                .unwrap_or_default(),
            draw_capacity,
        )?;

        if principal_next.events > limits.per_principal_events
            || principal_next.draws > limits.per_principal_draws
        {
            return Err(ContractError::PrincipalBudgetExceeded);
        }

        if generation_next.events > limits.per_generation_events
            || generation_next.draws > limits.per_generation_draws
        {
            return Err(ContractError::GenerationBudgetExceeded);
        }

        if grant_next.events > grant.max_events || grant_next.draws > grant.max_draws {
            return Err(ContractError::GrantBudgetExceeded);
        }

        // All checks happen before mutation, so a rejected reservation does
        // not consume budget in this single-process reference model.
        self.principal
            .insert(grant.principal_id.clone(), principal_next);
        self.generation.insert(generation_key, generation_next);
        self.grant.insert(grant.grant_id.clone(), grant_next);
        Ok(())
    }

    pub fn principal_usage(&self, principal_id: &str) -> BudgetUsage {
        self.principal
            .get(principal_id)
            .copied()
            .unwrap_or_default()
    }
}

fn checked_add_usage(current: BudgetUsage, draws: u64) -> Result<BudgetUsage, ContractError> {
    Ok(BudgetUsage {
        events: current
            .events
            .checked_add(1)
            .ok_or(ContractError::BudgetOverflow)?,
        draws: current
            .draws
            .checked_add(draws)
            .ok_or(ContractError::BudgetOverflow)?,
    })
}

pub trait GrantVerifier {
    fn verify_grant(
        &self,
        grant: &CapabilityGrant,
        address: &EventAddress,
        draw_capacity: u64,
    ) -> Result<(), ContractError>;
}

/// Structural fixture verifier. It checks scope and limits, but performs no
/// signature verification and must not be used as a production issuer.
#[derive(Clone, Copy, Debug, Default)]
pub struct StructuralGrantVerifier;

impl GrantVerifier for StructuralGrantVerifier {
    fn verify_grant(
        &self,
        grant: &CapabilityGrant,
        address: &EventAddress,
        draw_capacity: u64,
    ) -> Result<(), ContractError> {
        if grant.grant_id.trim().is_empty() || grant.principal_id.trim().is_empty() {
            return Err(ContractError::InvalidGrant);
        }

        let scope_matches = grant.tenant_id == address.tenant_id
            && grant.request_id == address.request_id
            && grant.generation_id == address.generation_id
            && grant.policy_digest == address.policy_digest
            && grant.process_epoch == address.process_epoch
            && (grant.first_logical_step..=grant.last_logical_step)
                .contains(&address.logical_step);

        if !scope_matches {
            return Err(ContractError::GrantScopeMismatch);
        }

        if !grant
            .allowed_operations
            .contains(&(address.operation, address.purpose))
        {
            return Err(ContractError::OperationNotGranted);
        }

        if draw_capacity == 0 || draw_capacity > grant.max_draws || grant.max_events == 0 {
            return Err(ContractError::GrantBudgetExceeded);
        }

        Ok(())
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CouplingPlanRef {
    pub plan_id: String,
    pub plan_digest: Digest,
}

pub trait CouplingPlanAuthority {
    fn is_preapproved(&self, plan: &CouplingPlanRef) -> bool;
}

pub fn validate_coupling_plan(
    plan: &CouplingPlanRef,
    authority: &dyn CouplingPlanAuthority,
) -> Result<(), ContractError> {
    if plan.plan_id.trim().is_empty() || !authority.is_preapproved(plan) {
        return Err(ContractError::CouplingPlanNotApproved);
    }
    Ok(())
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum EventState {
    Authorized,
    Derived,
    Proposed,
    Verified,
    Committed,
    Rejected,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ReceiptEvidence {
    pub receipt_id: String,
    pub payload_digest: Digest,
    pub detached_signature: Vec<u8>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct EventRecord {
    pub address: EventAddress,
    pub state: EventState,
    pub reserved_draws: u64,
    pub candidate_digest: Option<Digest>,
    pub receipt: Option<ReceiptEvidence>,
    pub output_id: Option<String>,
    pub output_digest: Option<Digest>,
    pub rejection_code: Option<String>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct TransitionRecord {
    pub address: EventAddress,
    pub from: Option<EventState>,
    pub to: EventState,
}

pub trait ReceiptVerifier {
    fn verify_receipt(
        &self,
        address: &EventAddress,
        candidate_digest: &Digest,
        receipt: &ReceiptEvidence,
    ) -> bool;
}

pub trait OutputReleaseVerifier {
    fn verify_output(
        &self,
        address: &EventAddress,
        receipt: &ReceiptEvidence,
        output_id: &str,
        output_digest: &Digest,
    ) -> bool;
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ContractError {
    InvalidAddress,
    OperationPurposeMismatch,
    InvalidGrant,
    GrantScopeMismatch,
    OperationNotGranted,
    GrantBudgetExceeded,
    PrincipalBudgetExceeded,
    GenerationBudgetExceeded,
    BudgetOverflow,
    ZeroDrawReservation,
    DrawWindowOverflow,
    DuplicateEvent,
    EventNotFound,
    InvalidTransition,
    CouplingPlanNotApproved,
    CounterEpochMismatch,
    CounterRegression,
    CommittedExceedsGenerated,
    CounterMappingMismatch,
    ReceiptRejected,
    OutputRejected,
    DuplicateOutput,
    EmptyOutputId,
    JournalProjectionMismatch,
}

impl fmt::Display for ContractError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{self:?}")
    }
}

impl std::error::Error for ContractError {}

#[derive(Clone, Debug, Default)]
pub struct EventLedger {
    events: BTreeMap<EventAddress, EventRecord>,
    journal: Vec<TransitionRecord>,
    committed_output_ids: BTreeSet<String>,
    budgets: BudgetTracker,
}

impl EventLedger {
    pub fn reserve_event(
        &mut self,
        address: EventAddress,
        grant: &CapabilityGrant,
        draw_capacity: u64,
        limits: BudgetLimits,
        grant_verifier: &dyn GrantVerifier,
    ) -> Result<(), ContractError> {
        address.validate()?;

        if draw_capacity == 0 {
            return Err(ContractError::ZeroDrawReservation);
        }
        let window_tail = u32::try_from(draw_capacity - 1)
            .map_err(|_| ContractError::DrawWindowOverflow)?;
        address
            .draw_slot
            .checked_add(window_tail)
            .ok_or(ContractError::DrawWindowOverflow)?;

        if self.events.contains_key(&address) {
            return Err(ContractError::DuplicateEvent);
        }

        grant_verifier.verify_grant(grant, &address, draw_capacity)?;

        // Reserve budget before creating the event. BudgetTracker validates
        // all dimensions before changing any counter.
        self.budgets
            .reserve(grant, &address, draw_capacity, limits)?;

        let record = EventRecord {
            address: address.clone(),
            state: EventState::Authorized,
            reserved_draws: draw_capacity,
            candidate_digest: None,
            receipt: None,
            output_id: None,
            output_digest: None,
            rejection_code: None,
        };
        self.events.insert(address.clone(), record);
        self.journal.push(TransitionRecord {
            address,
            from: None,
            to: EventState::Authorized,
        });
        Ok(())
    }

    pub fn mark_derived(&mut self, address: &EventAddress) -> Result<(), ContractError> {
        self.transition(address, EventState::Derived)
    }

    pub fn propose(
        &mut self,
        address: &EventAddress,
        candidate_digest: Digest,
    ) -> Result<(), ContractError> {
        let record = self.event_mut(address)?;
        if record.state != EventState::Derived {
            return Err(ContractError::InvalidTransition);
        }
        record.candidate_digest = Some(candidate_digest);
        self.transition(address, EventState::Proposed)
    }

    pub fn verify_proposal(
        &mut self,
        address: &EventAddress,
        receipt: ReceiptEvidence,
        verifier: &dyn ReceiptVerifier,
    ) -> Result<(), ContractError> {
        let record = self.event(address)?;
        if record.state != EventState::Proposed {
            return Err(ContractError::InvalidTransition);
        }
        let candidate_digest = record
            .candidate_digest
            .as_ref()
            .ok_or(ContractError::InvalidTransition)?;

        if !verifier.verify_receipt(address, candidate_digest, &receipt) {
            return Err(ContractError::ReceiptRejected);
        }

        self.event_mut(address)?.receipt = Some(receipt);
        self.transition(address, EventState::Verified)
    }

    pub fn commit_output(
        &mut self,
        address: &EventAddress,
        output_id: String,
        output_digest: Digest,
        verifier: &dyn OutputReleaseVerifier,
    ) -> Result<(), ContractError> {
        if output_id.trim().is_empty() {
            return Err(ContractError::EmptyOutputId);
        }
        if self.committed_output_ids.contains(&output_id) {
            return Err(ContractError::DuplicateOutput);
        }

        let record = self.event(address)?;
        if record.state != EventState::Verified {
            return Err(ContractError::InvalidTransition);
        }
        let receipt = record
            .receipt
            .as_ref()
            .ok_or(ContractError::InvalidTransition)?;
        if record.candidate_digest != Some(output_digest) {
            return Err(ContractError::OutputRejected);
        }
        if !verifier.verify_output(address, receipt, &output_id, &output_digest) {
            return Err(ContractError::OutputRejected);
        }

        let record = self.event_mut(address)?;
        record.output_id = Some(output_id.clone());
        record.output_digest = Some(output_digest);
        self.committed_output_ids.insert(output_id);
        self.transition(address, EventState::Committed)
    }

    pub fn reject(
        &mut self,
        address: &EventAddress,
        rejection_code: String,
    ) -> Result<(), ContractError> {
        if rejection_code.trim().is_empty() {
            return Err(ContractError::InvalidTransition);
        }
        let record = self.event_mut(address)?;
        if matches!(record.state, EventState::Committed | EventState::Rejected) {
            return Err(ContractError::InvalidTransition);
        }
        record.rejection_code = Some(rejection_code);
        self.transition(address, EventState::Rejected)
    }

    pub fn event(&self, address: &EventAddress) -> Result<&EventRecord, ContractError> {
        self.events.get(address).ok_or(ContractError::EventNotFound)
    }

    pub fn journal(&self) -> &[TransitionRecord] {
        &self.journal
    }

    pub fn event_count(&self) -> usize {
        self.events.len()
    }

    pub fn verify_journal_projection(&self) -> Result<(), ContractError> {
        let mut projected = BTreeMap::<EventAddress, EventState>::new();
        let mut output_ids = BTreeSet::<String>::new();

        for transition in &self.journal {
            let current = projected.get(&transition.address).copied();
            if current != transition.from || !legal_transition(current, transition.to) {
                return Err(ContractError::JournalProjectionMismatch);
            }
            projected.insert(transition.address.clone(), transition.to);
        }

        for record in self.events.values() {
            if projected.get(&record.address) != Some(&record.state) {
                return Err(ContractError::JournalProjectionMismatch);
            }
            if record.state == EventState::Committed {
                let output_id = record
                    .output_id
                    .as_ref()
                    .ok_or(ContractError::JournalProjectionMismatch)?;
                if !output_ids.insert(output_id.clone()) {
                    return Err(ContractError::JournalProjectionMismatch);
                }
            }
        }

        if projected.len() != self.events.len() || output_ids != self.committed_output_ids {
            return Err(ContractError::JournalProjectionMismatch);
        }

        Ok(())
    }

    fn event_mut(&mut self, address: &EventAddress) -> Result<&mut EventRecord, ContractError> {
        self.events
            .get_mut(address)
            .ok_or(ContractError::EventNotFound)
    }

    fn transition(
        &mut self,
        address: &EventAddress,
        next: EventState,
    ) -> Result<(), ContractError> {
        let current = self.event(address)?.state;
        if !legal_transition(Some(current), next) {
            return Err(ContractError::InvalidTransition);
        }

        self.journal.push(TransitionRecord {
            address: address.clone(),
            from: Some(current),
            to: next,
        });
        self.event_mut(address)?.state = next;
        Ok(())
    }
}

fn legal_transition(from: Option<EventState>, to: EventState) -> bool {
    matches!(
        (from, to),
        (None, EventState::Authorized)
            | (Some(EventState::Authorized), EventState::Derived)
            | (Some(EventState::Derived), EventState::Proposed)
            | (Some(EventState::Proposed), EventState::Verified)
            | (Some(EventState::Verified), EventState::Committed)
            | (Some(EventState::Authorized), EventState::Rejected)
            | (Some(EventState::Derived), EventState::Rejected)
            | (Some(EventState::Proposed), EventState::Rejected)
            | (Some(EventState::Verified), EventState::Rejected)
    )
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct CounterObservation {
    pub process_epoch: u64,
    pub generated_draws: u64,
    pub committed_draws: u64,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum DrawMapping {
    Unqualified,
    OneToOneCommittedToken {
        profile_id: String,
        profile_digest: Digest,
    },
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct CounterDelta {
    pub generated_draws: u64,
    pub committed_draws: u64,
    pub token_mapping_qualified: bool,
}

pub fn compare_counter_observations(
    previous: CounterObservation,
    current: CounterObservation,
    committed_tokens: u64,
    mapping: &DrawMapping,
) -> Result<CounterDelta, ContractError> {
    if previous.process_epoch != current.process_epoch {
        return Err(ContractError::CounterEpochMismatch);
    }
    if current.generated_draws < previous.generated_draws
        || current.committed_draws < previous.committed_draws
    {
        return Err(ContractError::CounterRegression);
    }
    if current.committed_draws > current.generated_draws
        || previous.committed_draws > previous.generated_draws
    {
        return Err(ContractError::CommittedExceedsGenerated);
    }

    let generated_delta = current.generated_draws - previous.generated_draws;
    let committed_delta = current.committed_draws - previous.committed_draws;
    let token_mapping_qualified = match mapping {
        DrawMapping::Unqualified => false,
        DrawMapping::OneToOneCommittedToken {
            profile_id,
            profile_digest: _,
        } => {
            if profile_id.trim().is_empty() || committed_delta != committed_tokens {
                return Err(ContractError::CounterMappingMismatch);
            }
            true
        }
    };

    Ok(CounterDelta {
        generated_draws: generated_delta,
        committed_draws: committed_delta,
        token_mapping_qualified,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const DIGEST: Digest = [7; 32];

    fn address() -> EventAddress {
        EventAddress {
            tenant_id: "tenant-a".to_owned(),
            request_id: "request-a".to_owned(),
            generation_id: "generation-a".to_owned(),
            policy_digest: DIGEST,
            process_epoch: 3,
            logical_step: 10,
            operation: Operation::TargetSample,
            purpose: Purpose::TargetSelection,
            draw_slot: 0,
        }
    }

    fn grant() -> CapabilityGrant {
        CapabilityGrant {
            grant_id: "grant-a".to_owned(),
            tenant_id: "tenant-a".to_owned(),
            principal_id: "principal-a".to_owned(),
            request_id: "request-a".to_owned(),
            generation_id: "generation-a".to_owned(),
            policy_digest: DIGEST,
            process_epoch: 3,
            first_logical_step: 0,
            last_logical_step: 100,
            allowed_operations: BTreeSet::from([(
                Operation::TargetSample,
                Purpose::TargetSelection,
            )]),
            max_events: 8,
            max_draws: 32,
        }
    }

    fn limits() -> BudgetLimits {
        BudgetLimits {
            per_principal_events: 8,
            per_principal_draws: 32,
            per_generation_events: 8,
            per_generation_draws: 32,
        }
    }

    struct AcceptReceipt;
    impl ReceiptVerifier for AcceptReceipt {
        fn verify_receipt(
            &self,
            _address: &EventAddress,
            _candidate_digest: &Digest,
            receipt: &ReceiptEvidence,
        ) -> bool {
            receipt.receipt_id == "receipt-a" && !receipt.detached_signature.is_empty()
        }
    }

    struct AcceptOutput;
    impl OutputReleaseVerifier for AcceptOutput {
        fn verify_output(
            &self,
            _address: &EventAddress,
            receipt: &ReceiptEvidence,
            output_id: &str,
            _output_digest: &Digest,
        ) -> bool {
            receipt.receipt_id == "receipt-a" && output_id == "output-a"
        }
    }

    fn verified_ledger() -> (EventLedger, EventAddress) {
        let address = address();
        let mut ledger = EventLedger::default();
        ledger
            .reserve_event(
                address.clone(),
                &grant(),
                2,
                limits(),
                &StructuralGrantVerifier,
            )
            .expect("reservation should pass");
        ledger.mark_derived(&address).expect("derive");
        ledger.propose(&address, DIGEST).expect("proposal");
        ledger
            .verify_proposal(
                &address,
                ReceiptEvidence {
                    receipt_id: "receipt-a".to_owned(),
                    payload_digest: DIGEST,
                    detached_signature: vec![1; 64],
                },
                &AcceptReceipt,
            )
            .expect("receipt should verify");
        (ledger, address)
    }

    struct ApproveCoupling;
    impl CouplingPlanAuthority for ApproveCoupling {
        fn is_preapproved(&self, plan: &CouplingPlanRef) -> bool {
            plan.plan_id == "plan-a" && plan.plan_digest == DIGEST
        }
    }

    #[test]
    fn accepts_valid_event_address() {
        assert!(address().validate().is_ok());
    }

    #[test]
    fn rejects_invalid_operation_purpose_pair() {
        let mut value = address();
        value.purpose = Purpose::AcceptanceDecision;
        assert_eq!(
            value.validate(),
            Err(ContractError::OperationPurposeMismatch)
        );
    }

    #[test]
    fn rejects_wrong_grant_scope() {
        let mut value = address();
        value.request_id = "other-request".to_owned();
        assert_eq!(
            StructuralGrantVerifier.verify_grant(&grant(), &value, 1),
            Err(ContractError::GrantScopeMismatch)
        );
    }

    #[test]
    fn rejects_ungranted_operation() {
        let mut value = address();
        value.operation = Operation::DraftProposal;
        value.purpose = Purpose::DraftProposal;
        assert_eq!(
            StructuralGrantVerifier.verify_grant(&grant(), &value, 1),
            Err(ContractError::OperationNotGranted)
        );
    }

    #[test]
    fn enforces_principal_and_generation_draw_budgets() {
        let mut tracker = BudgetTracker::default();
        let mut authority = grant();
        authority.max_events = 4;
        authority.max_draws = 20;
        let bounded = BudgetLimits {
            per_principal_events: 4,
            per_principal_draws: 5,
            per_generation_events: 4,
            per_generation_draws: 20,
        };
        tracker
            .reserve(&authority, &address(), 2, bounded)
            .expect("first reservation");
        tracker
            .reserve(&authority, &address(), 3, bounded)
            .expect("second reservation");
        assert_eq!(
            tracker.reserve(&authority, &address(), 1, bounded),
            Err(ContractError::PrincipalBudgetExceeded)
        );
    }

    #[test]
    fn rejects_duplicate_event_reservation() {
        let mut ledger = EventLedger::default();
        let value = address();
        ledger
            .reserve_event(
                value.clone(),
                &grant(),
                1,
                limits(),
                &StructuralGrantVerifier,
            )
            .expect("first reservation");
        assert_eq!(
            ledger.reserve_event(
                value,
                &grant(),
                1,
                limits(),
                &StructuralGrantVerifier
            ),
            Err(ContractError::DuplicateEvent)
        );
    }

    #[test]
    fn rejects_draw_window_overflow() {
        let mut ledger = EventLedger::default();
        let mut value = address();
        value.draw_slot = u32::MAX;
        assert_eq!(
            ledger.reserve_event(
                value,
                &grant(),
                2,
                limits(),
                &StructuralGrantVerifier
            ),
            Err(ContractError::DrawWindowOverflow)
        );
    }

    #[test]
    fn rejects_unapproved_coupling_plan_reference() {
        let plan = CouplingPlanRef {
            plan_id: "caller-invented".to_owned(),
            plan_digest: DIGEST,
        };
        assert_eq!(
            validate_coupling_plan(&plan, &ApproveCoupling),
            Err(ContractError::CouplingPlanNotApproved)
        );
    }

    #[test]
    fn accepts_exact_preapproved_coupling_plan_reference() {
        let plan = CouplingPlanRef {
            plan_id: "plan-a".to_owned(),
            plan_digest: DIGEST,
        };
        assert!(validate_coupling_plan(&plan, &ApproveCoupling).is_ok());
    }

    #[test]
    fn commits_only_after_receipt_and_output_verification() {
        let (mut ledger, value) = verified_ledger();
        ledger
            .commit_output(&value, "output-a".to_owned(), DIGEST, &AcceptOutput)
            .expect("output should verify");
        assert_eq!(
            ledger.event(&value).expect("event").state,
            EventState::Committed
        );
        assert!(ledger.verify_journal_projection().is_ok());
    }

    #[test]
    fn rejects_output_commitment_before_receipt_verification() {
        let mut ledger = EventLedger::default();
        let value = address();
        ledger
            .reserve_event(
                value.clone(),
                &grant(),
                1,
                limits(),
                &StructuralGrantVerifier,
            )
            .expect("reservation");
        ledger.mark_derived(&value).expect("derive");
        ledger.propose(&value, DIGEST).expect("proposal");

        assert_eq!(
            ledger.commit_output(&value, "output-a".to_owned(), DIGEST, &AcceptOutput),
            Err(ContractError::InvalidTransition)
        );
        assert_eq!(
            ledger.event(&value).expect("event").state,
            EventState::Proposed
        );
        assert!(ledger.verify_journal_projection().is_ok());
    }

    #[test]
    fn enforces_generation_budget_independently_of_principal_budget() {
        let mut tracker = BudgetTracker::default();
        let authority = grant();
        let bounded = BudgetLimits {
            per_principal_events: 8,
            per_principal_draws: 32,
            per_generation_events: 8,
            per_generation_draws: 3,
        };

        tracker
            .reserve(&authority, &address(), 2, bounded)
            .expect("first generation reservation");
        assert_eq!(
            tracker.reserve(&authority, &address(), 2, bounded),
            Err(ContractError::GenerationBudgetExceeded)
        );
        assert_eq!(
            tracker.principal_usage("principal-a"),
            BudgetUsage {
                events: 1,
                draws: 2,
            }
        );
    }

    #[test]
    fn rejects_output_digest_mismatch() {
        let (mut ledger, value) = verified_ledger();
        assert_eq!(
            ledger.commit_output(&value, "output-a".to_owned(), [8; 32], &AcceptOutput),
            Err(ContractError::OutputRejected)
        );
    }

    #[test]
    fn prevents_duplicate_output_commitment() {
        let (mut ledger, value) = verified_ledger();
        ledger
            .commit_output(&value, "output-a".to_owned(), DIGEST, &AcceptOutput)
            .expect("first output");
        assert_eq!(
            ledger.commit_output(&value, "output-a".to_owned(), DIGEST, &AcceptOutput),
            Err(ContractError::DuplicateOutput)
        );
    }

    #[test]
    fn rejects_invalid_lifecycle_transition() {
        let mut ledger = EventLedger::default();
        assert_eq!(
            ledger.mark_derived(&address()),
            Err(ContractError::EventNotFound)
        );
    }

    #[test]
    fn rejects_counter_regression() {
        let previous = CounterObservation {
            process_epoch: 1,
            generated_draws: 10,
            committed_draws: 8,
        };
        let current = CounterObservation {
            process_epoch: 1,
            generated_draws: 9,
            committed_draws: 9,
        };
        assert_eq!(
            compare_counter_observations(
                previous,
                current,
                1,
                &DrawMapping::Unqualified
            ),
            Err(ContractError::CounterRegression)
        );
    }

    #[test]
    fn rejects_counter_epoch_mismatch() {
        let previous = CounterObservation {
            process_epoch: 1,
            generated_draws: 10,
            committed_draws: 8,
        };
        let current = CounterObservation {
            process_epoch: 2,
            generated_draws: 0,
            committed_draws: 0,
        };
        assert_eq!(
            compare_counter_observations(
                previous,
                current,
                0,
                &DrawMapping::Unqualified
            ),
            Err(ContractError::CounterEpochMismatch)
        );
    }

    #[test]
    fn does_not_assume_one_draw_per_token_without_qualified_mapping() {
        let previous = CounterObservation {
            process_epoch: 1,
            generated_draws: 10,
            committed_draws: 8,
        };
        let current = CounterObservation {
            process_epoch: 1,
            generated_draws: 14,
            committed_draws: 9,
        };
        let delta = compare_counter_observations(
            previous,
            current,
            100,
            &DrawMapping::Unqualified,
        )
        .expect("unqualified mapping should not assert token correspondence");
        assert_eq!(delta.generated_draws, 4);
        assert_eq!(delta.committed_draws, 1);
        assert!(!delta.token_mapping_qualified);
    }

    #[test]
    fn enforces_declared_one_to_one_counter_mapping() {
        let previous = CounterObservation {
            process_epoch: 1,
            generated_draws: 10,
            committed_draws: 8,
        };
        let current = CounterObservation {
            process_epoch: 1,
            generated_draws: 14,
            committed_draws: 9,
        };
        let mapping = DrawMapping::OneToOneCommittedToken {
            profile_id: "adapter-profile-a".to_owned(),
            profile_digest: DIGEST,
        };
        assert_eq!(
            compare_counter_observations(previous, current, 2, &mapping),
            Err(ContractError::CounterMappingMismatch)
        );
        assert!(
            compare_counter_observations(previous, current, 1, &mapping)
                .expect("mapping should match")
                .token_mapping_qualified
        );
    }

    #[test]
    fn rejection_is_terminal_and_projection_is_consistent() {
        let mut ledger = EventLedger::default();
        let value = address();
        ledger
            .reserve_event(
                value.clone(),
                &grant(),
                1,
                limits(),
                &StructuralGrantVerifier,
            )
            .expect("reservation");
        ledger
            .reject(&value, "sampler_fault".to_owned())
            .expect("rejection");
        assert_eq!(
            ledger.reject(&value, "again".to_owned()),
            Err(ContractError::InvalidTransition)
        );
        assert!(ledger.verify_journal_projection().is_ok());
    }
}
