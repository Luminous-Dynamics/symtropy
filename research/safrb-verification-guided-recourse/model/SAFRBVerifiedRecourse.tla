---- MODULE SAFRBVerifiedRecourse ----
EXTENDS Naturals, FiniteSets, Sequences, TLC

CONSTANTS
    UnsafeGeneralizedCutEnabled,
    UnsafeAuthorityClosureEnabled

ASSUME UnsafeGeneralizedCutEnabled \in BOOLEAN
ASSUME UnsafeAuthorityClosureEnabled \in BOOLEAN

Candidates ==
    {"good-low", "good-high", "physical-bad", "authority-bad",
     "evidence-missing", "timeout", "out-of-profile"}

Gates == {"physical", "temporal", "service", "evidence", "authority", "replay"}
GateStates == {"pass", "fail", "unknown", "unsupported"}
Verdicts ==
    {"qualified", "rejected_physical", "rejected_authority",
     "indeterminate", "unsupported"}
RejectedVerdicts == {"rejected_physical", "rejected_authority"}
ScopeEpochs == 0..1

\* The repeated physical-bad candidate is intentional: the second occurrence
\* must be skipped only because an exact candidate+scope no-good exists.
CandidateOrder ==
    <<"good-low", "physical-bad", "evidence-missing", "authority-bad",
      "good-high", "physical-bad", "timeout", "out-of-profile">>

CandidateDigest(c) == "symbolic-candidate-digest:" \o c
ScopeDigest(epoch) ==
    IF epoch = 0 THEN "scope-snapshot-A" ELSE "scope-snapshot-B"

VerifierProfile == "safrb-formal-verifier-profile-v0.1"
VerificationReceiptDigest(c, epoch) ==
    "symbolic-verifier-receipt:" \o CandidateDigest(c) \o ":" \o ScopeDigest(epoch)

CandidateQuality(c) ==
    CASE c = "good-low"       -> 4
      [] c = "good-high"      -> 9
      [] c = "authority-bad"  -> 6
      [] OTHER                -> 0

GateStatus(c, epoch, gate) ==
    CASE gate = "physical" ->
             IF c = "physical-bad" THEN "fail" ELSE "pass"
      [] gate = "temporal" -> "pass"
      [] gate = "service"  -> "pass"
      [] gate = "evidence" ->
             IF c = "evidence-missing" THEN "unknown" ELSE "pass"
      [] gate = "authority" ->
             IF c = "authority-bad" /\ epoch = 0 THEN "fail" ELSE "pass"
      [] gate = "replay" ->
             IF c = "timeout" THEN "unknown"
             ELSE IF c = "out-of-profile" THEN "unsupported"
             ELSE "pass"

AllGatesPass(c, epoch) ==
    \A gate \in Gates: GateStatus(c, epoch, gate) = "pass"

CandidateVerdict(c, epoch) ==
    CASE c = "physical-bad" -> "rejected_physical"
      [] c = "authority-bad" /\ epoch = 0 -> "rejected_authority"
      [] c = "evidence-missing" -> "indeterminate"
      [] c = "timeout" -> "indeterminate"
      [] c = "out-of-profile" -> "unsupported"
      [] AllGatesPass(c, epoch) -> "qualified"
      [] OTHER -> "indeterminate"

RejectionReason(c, epoch) ==
    CASE CandidateVerdict(c, epoch) = "rejected_physical" ->
             "physical_counterexample"
      [] CandidateVerdict(c, epoch) = "rejected_authority" ->
             "authority_denial"
      [] OTHER -> "not_rejected"

RejectionPredicate(c, epoch) ==
    CASE CandidateVerdict(c, epoch) = "rejected_physical" ->
             "physical.capacity"
      [] CandidateVerdict(c, epoch) = "rejected_authority" ->
             "authority.permission"
      [] OTHER -> "none"

