from __future__ import annotations

import csv
import hashlib
import sys
import tempfile
import unittest
from pathlib import Path

TOOLS = Path(__file__).resolve().parents[2] / "tools"
sys.path.insert(0, str(TOOLS))
import verify_snapshot_receipt as verifier


BASE_COLUMNS = (
    "record_type","arm_id","metric","value","unit","ledger_record_key",
    "exogenous_snapshot_id","qualified","path_complete","first_broken_edge",
    "transition_applied","control_outcome","treatment_outcome",
    "reservoir_closing_water_m3","household_served_water_m3",
    "max_water_conservation_residual_m3","treatment_source_value",
    "control_source_value","source_changed","ablation_block_variable_id",
    "ablation_block_switch_changed","ablation_primary_intervention_preserved",
    "ablation_blocked_mediator_variable_id","ablation_mediator_suppressed",
    "ablation_protocol_valid","mechanism_necessity_supported",
    "ablation_outcome","ablation_effect","observed_treatment_effect",
)


class SnapshotReceiptTests(unittest.TestCase):
    def rows(self):
        return [
            {"record_type":"arm_outcome","arm_id":arm,**verifier.EXPECTED_SNAPSHOT}
            for arm in ("control","treatment","negative_control","mechanism_ablation")
        ]

    def test_four_arms_share_exact_fixture(self):
        snapshot, digest = verifier.verify_rows(self.rows())
        self.assertEqual(snapshot, verifier.EXPECTED_SNAPSHOT)
        self.assertEqual(len(digest), 64)

    def test_key_order_does_not_change_canonical_digest(self):
        a = dict(verifier.EXPECTED_SNAPSHOT)
        b = dict(reversed(list(verifier.EXPECTED_SNAPSHOT.items())))
        self.assertEqual(verifier.canonical_snapshot(a), verifier.canonical_snapshot(b))

    def test_different_arm_input_is_rejected(self):
        rows = self.rows()
        rows[1]["snapshot_region_0_opening_water_m3"] = "19.000000"
        with self.assertRaisesRegex(verifier.VerificationError, "differ across"):
            verifier.verify_rows(rows)

    def test_all_arms_mutated_together_still_rejected(self):
        rows = self.rows()
        for row in rows:
            row["snapshot_region_0_opening_water_m3"] = "19.000000"
        with self.assertRaisesRegex(verifier.VerificationError, "frozen synthetic fixture"):
            verifier.verify_rows(rows)

    def test_missing_field_is_rejected(self):
        rows = self.rows()
        del rows[0]["snapshot_food_unit"]
        with self.assertRaises(verifier.VerificationError):
            verifier.verify_rows(rows)

    def test_duplicate_arm_is_rejected(self):
        rows = self.rows()
        rows[-1]["arm_id"] = "control"
        with self.assertRaisesRegex(verifier.VerificationError, "four unique arms"):
            verifier.verify_rows(rows)

    def test_any_snapshot_field_mutation_changes_digest(self):
        first = verifier.canonical_snapshot(dict(verifier.EXPECTED_SNAPSHOT))
        changed = dict(verifier.EXPECTED_SNAPSHOT)
        changed["snapshot_transfer_policy"] = "reserve_preserving"
        second = verifier.canonical_snapshot(changed)
        self.assertNotEqual(first, second)

    def test_receipt_binds_exact_csv_bytes_and_source_commit(self):
        header = list(BASE_COLUMNS + verifier.SNAPSHOT_FIELDS)
        rows = []
        for arm in ("control","treatment","negative_control","mechanism_ablation"):
            rows.append({
                "record_type":"arm_outcome","arm_id":arm,
                **{field:"" for field in BASE_COLUMNS},
                **verifier.EXPECTED_SNAPSHOT,
            })
        rows.extend([
            {"record_type":"path_edge","arm_id":"treatment"},
            {"record_type":"path_edge","arm_id":"treatment"},
            {"record_type":"path_edge","arm_id":"treatment"},
            {"record_type":"path_edge","arm_id":"treatment"},
            {"record_type":"paired_effect","arm_id":"control_vs_treatment"},
            {"record_type":"negative_control","arm_id":"negative_control"},
            {"record_type":"mechanism_ablation","arm_id":"mechanism_ablation"},
        ])
        with tempfile.TemporaryDirectory() as tmp:
            path = Path(tmp) / "causal-path.csv"
            with path.open("w", encoding="utf-8", newline="") as handle:
                writer = csv.DictWriter(handle, fieldnames=header)
                writer.writeheader()
                for row in rows:
                    writer.writerow(row)
            commit = "a" * 40
            receipt = verifier.build_receipt(path, commit)
            self.assertEqual(receipt["source_commit"], commit)
            self.assertEqual(
                receipt["output_artifact"]["sha256"],
                hashlib.sha256(path.read_bytes()).hexdigest(),
            )
            self.assertEqual(receipt["output_artifact"]["record_count"], 11)
            self.assertEqual(receipt["output_artifact"]["column_count"], 63)


if __name__ == "__main__":
    unittest.main()
