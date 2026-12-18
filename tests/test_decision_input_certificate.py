from __future__ import annotations
import copy
import json
import sys
import tempfile
import unittest
from pathlib import Path
from cryptography.hazmat.primitives.asymmetric.ed25519 import Ed25519PrivateKey

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / "tools"))
from decision_input_certificate import (  # noqa: E402
    CertificateError, canonical_bytes, digest_object, load_json,
    merkle_inclusion_proof, merkle_root, verify_certificate, verify_merkle_inclusion,
    SNAPSHOT_DOMAIN, POLICY_DOMAIN, _snapshot_payload, _policy_payload,
)

CERT = json.loads((ROOT / "fixtures/synthetic-decision-input-certificate.json").read_text())
TRUST = json.loads((ROOT / "fixtures/synthetic-trust-store.json").read_text())


def rehash(cert):
    cert["certificate_digest_sha256"] = digest_object({k:v for k,v in cert.items() if k != "certificate_digest_sha256"})
    return cert


def rebind_trust(cert, trust):
    cert["trust_context"] = {"trust_store_version": trust["trust_store_version"], "trust_store_sha256": digest_object(trust)}
    rehash(cert)


def resign_snapshot(cert):
    key=Ed25519PrivateKey.from_private_bytes(bytes(range(32)))
    payload=SNAPSHOT_DOMAIN+canonical_bytes(_snapshot_payload(cert["snapshot"]))
    cert["snapshot"]["attestation"]["signature_ed25519_b64"] = __import__("base64").b64encode(key.sign(payload)).decode()


def resign_policy(cert):
    key=Ed25519PrivateKey.from_private_bytes(bytes(range(32,64)))
    payload=POLICY_DOMAIN+canonical_bytes(_policy_payload(cert["decision"],cert["query"],cert["snapshot"],cert["policy_run"]))
    cert["policy_run"]["receipt"]["signature_ed25519_b64"] = __import__("base64").b64encode(key.sign(payload)).decode()

def independent_rfc9162_tree_hash(leaves):
    import hashlib
    def node_hash(left, right):
        return hashlib.sha256(b"\x01" + left + right).digest()
    def tree_hash(items):
        if not items:
            return hashlib.sha256(b"").digest()
        if len(items) == 1:
            return hashlib.sha256(b"\x00" + items[0]).digest()
        k = 1 << ((len(items) - 1).bit_length() - 1)
        return node_hash(tree_hash(items[:k]), tree_hash(items[k:]))
    return tree_hash(leaves)