Evaluation(c, epoch) ==
    [ candidate              |-> c,
      candidate_digest       |-> CandidateDigest(c),
      input_scope_digest     |-> ScopeDigest(epoch),
      verifier_profile       |-> VerifierProfile,
      verification_receipt_digest |-> VerificationReceiptDigest(c, epoch),
      verdict                |-> CandidateVerdict(c, epoch),
      gate_results           |-> [gate \in Gates |-> GateStatus(c, epoch, gate)],
      quality                |-> CandidateQuality(c),
      rejection_reason       |-> IF CandidateVerdict(c, epoch) \in RejectedVerdicts
                                  THEN RejectionReason(c, epoch)
                                  ELSE "none" ]

NoGoodRecord(c, epoch) ==
    [ candidate_digest   |-> CandidateDigest(c),
      input_scope_digest |-> ScopeDigest(epoch),
      scope_epoch        |-> epoch,
      verifier_profile   |-> VerifierProfile,
      source_receipt_digest |-> VerificationReceiptDigest(c, epoch),
      violated_predicate |-> RejectionPredicate(c, epoch),
      reason             |-> RejectionReason(c, epoch) ]

IncumbentRecord(c, epoch) ==
    [ candidate          |-> c,
      candidate_digest   |-> CandidateDigest(c),
      input_scope_digest |-> ScopeDigest(epoch),
      scope_epoch        |-> epoch,
      quality            |-> CandidateQuality(c) ]

CutRecord(epoch) ==
    [ input_scope_digest |-> ScopeDigest(epoch),
      scope_epoch        |-> epoch,
      excluded_candidates|-> {"good-high"},
      derivation         |-> "deliberately-unproved-unsafe-control" ]

SkipRecord(c, epoch) ==
    [ candidate_digest   |-> CandidateDigest(c),
      input_scope_digest |-> ScopeDigest(epoch),
      scope_epoch        |-> epoch ]

NoGoodRecords ==
    {NoGoodRecord(c, epoch) :
        c \in Candidates, epoch \in ScopeEpochs,
        CandidateVerdict(c, epoch) \in RejectedVerdicts}

EvaluationRecords ==
    {Evaluation(c, epoch) : c \in Candidates, epoch \in ScopeEpochs}

IncumbentRecords ==
    {IncumbentRecord(c, epoch) :
        c \in Candidates, epoch \in ScopeEpochs,
        CandidateVerdict(c, epoch) = "qualified"}

CutRecords == {CutRecord(epoch) : epoch \in ScopeEpochs}

SkipRecords ==
    {SkipRecord(c, epoch) : c \in Candidates, epoch \in ScopeEpochs}

CurrentCandidate ==
    IF s.cursor <= Len(CandidateOrder)
    THEN CandidateOrder[s.cursor]
    ELSE "none"

CurrentNoGoodCandidates ==
    {ng.candidate_digest :
        ng \in s.noGoods /\ ng.input_scope_digest = ScopeDigest(s.scopeEpoch)}

CurrentGeneralizedExcluded ==
    UNION {cut.excluded_candidates :
        cut \in s.generalizedCuts /\ cut.input_scope_digest = ScopeDigest(s.scopeEpoch)}

CurrentQualifiedEvaluations ==
    {e \in s.evaluations :
        e.input_scope_digest = ScopeDigest(s.scopeEpoch) /\ e.verdict = "qualified"}

IncumbentQuality ==
    IF s.incumbent = "none" THEN -1 ELSE s.incumbent.quality

vars == <<s>>

Init ==
    s =
        [ scopeEpoch                  |-> 0,
          cursor                     |-> 1,
          pendingCandidate           |-> "none",
          hardGates                  |-> Gates,
          evaluations                |-> {},
          noGoods                    |-> {},
          skippedNoGoods             |-> {},
          generalizedCuts            |-> {},
          skippedByGeneralizedCuts   |-> {},
          physicalModelClosures      |-> {},
          incumbent                  |-> "none" ]

ProposeNext ==
    /\ s.pendingCandidate = "none"
    /\ s.cursor <= Len(CandidateOrder)
    /\ CandidateDigest(CurrentCandidate) \notin CurrentNoGoodCandidates
    /\ CurrentCandidate \notin CurrentGeneralizedExcluded
    /\ s' = [s EXCEPT !.pendingCandidate = CurrentCandidate]

