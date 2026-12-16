// Copyright (C) 2024-2026 Tristan Stoltz / Luminous Dynamics
// SPDX-License-Identifier: Apache-2.0 OR MIT
use siilc_reference::{
    AlgorithmProfile, AuthorityBroker, CounterSnapshot, DistributionClaim, DrawRecord,
    DrawSource, DrawSourceError, EventAddress, EventLedger, EventScope, Identifier,
    LifecycleState, Operation, OutputReleaseGate, Purpose, QuotaPolicy, ReceiptVerifier,
    SamplingAlgorithm,
};

struct FixtureSource;

impl DrawSource for FixtureSource {
    fn draw(&mut self, _address: &EventAddress) -> Result<DrawRecord, DrawSourceError> {
        Ok(DrawRecord {
            word: 42,
            counters: CounterSnapshot {
                process_epoch: 1,
                generated_draws: 1,
                committed_draws: 0,
            },
        })
    }
}

struct FixtureVerifier;

impl ReceiptVerifier for FixtureVerifier {
    fn verify(
        &self,
        _address: &EventAddress,
        _output_id: &Identifier,
        payload: &[u8],
        receipt: &[u8],
    ) -> bool {
        payload == receipt
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let scope = EventScope::new(
        Identifier::new("tenant-demo")?,
        Identifier::new("principal-demo")?,
        Identifier::new("request-demo")?,
        Identifier::new("generation-demo")?,
        [7; 32],
    );
    let address = EventAddress::new(
        scope.clone(),
        0,
        Operation::NativeSampling,
        Purpose::MainToken,
        0,
    )?;

    let mut broker = AuthorityBroker::new(
        QuotaPolicy {
            max_principal_events: 4,
            max_principal_draws: 4,
            max_generation_events: 2,
            max_generation_draws: 2,
        },
        1,
    );
    let mut permit = broker.authorize(scope, 1, 1)?;
    let mut authorized = permit.reserve_event(address.clone())?;
    let draw = permit.draw(&mut authorized, &mut FixtureSource)?;

    let mut ledger = EventLedger::default();
    ledger.reserve(address.clone())?;
    ledger.mark_derived(&address)?;
    ledger.propose(&address)?;
    ledger.verify(&address)?;
    ledger.commit(&address, Identifier::new("output-demo")?)?;

    let payload = b"reference-only token";
    let mut release_gate = OutputReleaseGate::default();
    let released = release_gate.release(
        &ledger,
        &address,
        &Identifier::new("output-demo")?,
        payload,
        payload,
        &FixtureVerifier,
    )?;

    let algorithm = AlgorithmProfile {
        algorithm: SamplingAlgorithm::StandardRejection,
        claim: DistributionClaim::ExactTargetMarginal,
    };
    algorithm.validate()?;
    assert_eq!(ledger.state(&address), Some(LifecycleState::Committed));
    assert_eq!(draw.word, 42);
    assert_eq!(released, payload);

    println!(
        "{{\"suite\":\"siilc-reference-smoke\",\"status\":\"passed\",\"checks\":5,\"scope\":\"synthetic-reference-only\"}}"
    );
    Ok(())
}
