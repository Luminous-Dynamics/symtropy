import copy
import sys
import unittest
from datetime import datetime, timedelta
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / "tools"))
from build_sa_lifeline_evidence_frontier import (  # noqa: E402
    FrontierError,
    build_frontier,
    date_only_window,
)


TZ = "Africa/Johannesburg"


def source(source_id, family):
    return {"source_id": source_id, "source_family_id": family, "url": "https://example.test/" + source_id}


def claim(cid, sid, family, kind, **kwargs):
    return {
        "claim_id": cid,
        "source_id": sid,
        "source_family_id": family,
        "type": kind,
        "admission": kwargs.pop("admission", "SCENARIO_CONTEXT_ONLY"),
        "evidence_class": kwargs.pop("evidence_class", "SYNTHETIC_REPORTED_SOURCE"),
        "scope": kwargs.pop("scope", "fixture scope"),
        "boundary": kwargs.pop("boundary", "fixture boundary"),
        "limitations": kwargs.pop("limitations", ["synthetic test fixture"]),
        **kwargs,
    }


def fixture():
    sources = [
        source("rw_archive", "rw_event_a"),
        source("parys_republication", "rw_event_a"),
        source("myjhb_event_b", "myjhb_event_b"),
        source("mogale_spokesperson", "mogale_spokesperson"),
        source("watersearch_snapshot", "watersearch_board_2026_09_29"),
        source("watersearch_method", "watersearch_methodology"),
    ]
    claims = [
        claim("archive_listing", "rw_archive", "rw_event_a", "archive_catalog_claim"),
        claim("a_start", "parys_republication", "rw_event_a", "event_time", time={"timestamp": "2026-09-28T09:45:00+02:00", "precision": "APPROXIMATE_MINUTE"}),
        claim("a_restore", "parys_republication", "rw_event_a", "event_time", time={"timestamp": "2026-09-28T11:20:00+02:00", "precision": "APPROXIMATE_MINUTE"}),
        claim("a_expect", "parys_republication", "rw_event_a", "recovery_expectation", expectation={"duration": 4, "unit": "hours", "qualifier": "approximately", "observed": False}),
        claim("b_start", "myjhb_event_b", "myjhb_event_b", "event_time", time={"timestamp": "2026-09-29T01:20:00+02:00", "precision": "APPROXIMATE_MINUTE"}),
        claim("b_restore", "mogale_spokesperson", "mogale_spokesperson", "event_time", time={"timestamp": "2026-09-29T04:45:00+02:00", "precision": "REPORTED_TO_MINUTE"}),
        claim("b_expect", "mogale_spokesperson", "mogale_spokesperson", "recovery_expectation", expectation={"duration": 6, "unit": "hours", "qualifier": "approximately", "observed": False}),
        claim("tower_1318", "watersearch_snapshot", "watersearch_board_2026_09_29", "reported_status_observation", admission="REPORTED_ASSET_STATE_ONLY", subject="Honeydew Tower", value="critically_low", time={"timestamp": "2026-09-29T13:18:00+02:00", "precision": "BOARD_PRINTED_MINUTE"}, limitations=["third-party transcription", "not a tap measurement"]),
        claim("tower_2040", "watersearch_snapshot", "watersearch_board_2026_09_29", "reported_status_observation", admission="REPORTED_ASSET_STATE_ONLY", subject="Honeydew Tower", value="supplying_adequately", time={"timestamp": "2026-09-29T20:40:00+02:00", "precision": "BOARD_PRINTED_MINUTE"}, limitations=["third-party transcription", "not a tap measurement"]),
        claim("eikenhof_randburg", "watersearch_snapshot", "watersearch_board_2026_09_29", "reported_network_association", admission="REPORTED_NETWORK_ASSOCIATION_ONLY", value={"verified_physical_topology": False}),
        claim("randburg_missingness", "watersearch_snapshot", "watersearch_board_2026_09_29", "reported_missingness_summary", admission="MISSINGNESS_CONTEXT_ONLY", value={"no_report_count": 1, "no_report_imputed_as_normal": False}),
    ]
    return {"bundle_id": "SA-GAUTENG-BULK-POWER-WATER-2026-09-28-29-v0.1", "timezone": TZ, "sources": sources, "claims": claims}


