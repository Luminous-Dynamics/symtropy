from __future__ import annotations

import sys
import unittest
from pathlib import Path

TOOLS = Path(__file__).resolve().parents[2] / "tools"
sys.path.insert(0, str(TOOLS))
import verify_snapshot_receipt as verifier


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


if __name__ == "__main__":
    unittest.main()