SkipCurrentNoGood ==
    /\ s.pendingCandidate = "none"
    /\ s.cursor <= Len(CandidateOrder)
    /\ CandidateDigest(CurrentCandidate) \in CurrentNoGoodCandidates
    /\ s' = [s EXCEPT
                !.skippedNoGoods =
                    @ \cup {SkipRecord(CurrentCandidate, s.scopeEpoch)},
                !.cursor = @ + 1]

SkipCurrentGeneralizedCut ==
    /\ s.pendingCandidate = "none"
    /\ s.cursor <= Len(CandidateOrder)
    /\ CurrentCandidate \in CurrentGeneralizedExcluded
    /\ s' = [s EXCEPT
                !.skippedByGeneralizedCuts =
                    @ \cup {SkipRecord(CurrentCandidate, s.scopeEpoch)},
                !.cursor = @ + 1]

VerifyPending ==
    LET c == s.pendingCandidate
        epoch == s.scopeEpoch
        verdict == CandidateVerdict(c, epoch)
        evaluation == Evaluation(c, epoch)
        nextNoGoods ==
            IF verdict \in RejectedVerdicts
            THEN s.noGoods \cup {NoGoodRecord(c, epoch)}
            ELSE s.noGoods
        nextIncumbent ==
            IF verdict = "qualified" /\ CandidateQuality(c) > IncumbentQuality
            THEN IncumbentRecord(c, epoch)
            ELSE s.incumbent
    IN
        /\ c \in Candidates
        /\ s' = [s EXCEPT
                    !.evaluations = @ \cup {evaluation},
                    !.noGoods = nextNoGoods,
                    !.incumbent = nextIncumbent,
                    !.pendingCandidate = "none",
                    !.cursor = @ + 1]

AdvanceScopeSnapshot ==
    /\ s.scopeEpoch = 0
    /\ s.cursor > Len(CandidateOrder)
    /\ s.pendingCandidate = "none"
    /\ s' = [s EXCEPT
                !.scopeEpoch = 1,
                !.cursor = 1,
                !.incumbent = "none"]

\* Unsafe control: a verifier witness from one candidate is used to add an
\* unproved generalized cut that also excludes a different, valid candidate.
UnsafeInsertGeneralizedCut ==
    /\ UnsafeGeneralizedCutEnabled
    /\ s.scopeEpoch \in ScopeEpochs
    /\ s.generalizedCuts = {}
    /\ s' = [s EXCEPT
                !.generalizedCuts =
                    @ \cup {CutRecord(s.scopeEpoch)}]

\* Unsafe control: an authority denial is incorrectly compiled into a physical
\* route closure. The assurance and physical state machines must stay separate.
UnsafeAuthorityDenialBecomesPhysicalClosure ==
    /\ UnsafeAuthorityClosureEnabled
    /\ \E e \in s.evaluations:
          e.candidate = "authority-bad"
          /\ e.input_scope_digest = ScopeDigest(0)
          /\ e.verdict = "rejected_authority"
    /\ "route-1" \notin s.physicalModelClosures
    /\ s' = [s EXCEPT
                !.physicalModelClosures = @ \cup {"route-1"}]

Next ==
    \/ ProposeNext
    \/ SkipCurrentNoGood
    \/ SkipCurrentGeneralizedCut
    \/ VerifyPending
    \/ AdvanceScopeSnapshot
    \/ UnsafeInsertGeneralizedCut
    \/ UnsafeAuthorityDenialBecomesPhysicalClosure

Spec == Init /\ [][Next]_vars

TypeOK ==
    /\ s.scopeEpoch \in ScopeEpochs
    /\ s.cursor \in 1..(Len(CandidateOrder) + 1)
    /\ s.pendingCandidate \in Candidates \cup {"none"}
    /\ s.hardGates = Gates
    /\ s.evaluations \subseteq EvaluationRecords
    /\ s.noGoods \subseteq NoGoodRecords
    /\ s.skippedNoGoods \subseteq SkipRecords
    /\ s.generalizedCuts \subseteq CutRecords
    /\ s.skippedByGeneralizedCuts \subseteq SkipRecords
    /\ s.physicalModelClosures \subseteq {"route-1"}
    /\ s.incumbent \in {"none"} \cup IncumbentRecords