class CertificateVerificationTests(unittest.TestCase):
    def setUp(self):
        self.cert = copy.deepcopy(CERT)
        self.trust = copy.deepcopy(TRUST)

    def assertRejected(self, token, cert=None, trust=None):
        with self.assertRaisesRegex(CertificateError, token):
            verify_certificate(cert or self.cert, trust or self.trust)

    def test_synthetic_certificate_verifies(self):
        result = verify_certificate(self.cert, self.trust)
        self.assertTrue(result["verified"])
        self.assertEqual(result["verification_profile"], "SIGNED_SNAPSHOT_AND_POLICY_RECEIPTS_VERIFIED")
        self.assertEqual(result["consumed_record_count"], 1)
        self.assertEqual(result["counts"], {"ELIGIBLE_BY_TIME":2,"LATER_CORROBORATED":1,"EXCLUDED":1,"UNRESOLVED":0})

    def test_policy_consumption_is_stronger_than_time_eligibility(self):
        rows = {r["record_id"]: r for r in self.cert["record_assessments"]}
        self.assertEqual(rows["ev-eligible-not-consumed"]["time_status"], "ELIGIBLE_BY_TIME")
        self.assertEqual(rows["ev-eligible-not-consumed"]["snapshot_status"], "PRESENT_IN_DECISION_SNAPSHOT")
        self.assertEqual(rows["ev-eligible-not-consumed"]["policy_status"], "NOT_CONSUMED_BY_POLICY")
        self.assertEqual(rows["ev-access-001"]["policy_status"], "CONSUMED_BY_POLICY")

    def test_later_corroboration_does_not_enter_input_root(self):
        self.assertEqual(self.cert["policy_run"]["input_record_ids"], ["ev-access-001"])
        late = next(r for r in self.cert["record_assessments"] if r["record_id"] == "ev-late-001")
        self.assertEqual(late["time_status"], "LATER_CORROBORATED")
        self.assertEqual(late["snapshot_status"], "ABSENT_FROM_DECISION_SNAPSHOT")
        self.assertEqual(late["policy_status"], "NOT_CONSUMED_BY_POLICY")

    def test_certificate_digest_tampering_rejected(self):
        self.cert["decision"]["decision_id"] = "tampered"
        self.assertRejected("CERTIFICATE_DIGEST_MISMATCH")

    def test_snapshot_token_tampering_rejected_even_after_outer_rehash(self):
        self.cert["snapshot"]["snapshot_token"] = "ATTACKER-SNAPSHOT"
        rehash(self.cert)
        self.assertRejected("INVALID_SIGNATURE")

    def test_snapshot_manifest_tampering_rejected(self):
        self.cert["snapshot"]["manifest_records"][0]["record_sha256"] = "0" * 64
        rehash(self.cert)
        self.assertRejected("SNAPSHOT_RECORD_DIGEST_MISMATCH")

    def test_manifest_root_tampering_rejected(self):
        self.cert["snapshot"]["manifest_root_sha256"] = "0" * 64
        rehash(self.cert)
        self.assertRejected("SNAPSHOT_MANIFEST_ROOT_MISMATCH")

    def test_snapshot_candidate_payload_tampering_rejected(self):
        self.cert["evidence_records"][0]["payload"]["claim_ids"] = ["claim-not-in-original"]
        rehash(self.cert)
        self.assertRejected("SNAPSHOT_RECORD_DIGEST_MISMATCH")

    def test_unknown_snapshot_key_rejected(self):
        self.cert["snapshot"]["attestation"]["key_id"] = "unknown-key"
        rehash(self.cert)
        self.assertRejected("UNKNOWN_OR_DUPLICATE_KEY")

    def test_snapshot_key_wrong_role_rejected(self):
        self.trust["keys"][0]["role"] = "policy_runner"
        rebind_trust(self.cert, self.trust)
        self.assertRejected("KEY_ROLE_MISMATCH")

    def test_expired_snapshot_key_rejected(self):
        self.trust["keys"][0]["not_after"] = "2026-09-01T00:00:00Z"
        rebind_trust(self.cert, self.trust)
        self.assertRejected("KEY_OUTSIDE_VALIDITY_WINDOW")

    def test_not_after_boundary_is_exclusive(self):
        self.trust["keys"][0]["not_after"] = "2026-09-29T12:00:04+02:00"
        rebind_trust(self.cert, self.trust)
        self.assertRejected("KEY_OUTSIDE_VALIDITY_WINDOW")

    def test_revoked_snapshot_key_rejected(self):
        self.trust["keys"][0]["revoked_at"] = "2026-09-29T12:00:03+02:00"
        rebind_trust(self.cert, self.trust)
        self.assertRejected("KEY_REVOKED_AT_SIGNING_TIME")

    def test_trust_store_tampering_without_rebinding_rejected(self):
        self.trust["keys"][0]["role"] = "policy_runner"
        self.assertRejected("TRUST_STORE_DIGEST_MISMATCH")

    def test_trust_store_version_mismatch_rejected(self):
        self.trust["trust_store_version"] = "other-version"
        self.cert["trust_context"]["trust_store_sha256"] = digest_object(self.trust)
        rehash(self.cert)
        self.assertRejected("TRUST_STORE_VERSION_MISMATCH")

    def test_invalid_snapshot_signature_rejected(self):
        import base64
        self.cert["snapshot"]["attestation"]["signature_ed25519_b64"] = base64.b64encode(bytes(64)).decode()
        rehash(self.cert)
        self.assertRejected("INVALID_SIGNATURE")

    def test_unknown_policy_key_rejected(self):
        self.cert["policy_run"]["receipt"]["key_id"] = "unknown-policy"
        rehash(self.cert)
        self.assertRejected("UNKNOWN_OR_DUPLICATE_KEY")

    def test_invalid_policy_signature_rejected(self):
        import base64
        self.cert["policy_run"]["receipt"]["signature_ed25519_b64"] = base64.b64encode(bytes(64)).decode()
        rehash(self.cert)
        self.assertRejected("INVALID_SIGNATURE")

    def test_duplicate_evidence_ids_rejected(self):
        self.cert["evidence_records"].append(copy.deepcopy(self.cert["evidence_records"][0]))
        rehash(self.cert)
        self.assertRejected("DUPLICATE_OR_INVALID_EVIDENCE_RECORD_ID")

    def test_duplicate_manifest_ids_rejected(self):
        self.cert["snapshot"]["manifest_records"].append(copy.deepcopy(self.cert["snapshot"]["manifest_records"][0]))
        self.cert["snapshot"]["manifest_root_sha256"] = "0" * 64
        rehash(self.cert)
        self.assertRejected("DUPLICATE_SNAPSHOT_RECORD_ID")

    def test_duplicate_policy_input_ids_rejected(self):
        self.cert["policy_run"]["input_record_ids"].append("ev-access-001")
        rehash(self.cert)
        self.assertRejected("DUPLICATE_OR_INVALID_POLICY_INPUT_IDS")

    def test_consumed_record_must_be_in_snapshot(self):
        self.cert["policy_run"]["input_record_ids"] = ["ev-late-001"]
        rehash(self.cert)
        self.assertRejected("POLICY_INPUT_NOT_IN_PINNED_SNAPSHOT")

    def test_policy_snapshot_token_must_match(self):
        self.cert["policy_run"]["snapshot_token"] = "different"
        rehash(self.cert)
        self.assertRejected("POLICY_SNAPSHOT_TOKEN_MISMATCH")

    def test_policy_schema_digest_is_signed(self):
        self.cert["query"]["schema_sha256"] = "f" * 64
        rehash(self.cert)
        self.assertRejected("INVALID_SIGNATURE")

    def test_snapshot_clock_must_match_decision_clock(self):
        self.cert["snapshot"]["snapshot_clock_time"] = "2026-09-29T11:59:00+02:00"
        rehash(self.cert)
        self.assertRejected("SNAPSHOT_CLOCK_TIME_MUST_MATCH_DECISION_TIME")

    def test_snapshot_must_be_read_before_policy_execution(self):
        self.cert["snapshot"]["read_at"] = "2026-09-29T12:00:01+02:00"
        resign_snapshot(self.cert)
        rehash(self.cert)
        self.assertRejected("SNAPSHOT_READ_AFTER_POLICY_EXECUTION")

    def test_policy_execution_time_must_match_decision(self):
        self.cert["policy_run"]["executed_at"] = "2026-09-29T12:01:00+02:00"
        resign_policy(self.cert)
        rehash(self.cert)
        self.assertRejected("POLICY_EXECUTION_TIME_MUST_MATCH_DECISION_TIME")

    def test_policy_receipt_cannot_predate_execution(self):
        self.cert["policy_run"]["receipt"]["signed_at"] = "2026-09-29T11:59:59+02:00"
        rehash(self.cert)
        self.assertRejected("POLICY_RECEIPT_PREDATES_EXECUTION")

    def test_policy_build_must_match_decision(self):
        self.cert["policy_run"]["policy_build_sha256"] = "f" * 64
        rehash(self.cert)
        self.assertRejected("POLICY_BUILD_MISMATCH")

    def test_assessment_spoof_rejected(self):
        self.cert["record_assessments"][0]["policy_status"] = "NOT_CONSUMED_BY_POLICY"
        rehash(self.cert)
        self.assertRejected("RECORD_ASSESSMENTS_MISMATCH")

    def test_missing_time_remains_unresolved_and_is_not_consumable(self):
        row = next(r for r in self.cert["evidence_records"] if r["record_id"] == "ev-late-001")
        row["observed_at"] = None
        # This row is not in the pinned snapshot; an unresolved status is retained.
        from decision_input_certificate import _assess_records
        digests = {r["record_id"]: digest_object(r) for r in self.cert["evidence_records"]}
        self.cert["record_assessments"] = _assess_records(
            self.cert, digests,
            {r["record_id"] for r in self.cert["snapshot"]["manifest_records"]},
            set(self.cert["policy_run"]["input_record_ids"]),
        )
        rehash(self.cert)
        result = verify_certificate(self.cert, self.trust)
        row_assessment = next(a for a in self.cert["record_assessments"] if a["record_id"] == "ev-late-001")
        self.assertEqual(row_assessment["time_status"], "UNRESOLVED")
        self.assertEqual(result["counts"]["UNRESOLVED"], 1)

    def test_unresolved_record_cannot_be_policy_input(self):
        row = next(r for r in self.cert["evidence_records"] if r["record_id"] == "ev-access-001")
        row["observed_at"] = None
        from decision_input_certificate import _assess_records
        digests = {r["record_id"]: digest_object(r) for r in self.cert["evidence_records"]}
        with self.assertRaisesRegex(CertificateError, "POLICY_CONSUMED_INELIGIBLE_OR_ABSENT_RECORD"):
            _assess_records(self.cert, digests,
                {r["record_id"] for r in self.cert["snapshot"]["manifest_records"]},
                set(self.cert["policy_run"]["input_record_ids"]))


    def test_malformed_manifest_row_returns_certificate_error(self):
        self.cert["snapshot"]["manifest_records"][0] = ["not", "an", "object"]
        rehash(self.cert)
        self.assertRejected("INVALID_SNAPSHOT_MANIFEST_ROW")

    def test_malformed_trust_store_entry_returns_certificate_error(self):
        self.trust["keys"][0] = "not-an-object"
        rebind_trust(self.cert, self.trust)
        self.assertRejected("INVALID_TRUST_STORE_KEY_ENTRY")

    def test_unhashable_policy_input_id_returns_certificate_error(self):
        self.cert["policy_run"]["input_record_ids"] = [["nested"]]
        rehash(self.cert)
        self.assertRejected("DUPLICATE_OR_INVALID_POLICY_INPUT_IDS")