def manifest():
    base = "https://example.test/"
    dates = {
        "rw_archive": None,
        "parys_republication": "2026-09-28",
        "myjhb_event_b": "2026-09-30",
        "mogale_spokesperson": "2026-09-29",
        "watersearch_snapshot": "2026-10-27",
        "watersearch_method": None,
    }
    families = {s["source_id"]: s["source_family_id"] for s in fixture()["sources"]}
    rows = []
    for sid, published in dates.items():
        rows.append({
            "source_id": sid,
            "source_family_id": families[sid],
            "source_version_id": "test-version-" + sid,
            "publication_status": "DATE_ONLY" if published else "UNKNOWN",
            "published_date": published,
            "basis_url": base + sid,
            "basis_locator": "Test basis; date precision is deliberately limited.",
            "limitations": ["No exact publication time."] if published else ["Publication availability is unknown."],
        })
    return {
        "schema_version": "sa-lifeline-source-availability/0.1",
        "bundle_id": "SA-GAUTENG-BULK-POWER-WATER-2026-09-28-29-v0.1",
        "timezone": TZ,
        "availability_basis": "PUBLICATION_DATE_ONLY_OR_UNKNOWN",
        "actor_receipt_claimed": False,
        "sources": rows,
    }


class TestDecisionTimeFrontier(unittest.TestCase):
    def setUp(self):
        self.bundle = fixture()
        self.manifest = manifest()

    def build(self, at):
        return build_frontier(self.bundle, self.manifest, at)

    def visible_ids(self, frontier):
        return {c["claim_id"] for c in frontier["visible_claims"]}

    def excluded_reason(self, frontier, claim_id):
        return next(x["reason"] for x in frontier["excluded_claims"] if x["claim_id"] == claim_id)

    def test_same_day_date_only_publication_is_unresolved(self):
        f = self.build("2026-09-28T12:00:00+02:00")
        self.assertEqual(self.excluded_reason(f, "a_start"), "PUBLICATION_TIME_UNRESOLVED")

    def test_date_only_source_available_after_day_closes(self):
        f = self.build("2026-09-29T00:00:00+02:00")
        self.assertIn("a_start", self.visible_ids(f))
        self.assertIn("a_expect", self.visible_ids(f))

    def test_publication_window_exact_boundary(self):
        lower, upper = date_only_window("2026-09-29", TZ)
        before = self.build("2026-09-29T23:59:59+02:00")
        at_upper = self.build("2026-09-30T00:00:00+02:00")
        self.assertEqual(self.excluded_reason(before, "b_restore"), "PUBLICATION_TIME_UNRESOLVED")
        self.assertIn("b_restore", self.visible_ids(at_upper))
        self.assertEqual((lower.hour, lower.minute, upper.hour, upper.minute), (0, 0, 0, 0))

    def test_later_report_not_visible_even_when_event_time_is_earlier(self):
        f = self.build("2026-09-29T12:00:00+02:00")
        self.assertNotIn("b_start", self.visible_ids(f))
        self.assertEqual(self.excluded_reason(f, "b_start"), "NOT_YET_PUBLIC")
        f2 = self.build("2026-10-01T00:00:00+02:00")
        self.assertIn("b_start", self.visible_ids(f2))

    def test_same_day_mogale_publication_is_unresolved(self):
        f = self.build("2026-09-29T12:00:00+02:00")
        self.assertEqual(self.excluded_reason(f, "b_restore"), "PUBLICATION_TIME_UNRESOLVED")

    def test_watersearch_history_is_not_available_on_observation_day(self):
        f = self.build("2026-09-29T23:00:00+02:00")
        self.assertNotIn("tower_1318", self.visible_ids(f))
        self.assertEqual(self.excluded_reason(f, "tower_1318"), "NOT_YET_PUBLIC")

    def test_watersearch_history_available_only_after_release_day_closes(self):
        same_day = self.build("2026-10-27T12:00:00+02:00")
        next_day = self.build("2026-10-28T00:00:00+02:00")
        self.assertEqual(self.excluded_reason(same_day, "tower_1318"), "PUBLICATION_TIME_UNRESOLVED")
        self.assertIn("tower_1318", self.visible_ids(next_day))

    def test_unknown_publication_never_becomes_available_by_inference(self):
        f = self.build("2035-01-01T00:00:00+02:00")
        self.assertEqual(self.excluded_reason(f, "archive_listing"), "AVAILABILITY_UNKNOWN")

    def test_expected_recovery_remains_expectation_not_observation(self):
        f = self.build("2026-09-29T12:00:00+02:00")
        rec = next(c for c in f["visible_claims"] if c["claim_id"] == "a_expect")
        self.assertEqual(rec["claim_type"], "recovery_expectation")
        self.assertEqual(rec["epistemic_role"], "EXPECTATION_NOT_OBSERVED_RECOVERY")
        self.assertIs(rec["expectation"]["observed"], False)

    def test_board_report_not_promoted_to_tap_measurement(self):
        f = self.build("2026-10-28T00:00:00+02:00")
        rec = next(c for c in f["visible_claims"] if c["claim_id"] == "tower_1318")
        self.assertEqual(rec["claim_type"], "reported_status_observation")
        self.assertEqual(rec["epistemic_role"], "REPORTED_ASSET_STATUS_NOT_TAP_MEASUREMENT")
        self.assertTrue(any("not a tap measurement" in x for x in rec["limitations"]))

    def test_reported_association_not_promoted_to_topology(self):
        f = self.build("2026-10-28T00:00:00+02:00")
        rec = next(c for c in f["visible_claims"] if c["claim_id"] == "eikenhof_randburg")
        self.assertEqual(rec["epistemic_role"], "REPORTED_ASSOCIATION_NOT_VERIFIED_TOPOLOGY")
        self.assertIs(rec["value"]["verified_physical_topology"], False)

    def test_missingness_not_promoted_to_normal(self):
        f = self.build("2026-10-28T00:00:00+02:00")
        rec = next(c for c in f["visible_claims"] if c["claim_id"] == "randburg_missingness")
        self.assertEqual(rec["epistemic_role"], "MISSINGNESS_NOT_NORMAL_AVAILABILITY")
        self.assertIs(rec["value"]["no_report_imputed_as_normal"], False)

    def test_republication_does_not_inflate_family_count(self):
        m = copy.deepcopy(self.manifest)
        # Adversarially make both a catalog listing and its republication visible.
        next(x for x in m["sources"] if x["source_id"] == "rw_archive").update(
            publication_status="DATE_ONLY", published_date="2026-09-28")
        f = build_frontier(self.bundle, m, "2026-09-29T00:00:00+02:00")
        self.assertIn("rw_event_a", f["visible_source_family_ids"])
        self.assertEqual(f["visible_source_family_ids"].count("rw_event_a"), 1)

    def test_input_order_does_not_change_observable_history(self):
        f1 = self.build("2026-09-29T12:00:00+02:00")
        reordered = copy.deepcopy(self.bundle)
        reordered["sources"].reverse()
        reordered["claims"].reverse()
        f2 = build_frontier(reordered, self.manifest, "2026-09-29T12:00:00+02:00")
        self.assertEqual(f1["observable_history_id"], f2["observable_history_id"])

    def test_equal_visible_claims_same_history_id_across_decision_times(self):
        f1 = self.build("2026-09-29T00:00:00+02:00")
        f2 = self.build("2026-09-29T23:59:59+02:00")
        self.assertEqual(self.visible_ids(f1), self.visible_ids(f2))
        self.assertEqual(f1["observable_history_id"], f2["observable_history_id"])
        self.assertNotEqual(f1["frontier_sha256"], f2["frontier_sha256"])

    def test_visible_claims_monotone_over_time(self):
        f1 = self.build("2026-09-29T00:00:00+02:00")
        f2 = self.build("2026-10-01T00:00:00+02:00")
        f3 = self.build("2026-10-28T00:00:00+02:00")
        self.assertLessEqual(self.visible_ids(f1), self.visible_ids(f2))
        self.assertLessEqual(self.visible_ids(f2), self.visible_ids(f3))

    def test_timezone_mismatch_rejected(self):
        with self.assertRaises(FrontierError):
            self.build("2026-09-29T12:00:00Z")

    def test_naive_time_rejected(self):
        with self.assertRaises(FrontierError):
            self.build("2026-09-29T12:00:00")

    def test_manifest_missing_source_rejected(self):
        m = copy.deepcopy(self.manifest)
        m["sources"].pop()
        with self.assertRaises(FrontierError):
            build_frontier(self.bundle, m, "2026-09-29T12:00:00+02:00")

    def test_manifest_unknown_date_cannot_carry_inferred_date(self):
        m = copy.deepcopy(self.manifest)
        row = next(x for x in m["sources"] if x["source_id"] == "rw_archive")
        row["published_date"] = "2026-09-28"
        with self.assertRaises(FrontierError):
            build_frontier(self.bundle, m, "2026-09-29T12:00:00+02:00")

    def test_tampering_changes_observable_history_id(self):
        f1 = self.build("2026-10-28T00:00:00+02:00")
        altered = copy.deepcopy(self.bundle)
        next(x for x in altered["claims"] if x["claim_id"] == "tower_1318")["value"] = "normal"
        f2 = build_frontier(altered, self.manifest, "2026-10-28T00:00:00+02:00")
        self.assertNotEqual(f1["observable_history_id"], f2["observable_history_id"])

    def test_public_availability_not_actual_actor_knowledge(self):
        f = self.build("2026-09-29T12:00:00+02:00")
        self.assertIs(f["actor_receipt_or_use_established"], False)
        self.assertEqual(f["availability_basis"], "PUBLIC_PUBLICATION_WINDOW_ONLY")
        self.assertIs(f["physical_state_reconstruction_performed"], False)
        self.assertIs(f["causal_inference_performed"], False)

    def test_observable_id_does_not_depend_on_hidden_world_label(self):
        f1 = self.build("2026-09-29T12:00:00+02:00")
        # The builder has no hidden-world/model argument; only visible evidence enters the key.
        self.assertNotIn("hidden_world_id", f1)
        self.assertIs(f1["hidden_world_or_model_labels_included"], False)
        self.assertIsInstance(f1["observable_history_id"], str)
        self.assertEqual(len(f1["observable_history_id"]), 64)


    def test_source_version_is_bound_into_visible_claim_and_observable_id(self):
        first = build_frontier(self.bundle, self.manifest, "2026-09-29T12:00:00+02:00")
        visible = next(c for c in first["visible_claims"] if c["claim_id"] == "a_start")
        self.assertEqual(visible["source_version_id"], "test-version-parys_republication")
        changed = copy.deepcopy(self.manifest)
        next(r for r in changed["sources"] if r["source_id"] == "parys_republication")["source_version_id"] = "different-capture-version"
        second = build_frontier(self.bundle, changed, "2026-09-29T12:00:00+02:00")
        self.assertNotEqual(first["observable_history_id"], second["observable_history_id"])

    def test_supplemental_revision_does_not_rewrite_pinned_source_version(self):
        m = copy.deepcopy(self.manifest)
        m["superseding_revisions"] = [{
            "source_id": "watersearch_snapshot",
            "source_family_id": "watersearch_board_2026_09_29",
            "source_version_id": "watersearch-release-2026-12-17-41991fa1",
            "published_date": "2026-12-17",
            "binding_status": "SUPPLEMENTAL_REVISION_NOT_BOUND_TO_FROZEN_BUNDLE_CLAIMS",
            "limitations": ["synthetic test: keep as a later revision"]
        }]
        before = build_frontier(self.bundle, m, "2026-10-28T00:00:00+02:00")
        observed = next(c for c in before["visible_claims"] if c["claim_id"] == "tower_1318")
        self.assertEqual(observed["source_version_id"], "test-version-watersearch_snapshot")
        self.assertEqual(before["supplemental_revisions_not_bound_to_frozen_claims"][0]["source_version_id"],
                         "watersearch-release-2026-12-17-41991fa1")

    def test_supplemental_revision_must_not_reuse_pinned_version_id(self):
        m = copy.deepcopy(self.manifest)
        m["superseding_revisions"] = [{
            "source_id": "watersearch_snapshot",
            "source_family_id": "watersearch_board_2026_09_29",
            "source_version_id": "test-version-watersearch_snapshot",
            "published_date": "2026-12-17",
            "binding_status": "SUPPLEMENTAL_REVISION_NOT_BOUND_TO_FROZEN_BUNDLE_CLAIMS",
            "limitations": ["test"]
        }]
        with self.assertRaises(FrontierError):
            build_frontier(self.bundle, m, "2026-12-18T12:00:00+02:00")

    def test_independent_calendar_oracle_sweep(self):
        # Separate, simple oracle: a date-only source is available iff the decision's
        # local date is strictly later than the publication date.
        test_dates = ["2026-09-28", "2026-09-29", "2026-09-30", "2026-10-27"]
        query_hours = [0, 1, 12, 23]
        source_ids = ["parys_republication", "mogale_spokesperson", "myjhb_event_b", "watersearch_snapshot"]
        for published in test_dates:
            for hour in query_hours:
                decision = datetime.fromisoformat(f"{published}T{hour:02d}:00:00+02:00")
                for sid in source_ids:
                    row = next(x for x in self.manifest["sources"] if x["source_id"] == sid)
                    pub = datetime.fromisoformat(row["published_date"] + "T00:00:00+02:00")
                    expected = "PUBLICLY_AVAILABLE_BY" if decision.date() > pub.date() else "PUBLICATION_TIME_UNRESOLVED"
                    f = self.build(decision.isoformat())
                    actual = next(x["availability_disposition"] for x in f["source_dispositions"] if x["source_id"] == sid)
                    if decision.date() < pub.date():
                        expected = "NOT_YET_PUBLIC"
                    self.assertEqual(actual, expected, (sid, decision.isoformat(), pub.isoformat()))


if __name__ == "__main__":
    unittest.main()