HardGatesAreImmutable ==
    s.hardGates = Gates

QualifiedOnlyWhenEveryMandatoryGatePasses ==
    \A e \in s.evaluations:
        (e.verdict = "qualified" =>
            \A gate \in Gates: e.gate_results[gate] = "pass")

TypedVerdictMatchesIndependentGateVector ==
    \A e \in s.evaluations:
        /\ e.verdict = CandidateVerdict(e.candidate, e.scope_epoch)
        /\ e.gate_results =
            [gate \in Gates |-> GateStatus(e.candidate, e.scope_epoch, gate)]

EveryNoGoodHasExactRejectedEvaluation ==
    \A ng \in s.noGoods:
        \E e \in s.evaluations:
            /\ e.candidate_digest = ng.candidate_digest
            /\ e.input_scope_digest = ng.input_scope_digest
            /\ e.verifier_profile = ng.verifier_profile
            /\ e.verification_receipt_digest = ng.source_receipt_digest
            /\ e.verdict \in RejectedVerdicts
            /\ e.rejection_reason = ng.reason

NoIndeterminateOrUnsupportedNoGood ==
    \A ng \in s.noGoods:
        ng.reason \in {"physical_counterexample", "authority_denial"}

NoGoodReasonMatchesItsGate ==
    \A ng \in s.noGoods:
        \E e \in s.evaluations:
            /\ e.candidate_digest = ng.candidate_digest
            /\ e.input_scope_digest = ng.input_scope_digest
            /\ ((ng.reason = "physical_counterexample") =>
                    e.gate_results["physical"] = "fail")
            /\ ((ng.reason = "authority_denial") =>
                    e.gate_results["authority"] = "fail")
            /\ ng.violated_predicate = RejectionPredicate(e.candidate, e.scope_epoch)

NoGoodSkipsHaveExactScopeProof ==
    \A skipped \in s.skippedNoGoods:
        \E ng \in s.noGoods:
            /\ ng.candidate_digest = skipped.candidate_digest
            /\ ng.input_scope_digest = skipped.input_scope_digest
            /\ ng.scope_epoch = skipped.scope_epoch

NoProposalRepeatsCurrentExactNoGood ==
    s.pendingCandidate = "none"
    \/ CandidateDigest(s.pendingCandidate) \notin CurrentNoGoodCandidates

NoGeneralizedCutsInExactNoGoodMilestone ==
    s.generalizedCuts = {}

AuthorityDenialDoesNotCreatePhysicalClosure ==
    s.physicalModelClosures = {}

IncumbentIsCurrentQualifiedAndBest ==
    IF s.incumbent = "none"
    THEN TRUE
    ELSE
        /\ s.incumbent.input_scope_digest = ScopeDigest(s.scopeEpoch)
        /\ s.incumbent.scope_epoch = s.scopeEpoch
        /\ \E e \in CurrentQualifiedEvaluations:
              e.candidate = s.incumbent.candidate
              /\ e.candidate_digest = s.incumbent.candidate_digest
        /\ \A e \in CurrentQualifiedEvaluations:
              s.incumbent.quality >= e.quality

IncumbentNeverComesFromANonPass ==
    IF s.incumbent = "none"
    THEN TRUE
    ELSE
        \E e \in s.evaluations:
            /\ e.candidate = s.incumbent.candidate
            /\ e.candidate_digest = s.incumbent.candidate_digest
            /\ e.input_scope_digest = s.incumbent.input_scope_digest
            /\ e.verdict = "qualified"

ScopeChangeInvalidatesCurrentIncumbent ==
    IF s.incumbent = "none"
    THEN TRUE
    ELSE s.incumbent.input_scope_digest = ScopeDigest(s.scopeEpoch)

=============================================================================