class CanonicalizationAndMerkleTests(unittest.TestCase):
    def test_canonical_json_is_order_invariant_for_objects(self):
        self.assertEqual(canonical_bytes({"z":1,"a":{"b":2}}), canonical_bytes({"a":{"b":2},"z":1}))

    def test_floats_are_rejected(self):
        with self.assertRaisesRegex(CertificateError, "FLOAT_FORBIDDEN"):
            canonical_bytes({"x": 1.5})

    def test_integer_outside_interoperable_safe_range_is_rejected(self):
        with self.assertRaisesRegex(CertificateError, "UNSAFE_JSON_INTEGER"):
            canonical_bytes({"x": 9007199254740992})

    def test_non_rfc3339_timestamp_syntax_is_rejected(self):
        from decision_input_certificate import _parse_time
        with self.assertRaisesRegex(CertificateError, "INVALID_RFC3339_TIME"):
            _parse_time("2026-09-29 12:00:00+02:00", "test")

    def test_non_nfc_strings_are_rejected(self):
        with self.assertRaisesRegex(CertificateError, "NON_NFC_STRING"):
            canonical_bytes({"x": "e\u0301"})

    def test_non_ascii_object_keys_are_rejected(self):
        with self.assertRaisesRegex(CertificateError, "NON_ASCII_KEY"):
            canonical_bytes({"café": 1})

    def test_duplicate_json_keys_are_rejected(self):
        with tempfile.TemporaryDirectory() as td:
            path=Path(td)/"dup.json"
            path.write_text('{"a":1,"a":2}',encoding="utf-8")
            with self.assertRaisesRegex(CertificateError, "DUPLICATE_JSON_KEY"):
                load_json(path)

    def test_merkle_inclusion_proofs_for_trees_one_through_twelve(self):
        for size in range(1,33):
            leaves=[f"leaf-{i}".encode() for i in range(size)]
            root=merkle_root(leaves).hex()
            self.assertEqual(merkle_root(leaves), independent_rfc9162_tree_hash(leaves))
            for index, leaf in enumerate(leaves):
                proof=merkle_inclusion_proof(leaves,index)
                self.assertTrue(verify_merkle_inclusion(leaf,index,size,proof,root),(size,index))

    def test_merkle_root_consumes_one_shot_iterator(self):
        leaves=(f"one-shot-{i}".encode() for i in range(37))
        expected=independent_rfc9162_tree_hash([f"one-shot-{i}".encode() for i in range(37)])
        self.assertEqual(merkle_root(leaves), expected)

    def test_invalid_merkle_proof_rejected(self):
        leaves=[b"a",b"b",b"c"]
        proof=merkle_inclusion_proof(leaves,1)
        proof[0]="00"*32
        self.assertFalse(verify_merkle_inclusion(b"b",1,3,proof,merkle_root(leaves).hex()))

    def test_wrong_merkle_index_rejected(self):
        leaves=[b"a",b"b"]
        proof=merkle_inclusion_proof(leaves,0)
        self.assertFalse(verify_merkle_inclusion(b"a",2,2,proof,merkle_root(leaves).hex()))


if __name__ == "__main__":
    unittest.main(verbosity=2)
