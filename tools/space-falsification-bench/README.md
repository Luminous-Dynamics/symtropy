# space-falsification-bench

Rust evaluator for a candidate's advisory-only next-observation proposal.

The candidate file and evaluator key are separate inputs. Candidate-visible proposals bind capability, operating scope, timing, energy, observation-model digest, dependency lineage, outcome vocabulary, and explicit no-actuation semantics. The evaluator key contains hidden hypothesis IDs, downstream dispositions, authoritative current/proposal dependency lineage, and per-proposal counterfactual outcomes. The evaluator rejects candidate dependency declarations that disagree with this hidden truth and does not trust candidate assertions of independence.

The evaluator independently recomputes:
- proposal eligibility under capability, operating-scope, deadline and energy constraints;
- material hypothesis-pair discrimination, where a pair is material only when its downstream dispositions differ;
- irrelevant splitting among hypotheses with the same downstream disposition;
- best eligible oracle proposal and candidate regret;
- validity of each explicit no-observation disposition.

Run:

    cargo fmt --manifest-path tools/space-falsification-bench/Cargo.toml -- --check
    cargo test --manifest-path tools/space-falsification-bench/Cargo.toml
    cargo clippy --manifest-path tools/space-falsification-bench/Cargo.toml --all-targets -- -D warnings
    cargo run --quiet --manifest-path tools/space-falsification-bench/Cargo.toml -- research/spacecraft/falsification-candidate-known-answer-v0.1.json research/spacecraft/falsification-evaluator-key-known-answer-v0.1.json

The fixture uses synthetic hidden outcomes, not flight data. No sensor driver or actuator interface is present. A correct benchmark score does not qualify a pose or authorize a spacecraft maneuver.
