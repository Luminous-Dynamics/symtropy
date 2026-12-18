from __future__ import annotations

import copy
import importlib.util
import itertools
import sys
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / "tools"))
from build_actor_exposure_frontier import (  # noqa: E402
    ExposureError,
    build_actor_frontier,
    time_disposition,
)


def tw(instant: str, precision: str = "EXACT", latest: str | None = None):
    return {"earliest": instant, "latest": latest if latest is not None else instant, "precision": precision}


def proof(seed: str):
    import hashlib
    return {"evidence_digest": hashlib.sha256(seed.encode()).hexdigest(), "verifier_profile_id": "synthetic-verifier-v1"}


def event(eid: str, kind: str, *, actor="actor-human", source="src-public", version="v-public",
          claims=None, occurred="2026-09-29T10:00:00+02:00", recorded="2026-09-29T10:00:00+02:00",
          occurred_window=None, recorded_window=None, verification="VERIFIED", identity="VERIFIED",
          evidence_class=None, subject_kind="HUMAN", channel="SECURE_EMAIL"):
    classes = {
        "DELIVERY_ACCEPTED": "VERIFIED_TRANSPORT_RECEIPT",
        "INGESTED": "VERIFIED_SYSTEM_INGESTION_RECORD",
        "ACCESSED": "VERIFIED_ACCESS_TELEMETRY",
        "ACKNOWLEDGED": "VERIFIED_ACTOR_ACKNOWLEDGEMENT",
        "ATTESTED_KNOWN": "VERIFIED_ACTOR_ATTESTATION",
        "ACCESS_REVOKED": "VERIFIED_ACCESS_REVOCATION",
    }
    return {
        "event_id": eid,
        "actor_id": actor,
        "source_id": source,
        "source_version_id": version,
        "claim_ids": claims or ["claim-public"],
        "event_kind": kind,
        "channel": channel,
        "occurred_time": occurred_window or tw(occurred),
        "recorded_time": recorded_window or tw(recorded),
        "evidence_class": evidence_class or classes[kind],
        "verification_status": verification,
        "identity_resolution": identity,
        "evidence_proof": proof(eid) if verification == "VERIFIED" else {},
    }


def public_frontier(decision_at="2026-09-29T12:00:00+02:00"):
    return {
        "schema_version": "sa-lifeline-observable-frontier/0.1",
        "bundle_id": "synthetic-knowledge-frontier-v0.1",
        "observable_history_id": "a" * 64,
        "decision_at": decision_at,
        "source_dispositions": [
            {"source_id": "src-public", "source_family_id": "family-public", "source_version_id": "v-public",
             "availability_disposition": "PUBLICLY_AVAILABLE_BY"},
            {"source_id": "src-private", "source_family_id": "family-private", "source_version_id": "v-private",
             "availability_disposition": "NOT_YET_PUBLIC"},
        ],
        "visible_claims": [
            {"claim_id": "claim-public", "source_id": "src-public", "source_version_id": "v-public"}
        ],
        "excluded_claims": [
            {"claim_id": "claim-private", "source_id": "src-private", "reason": "NOT_YET_PUBLIC"}
        ],
    }


def ledger(events=None, actors=None):
    return {
        "schema_version": "sa-lifeline-actor-exposure-ledger/0.1",
        "bundle_id": "synthetic-knowledge-frontier-v0.1",
        "ledger_id": "synthetic-ledger-v0.1",
        "fixture_class": "SYNTHETIC_NOT_REAL_ACTOR_RECEIPT_DATA",
        "actors": actors or [
            {"actor_id": "actor-human", "subject_kind": "HUMAN", "identity_resolution": "VERIFIED"},
            {"actor_id": "actor-system", "subject_kind": "SYSTEM_ENDPOINT", "identity_resolution": "VERIFIED"},
            {"actor_id": "actor-shared-mailbox", "subject_kind": "SHARED_MAILBOX", "identity_resolution": "UNRESOLVED"},
        ],
        "events": events or [],
    }


def simple_build(events, decision="2026-09-29T12:00:00+02:00", audit="2026-09-29T12:00:00+02:00", actor="actor-human"):
    return build_actor_frontier(public_frontier(decision), ledger(events), actor, decision, audit)


class TestActorExposureFrontier(unittest.TestCase):
    def test_public_but_not_delivered_does_not_establish_actor_exposure(self):
        result = simple_build([])
        self.assertEqual(result["qualified_event_count"], 0)
        self.assertEqual(result["claim_exposure"], [])
        self.assertEqual(result["unexposed_claim_ids"], ["claim-private", "claim-public"])

    def test_delivery_acceptance_is_not_human_read(self):
        result = simple_build([event("e1", "DELIVERY_ACCEPTED")])
        row = result["claim_exposure"][0]
        self.assertEqual(row["delivery_accepted_event_ids"], ["e1"])
        self.assertEqual(row["access_event_ids"], [])
        self.assertEqual(row["acknowledgement_event_ids"], [])
        self.assertIs(result["comprehension_inferred"], False)

    def test_ingestion_is_separate_from_human_access(self):
        result = simple_build([event("e2", "INGESTED", actor="actor-system", subject_kind="SYSTEM_ENDPOINT")], actor="actor-system")
        row = result["claim_exposure"][0]
        self.assertEqual(row["ingestion_event_ids"], ["e2"])
        self.assertEqual(row["access_event_ids"], [])

    def test_access_telemetry_does_not_prove_comprehension(self):
        result = simple_build([event("e3", "ACCESSED")])
        row = result["claim_exposure"][0]
        self.assertEqual(row["access_event_ids"], ["e3"])
        self.assertEqual(row["acknowledgement_event_ids"], [])
        self.assertIs(result["comprehension_inferred"], False)

    def test_acknowledgement_is_explicit_but_not_comprehension(self):
        result = simple_build([event("e4", "ACKNOWLEDGED")])
        row = result["claim_exposure"][0]
        self.assertEqual(row["acknowledgement_event_ids"], ["e4"])
        self.assertIs(result["actor_receipt_or_cognition_inferred"], False)

    def test_attestation_is_not_independent_cognition_proof(self):
        result = simple_build([event("e5", "ATTESTED_KNOWN")])
        row = result["claim_exposure"][0]
        self.assertEqual(row["attestation_event_ids"], ["e5"])
        self.assertEqual(row["attestation_event_ids"], ["e5"])

    def test_online_query_excludes_late_recorded_receipt(self):
        e = event("late", "DELIVERY_ACCEPTED", occurred="2026-09-29T09:00:00+02:00",
                  recorded="2026-09-29T14:00:00+02:00")
        result = simple_build([e], decision="2026-09-29T12:00:00+02:00", audit="2026-09-29T12:00:00+02:00")
        self.assertEqual(result["query_mode"], "ONLINE_AS_KNOWN")
        self.assertEqual(result["qualified_event_count"], 0)
        self.assertEqual(result["excluded_events"][0]["reason"], "NOT_RECORDED_AS_OF_AUDIT_CUTOFF")

    def test_retrospective_query_can_include_late_corroboration(self):
        e = event("late", "DELIVERY_ACCEPTED", occurred="2026-09-29T09:00:00+02:00",
                  recorded="2026-09-29T14:00:00+02:00")
        result = simple_build([e], decision="2026-09-29T12:00:00+02:00", audit="2026-09-29T15:00:00+02:00")
        self.assertEqual(result["query_mode"], "RETROSPECTIVE_RECONSTRUCTION")
        self.assertEqual(result["qualified_event_count"], 1)
        self.assertIs(result["qualified_events"][0]["recorded_after_decision"], True)

    def test_future_occurred_event_excluded_even_if_recorded_early(self):
        e = event("future", "DELIVERY_ACCEPTED", occurred="2026-09-29T13:00:00+02:00",
                  recorded="2026-09-29T11:00:00+02:00")
        result = simple_build([e], audit="2026-09-29T15:00:00+02:00")
        self.assertEqual(result["excluded_events"][0]["reason"], "NOT_OCCURRED_BY_DECISION_TIME")

    def test_private_delivery_can_precede_publication(self):
        e = event("private", "DELIVERY_ACCEPTED", actor="actor-human", source="src-private", version="v-private",
                  claims=["claim-private"], channel="PRIVATE_BRIEFING")
        result = simple_build([e])
        row = result["claim_exposure"][0]
        self.assertEqual(row["public_visibility_at_decision"], "NOT_YET_PUBLIC")
        self.assertEqual(row["delivery_accepted_event_ids"], ["private"])

    def test_wrong_source_version_rejected(self):
        e = event("wrong-version", "DELIVERY_ACCEPTED", version="v-old")
        with self.assertRaises(ExposureError):
            simple_build([e])

    def test_wrong_claim_source_pair_rejected(self):
        e = event("wrong-claim", "DELIVERY_ACCEPTED", claims=["claim-private"])
        with self.assertRaises(ExposureError):
            simple_build([e])

    def test_unknown_claim_rejected(self):
        e = event("unknown-claim", "DELIVERY_ACCEPTED", claims=["not-in-frontier"])
        with self.assertRaises(ExposureError):
            simple_build([e])

    def test_unresolved_actor_identity_never_qualifies(self):
        e = event("shared", "DELIVERY_ACCEPTED", actor="actor-shared-mailbox")
        result = simple_build([e], actor="actor-shared-mailbox")
        self.assertEqual(result["qualified_event_count"], 0)
        self.assertEqual(result["excluded_events"][0]["reason"], "ACTOR_IDENTITY_UNRESOLVED_OR_REJECTED")

    def test_unverified_log_never_qualifies(self):
        e = event("unverified", "DELIVERY_ACCEPTED", verification="UNVERIFIED")
        result = simple_build([e])
        self.assertEqual(result["qualified_event_count"], 0)
        self.assertEqual(result["excluded_events"][0]["reason"], "EVIDENCE_UNVERIFIED")

    def test_rejected_log_never_qualifies(self):
        e = event("rejected", "DELIVERY_ACCEPTED", verification="REJECTED")
        result = simple_build([e])
        self.assertEqual(result["excluded_events"][0]["reason"], "EVIDENCE_REJECTED")

    def test_evidence_digest_alone_without_verifier_profile_rejected(self):
        e = event("no-verifier", "DELIVERY_ACCEPTED")
        e["evidence_proof"]["verifier_profile_id"] = ""
        with self.assertRaises(ExposureError):
            simple_build([e])

    def test_invalid_digest_rejected(self):
        e = event("bad-digest", "DELIVERY_ACCEPTED")
        e["evidence_proof"]["evidence_digest"] = "not-a-digest"
        with self.assertRaises(ExposureError):
            simple_build([e])

    def test_wrong_evidence_class_for_kind_rejected(self):
        e = event("bad-class", "DELIVERY_ACCEPTED", evidence_class="VERIFIED_ACCESS_TELEMETRY")
        with self.assertRaises(ExposureError):
            simple_build([e])

    def test_duplicate_event_ids_rejected(self):
        e = event("dup", "DELIVERY_ACCEPTED")
        with self.assertRaises(ExposureError):
            simple_build([e, copy.deepcopy(e)])

    def test_out_of_order_input_yields_deterministic_output(self):
        events = [event("a", "DELIVERY_ACCEPTED"), event("b", "ACCESSED", occurred="2026-09-29T11:00:00+02:00", recorded="2026-09-29T11:00:00+02:00")]
        first = simple_build(events)
        second = simple_build(list(reversed(events)))
        self.assertEqual(first["actor_exposure_id"], second["actor_exposure_id"])
        self.assertEqual(first["audit_receipt_sha256"], second["audit_receipt_sha256"])

    def test_same_exposure_evidence_different_query_cutoffs_same_exposure_id(self):
        e = event("stable", "DELIVERY_ACCEPTED", occurred="2026-09-29T10:00:00+02:00", recorded="2026-09-29T10:00:00+02:00")
        one = simple_build([e], decision="2026-09-29T12:00:00+02:00", audit="2026-09-29T12:00:00+02:00")
        two = simple_build([e], decision="2026-09-29T13:00:00+02:00", audit="2026-09-29T14:00:00+02:00")
        self.assertEqual(one["actor_exposure_id"], two["actor_exposure_id"])
        self.assertNotEqual(one["audit_receipt_sha256"], two["audit_receipt_sha256"])

    def test_audit_as_of_before_decision_rejected(self):
        with self.assertRaises(ExposureError):
            simple_build([], decision="2026-09-29T12:00:00+02:00", audit="2026-09-29T11:00:00+02:00")

    def test_missing_record_time_excluded(self):
        e = event("missing-rec", "DELIVERY_ACCEPTED", recorded_window={"earliest": None, "latest": None, "precision": "UNKNOWN"})
        result = simple_build([e], audit="2026-09-29T14:00:00+02:00")
        self.assertEqual(result["excluded_events"][0]["reason"], "AUDIT_RECORD_TIME_UNKNOWN")

    def test_occurrence_time_overlapping_decision_unresolved(self):
        e = event("overlap", "DELIVERY_ACCEPTED", occurred_window=tw("2026-09-29T11:00:00+02:00", "INTERVAL", "2026-09-29T13:00:00+02:00"))
        result = simple_build([e], audit="2026-09-29T14:00:00+02:00")
        self.assertEqual(result["excluded_events"][0]["reason"], "OCCURRENCE_TIME_UNRESOLVED")

    def test_unknown_occurrence_time_unresolved(self):
        e = event("unknown-occ", "DELIVERY_ACCEPTED", occurred_window={"earliest": None, "latest": None, "precision": "UNKNOWN"})
        result = simple_build([e], audit="2026-09-29T14:00:00+02:00")
        self.assertEqual(result["excluded_events"][0]["reason"], "OCCURRENCE_TIME_UNKNOWN")

    def test_shared_mailbox_does_not_merge_to_human(self):
        e = event("mailbox", "DELIVERY_ACCEPTED", actor="actor-shared-mailbox")
        result = simple_build([e], actor="actor-human")
        self.assertEqual(result["qualified_event_count"], 0)

    def test_system_endpoint_does_not_promote_to_human(self):
        e = event("system", "INGESTED", actor="actor-system", subject_kind="SYSTEM_ENDPOINT")
        result = simple_build([e], actor="actor-human")
        self.assertEqual(result["qualified_event_count"], 0)

    def test_access_revocation_is_preserved_without_erasing_prior_receipt(self):
        e1 = event("delivered", "DELIVERY_ACCEPTED", occurred="2026-09-29T09:00:00+02:00", recorded="2026-09-29T09:00:00+02:00")
        e2 = event("revoked", "ACCESS_REVOKED", occurred="2026-09-29T11:00:00+02:00", recorded="2026-09-29T11:00:00+02:00")
        result = simple_build([e1, e2])
        row = result["claim_exposure"][0]
        self.assertEqual(row["delivery_accepted_event_ids"], ["delivered"])
        self.assertEqual(row["access_revocation_event_ids"], ["revoked"])

    def test_late_attestation_not_in_online_view(self):
        e = event("attested-late", "ATTESTED_KNOWN", occurred="2026-09-29T10:00:00+02:00", recorded="2026-09-29T14:00:00+02:00")
        online = simple_build([e])
        retro = simple_build([e], audit="2026-09-29T15:00:00+02:00")
        self.assertEqual(online["qualified_event_count"], 0)
        self.assertEqual(retro["qualified_events"][0]["event_kind"], "ATTESTED_KNOWN")
        self.assertIs(retro["qualified_events"][0]["recorded_after_decision"], True)

    def test_time_window_ordering_rejected(self):
        e = event("bad-window", "DELIVERY_ACCEPTED", occurred_window=tw("2026-09-29T13:00:00+02:00", "INTERVAL", "2026-09-29T11:00:00+02:00"))
        with self.assertRaises(ExposureError):
            simple_build([e])

    def test_exact_window_requires_same_endpoints(self):
        e = event("bad-exact", "DELIVERY_ACCEPTED", occurred_window=tw("2026-09-29T10:00:00+02:00", "EXACT", "2026-09-29T11:00:00+02:00"))
        with self.assertRaises(ExposureError):
            simple_build([e])

    def test_exposure_id_binds_exact_event_digest(self):
        e = event("bound", "DELIVERY_ACCEPTED")
        one = simple_build([e])
        altered = copy.deepcopy(e)
        altered["evidence_proof"]["evidence_digest"] = "b" * 64
        two = simple_build([altered])
        self.assertNotEqual(one["actor_exposure_id"], two["actor_exposure_id"])

    def test_source_version_change_in_public_frontier_changes_binding(self):
        e = event("version", "DELIVERY_ACCEPTED")
        altered_frontier = public_frontier()
        altered_frontier["source_dispositions"][0]["source_version_id"] = "v-new"
        with self.assertRaises(ExposureError):
            build_actor_frontier(altered_frontier, ledger([e]), "actor-human", "2026-09-29T12:00:00+02:00", "2026-09-29T12:00:00+02:00")

    def test_retroactively_recorded_event_is_labelled_later_corroborated(self):
        e = event("later", "DELIVERY_ACCEPTED", occurred="2026-09-29T09:00:00+02:00", recorded="2026-09-29T13:00:00+02:00")
        result = simple_build([e], audit="2026-09-29T14:00:00+02:00")
        self.assertTrue(result["qualified_events"][0]["recorded_after_decision"])
        self.assertEqual(result["query_mode"], "RETROSPECTIVE_RECONSTRUCTION")

    def test_unverified_event_not_in_exposure_identity(self):
        verified = simple_build([event("verified", "DELIVERY_ACCEPTED")])
        with_unverified = simple_build([event("verified", "DELIVERY_ACCEPTED"), event("noise", "DELIVERY_ACCEPTED", verification="UNVERIFIED")])
        self.assertEqual(verified["actor_exposure_id"], with_unverified["actor_exposure_id"])

    def test_non_array_actors_rejected(self):
        bad = ledger([])
        bad["actors"] = None
        with self.assertRaises(ExposureError):
            build_actor_frontier(public_frontier(), bad, "actor-human", "2026-09-29T12:00:00+02:00", "2026-09-29T12:00:00+02:00")

    def test_non_object_event_rejected(self):
        bad = ledger([None])
        with self.assertRaises(ExposureError):
            build_actor_frontier(public_frontier(), bad, "actor-human", "2026-09-29T12:00:00+02:00", "2026-09-29T12:00:00+02:00")

    def test_non_string_claim_id_rejected(self):
        e = event("bad-claim-type", "DELIVERY_ACCEPTED", claims=[{}])
        with self.assertRaises(ExposureError):
            simple_build([e])

    def test_unknown_actor_rejected(self):
        with self.assertRaises(ExposureError):
            simple_build([], actor="not-an-actor")

    def test_public_frontier_schema_mismatch_rejected(self):
        frontier = public_frontier()
        frontier["schema_version"] = "v0"
        with self.assertRaises(ExposureError):
            build_actor_frontier(frontier, ledger([]), "actor-human", "2026-09-29T12:00:00+02:00", "2026-09-29T12:00:00+02:00")

    def test_audit_record_time_overlap_is_unresolved(self):
        e = event("record-overlap", "DELIVERY_ACCEPTED", occurred="2026-09-29T09:00:00+02:00",
                  recorded_window=tw("2026-09-29T11:00:00+02:00", "INTERVAL", "2026-09-29T13:00:00+02:00"))
        result = simple_build([e], audit="2026-09-29T12:00:00+02:00")
        self.assertEqual(result["excluded_events"][0]["reason"], "AUDIT_RECORD_TIME_UNRESOLVED")

    def test_public_frontier_decision_time_must_match(self):
        frontier = public_frontier("2026-09-29T11:00:00+02:00")
        with self.assertRaises(ExposureError):
            build_actor_frontier(frontier, ledger([]), "actor-human", "2026-09-29T12:00:00+02:00", "2026-09-29T12:00:00+02:00")

    def test_retrospective_corroboration_never_enters_decision_time_exposure(self):
        early = event("early", "DELIVERY_ACCEPTED", occurred="2026-09-29T09:00:00+02:00", recorded="2026-09-29T09:00:00+02:00")
        late = event("late", "ACKNOWLEDGED", occurred="2026-09-29T10:00:00+02:00", recorded="2026-09-29T14:00:00+02:00")
        online = simple_build([early, late], decision="2026-09-29T12:00:00+02:00", audit="2026-09-29T12:00:00+02:00")
        retro = simple_build([early, late], decision="2026-09-29T12:00:00+02:00", audit="2026-09-29T15:00:00+02:00")
        self.assertEqual(retro["decision_time_observable_exposure_id"], online["decision_time_observable_exposure_id"])
        self.assertEqual([e["event_id"] for e in retro["decision_time_observable_events"]], ["early"])
        self.assertEqual([e["event_id"] for e in retro["retrospective_late_corroboration"]], ["late"])
        self.assertNotIn("late", retro["decision_time_claim_exposure"][0]["acknowledgement_event_ids"])
        self.assertIn("late", retro["claim_exposure"][0]["acknowledgement_event_ids"])

    def test_overlapping_record_time_is_not_online_observable(self):
        e = event("overlap-audit", "DELIVERY_ACCEPTED", occurred="2026-09-29T09:00:00+02:00",
                  recorded_window=tw("2026-09-29T11:00:00+02:00", "INTERVAL", "2026-09-29T13:00:00+02:00"))
        result = simple_build([e], audit="2026-09-29T14:00:00+02:00")
        self.assertEqual(result["decision_time_qualified_event_count"], 0)
        self.assertEqual(result["ambiguous_recording_time_event_count"], 1)
        self.assertEqual(result["recording_time_ambiguous_events"][0]["recorded_time_relation_to_decision"], "OVERLAPS_CUTOFF")

    def test_late_receipt_identity_is_stable_when_only_audit_cutoff_changes(self):
        e = event("late-id", "DELIVERY_ACCEPTED", occurred="2026-09-29T09:00:00+02:00", recorded="2026-09-29T13:00:00+02:00")
        a = simple_build([e], decision="2026-09-29T12:00:00+02:00", audit="2026-09-29T13:00:00+02:00")
        b = simple_build([e], decision="2026-09-29T12:00:00+02:00", audit="2026-09-29T15:00:00+02:00")
        self.assertEqual(a["actor_exposure_id"], b["actor_exposure_id"])

    def test_exposure_identity_does_not_change_with_public_visibility_classification(self):
        e = event("private-independent", "DELIVERY_ACCEPTED")
        first = simple_build([e])
        frontier2 = public_frontier()
        frontier2["visible_claims"] = []
        frontier2["excluded_claims"].append({"claim_id": "claim-public", "source_id": "src-public", "reason": "PUBLICATION_TIME_UNRESOLVED"})
        second = build_actor_frontier(frontier2, ledger([e]), "actor-human", "2026-09-29T12:00:00+02:00", "2026-09-29T12:00:00+02:00")
        self.assertEqual(first["actor_exposure_id"], second["actor_exposure_id"])
        self.assertEqual(first["claim_exposure"][0]["public_visibility_at_decision"], "PUBLICLY_AVAILABLE_BY")
        self.assertEqual(second["claim_exposure"][0]["public_visibility_at_decision"], "PUBLICATION_TIME_UNRESOLVED")

    def test_benchmark_panel_has_30_unique_frozen_cases(self):
        import json
        panel = json.loads((ROOT / "benchmarks/ACTOR_EXPOSURE_BENCHMARK_PANEL_V0_1.json").read_text())
        self.assertEqual(panel["case_count"], 30)
        self.assertEqual(len(panel["cases"]), 30)
        ids = [c["case_id"] for c in panel["cases"]]
        self.assertEqual(len(ids), len(set(ids)))

    def test_belief_observation_identity_is_linked_not_recomputed(self):
        result = simple_build([])
        self.assertEqual(result["public_observable_history_id"], "a" * 64)
        self.assertNotEqual(result["public_observable_history_id"], result["actor_exposure_id"])

    def test_independent_time_cutoff_oracle_sweep(self):
        # Independent tiny oracle: an exact record qualifies iff both occurrence
        # and recording instants are at or before their respective cutoffs.
        from datetime import datetime
        decisions = ["2026-09-29T09:00:00+02:00", "2026-09-29T10:00:00+02:00", "2026-09-29T11:00:00+02:00"]
        occurrences = ["2026-09-29T08:00:00+02:00", "2026-09-29T10:00:00+02:00", "2026-09-29T12:00:00+02:00"]
        recordings = ["2026-09-29T08:00:00+02:00", "2026-09-29T10:00:00+02:00", "2026-09-29T12:00:00+02:00"]
        cases = 0
        for decision, occurred, recorded in itertools.product(decisions, occurrences, recordings):
            e = event(f"sweep-{cases}", "DELIVERY_ACCEPTED", occurred=occurred, recorded=recorded)
            result = simple_build([e], decision=decision, audit=decision)
            d = datetime.fromisoformat(decision)
            o = datetime.fromisoformat(occurred)
            r = datetime.fromisoformat(recorded)
            oracle = o <= d and r <= d
            self.assertEqual(result["qualified_event_count"] == 1, oracle)
            cases += 1
        self.assertEqual(cases, 27)


if __name__ == "__main__":
    unittest.main()
