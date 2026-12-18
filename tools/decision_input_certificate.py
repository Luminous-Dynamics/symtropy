#!/usr/bin/env python3
"""Reference verifier for proof-carrying decision-input certificates v0.1.

This is a semantic reference implementation, not a production PKI, XTDB driver,
SCITT client, or claim about human cognition. See the accompanying specification.
"""
from __future__ import annotations

import argparse
import base64
import hashlib
import json
import re
import sys
import unicodedata
from datetime import datetime, timezone
from pathlib import Path
from typing import Any, Iterable

from cryptography.exceptions import InvalidSignature
from cryptography.hazmat.primitives.asymmetric.ed25519 import Ed25519PublicKey

CERT_VERSION = "symtropy-decision-input-certificate/0.1"
SNAPSHOT_DOMAIN = b"SYMTROPY-SNAPSHOT-MANIFEST-V0.1\n"
POLICY_DOMAIN = b"SYMTROPY-POLICY-INPUT-RECEIPT-V0.1\n"
HEX64 = re.compile(r"^[0-9a-f]{64}$")
RFC3339_TIME = re.compile(r"^\d{4}-\d{2}-\d{2}[Tt]\d{2}:\d{2}:\d{2}(?:\.\d+)?(?:[Zz]|[+-]\d{2}:\d{2})$")
MAX_SAFE_INTEGER = (1 << 53) - 1
KEY_ID = re.compile(r"^[A-Za-z0-9._:-]{1,128}$")


class CertificateError(ValueError):
    """A fail-closed certificate or verification error."""


def _check_string(value: str, path: str) -> None:
    if unicodedata.normalize("NFC", value) != value:
        raise CertificateError(f"NON_NFC_STRING:{path}")
    if any(0xD800 <= ord(ch) <= 0xDFFF for ch in value):
        raise CertificateError(f"SURROGATE_CODE_POINT:{path}")


def _canonical_value(value: Any, path: str = "$", depth: int = 0) -> Any:
    if depth > 64:
        raise CertificateError("MAX_CANONICAL_DEPTH_EXCEEDED")
    if value is None or isinstance(value, bool):
        return value
    if isinstance(value, int):
        if abs(value) > MAX_SAFE_INTEGER:
            raise CertificateError(f"UNSAFE_JSON_INTEGER:{path}")
        return value
    if isinstance(value, float):
        raise CertificateError(f"FLOAT_FORBIDDEN:{path}")
    if isinstance(value, str):
        _check_string(value, path)
        return value
    if isinstance(value, list):
        return [_canonical_value(v, f"{path}[{i}]", depth + 1) for i, v in enumerate(value)]
    if isinstance(value, dict):
        out = {}
        for key, item in value.items():
            if not isinstance(key, str):
                raise CertificateError(f"NON_STRING_KEY:{path}")
            _check_string(key, f"{path}.<key>")
            if not key.isascii():
                raise CertificateError(f"NON_ASCII_KEY:{path}.{key}")
            out[key] = _canonical_value(item, f"{path}.{key}", depth + 1)
        return out
    raise CertificateError(f"UNSUPPORTED_CANONICAL_TYPE:{path}:{type(value).__name__}")


def canonical_bytes(value: Any) -> bytes:
    """A deliberately restricted canonical JSON profile.

    Object keys must be ASCII; strings must already be NFC; floats are forbidden;
    integers, booleans and null retain JSON types. This is NOT a general RFC 8785
    implementation and must not be advertised as full JCS.
    """
    normalized = _canonical_value(value)
    return json.dumps(
        normalized,
        ensure_ascii=False,
        sort_keys=True,
        separators=(",", ":"),
        allow_nan=False,
    ).encode("utf-8")


def sha256_hex(data: bytes) -> str:
    return hashlib.sha256(data).hexdigest()


def digest_object(value: Any) -> str:
    return sha256_hex(canonical_bytes(value))


def load_json(path: str | Path) -> Any:
    def no_duplicate_pairs(pairs):
        obj = {}
        for k, v in pairs:
            if k in obj:
                raise CertificateError(f"DUPLICATE_JSON_KEY:{k}")
            obj[k] = v
        return obj

    try:
        return json.loads(Path(path).read_text(encoding="utf-8"), object_pairs_hook=no_duplicate_pairs)
    except CertificateError:
        raise
    except Exception as exc:
        raise CertificateError(f"JSON_LOAD_FAILED:{exc}") from exc


def _required(obj: dict, key: str, path: str) -> Any:
    if not isinstance(obj, dict):
        raise CertificateError(f"INVALID_OBJECT:{path}")
    if key not in obj:
        raise CertificateError(f"MISSING_FIELD:{path}.{key}")
    return obj[key]


def _require_digest(value: Any, path: str) -> str:
    if not isinstance(value, str) or not HEX64.fullmatch(value):
        raise CertificateError(f"INVALID_SHA256:{path}")
    return value


def _parse_time(value: Any, path: str) -> datetime:
    if not isinstance(value, str) or not value:
        raise CertificateError(f"TIME_UNRESOLVED:{path}")
    if not RFC3339_TIME.fullmatch(value):
        raise CertificateError(f"INVALID_RFC3339_TIME:{path}")
    normalized = value[:-1] + "+00:00" if value[-1:].lower() == "z" else value
    try:
        dt = datetime.fromisoformat(normalized)
    except ValueError as exc:
        raise CertificateError(f"INVALID_RFC3339_TIME:{path}") from exc
    if dt.tzinfo is None or dt.utcoffset() is None:
        raise CertificateError(f"TIMEZONE_REQUIRED:{path}")
    return dt.astimezone(timezone.utc)


def _verify_key_signature(
    *, trust_store: dict, key_id: str, role: str, signed_at: str, payload: bytes, signature_b64: str
) -> None:
    if not isinstance(key_id, str) or not KEY_ID.fullmatch(key_id):
        raise CertificateError("INVALID_KEY_ID")
    if not isinstance(trust_store, dict):
        raise CertificateError("INVALID_TRUST_STORE")
    keys = trust_store.get("keys")
    if not isinstance(keys, list):
        raise CertificateError("TRUST_STORE_KEYS_MISSING")
    if not all(isinstance(k, dict) for k in keys):
        raise CertificateError("INVALID_TRUST_STORE_KEY_ENTRY")
    matches = [k for k in keys if k.get("key_id") == key_id]
    if len(matches) != 1:
        raise CertificateError("UNKNOWN_OR_DUPLICATE_KEY")
    key = matches[0]
    if key.get("role") != role:
        raise CertificateError("KEY_ROLE_MISMATCH")
    at = _parse_time(signed_at, "signature.signed_at")
    not_before = _parse_time(_required(key, "not_before", "trust_key"), "trust_key.not_before")
    not_after = _parse_time(_required(key, "not_after", "trust_key"), "trust_key.not_after")
    # Validity is [not_before, not_after); the upper boundary is exclusive.
    if at < not_before or at >= not_after:
        raise CertificateError("KEY_OUTSIDE_VALIDITY_WINDOW")
    revoked_at = key.get("revoked_at")
    if revoked_at is not None and at >= _parse_time(revoked_at, "trust_key.revoked_at"):
        raise CertificateError("KEY_REVOKED_AT_SIGNING_TIME")
    try:
        public_raw = base64.b64decode(_required(key, "public_key_ed25519_b64", "trust_key"), validate=True)
        signature = base64.b64decode(signature_b64, validate=True)
        if len(public_raw) != 32 or len(signature) != 64:
            raise CertificateError("INVALID_ED25519_LENGTH")
        Ed25519PublicKey.from_public_bytes(public_raw).verify(signature, payload)
    except InvalidSignature as exc:
        raise CertificateError("INVALID_SIGNATURE") from exc
    except CertificateError:
        raise
    except Exception as exc:
        raise CertificateError(f"SIGNATURE_DECODE_FAILED:{exc}") from exc


def _manifest_root(rows: list[dict]) -> str:
    ordered = sorted(rows, key=lambda r: r["record_id"])
    leaves = (canonical_bytes({"record_id": r["record_id"], "record_sha256": r["record_sha256"]}) for r in ordered)
    return merkle_root(leaves).hex()


def merkle_root(leaves: Iterable[bytes]) -> bytes:
    """RFC 9162-style Merkle Tree Hash with O(log n) auxiliary memory.

    Uses the CT leaf/node domain separators (0x00 / 0x01). The iterator must
    already be in the committed order; it is consumed exactly once.
    """
    stack: list[tuple[int, bytes]] = []
    count = 0
    for leaf in leaves:
        count += 1
        node = hashlib.sha256(b"\x00" + leaf).digest()
        level = 0
        while stack and stack[-1][0] == level:
            _, left = stack.pop()
            node = hashlib.sha256(b"\x01" + left + node).digest()
            level += 1
        stack.append((level, node))
    if count == 0:
        return hashlib.sha256(b"").digest()
    # The stack contains the binary decomposition of the tree. Fold right to
    # left, preserving RFC 9162's largest-power-of-two recursive split.
    node = stack.pop()[1]
    while stack:
        _, left = stack.pop()
        node = hashlib.sha256(b"\x01" + left + node).digest()
    return node


def merkle_inclusion_proof(leaves: list[bytes], index: int) -> list[str]:
    if index < 0 or index >= len(leaves):
        raise CertificateError("MERKLE_INDEX_OUT_OF_RANGE")
    level = [hashlib.sha256(b"\x00" + leaf).digest() for leaf in leaves]
    proof = []
    idx = index
    while len(level) > 1:
        sibling = idx ^ 1
        if sibling < len(level):
            proof.append(level[sibling].hex())
        nxt = []
        for i in range(0, len(level), 2):
            if i + 1 < len(level):
                nxt.append(hashlib.sha256(b"\x01" + level[i] + level[i + 1]).digest())
            else:
                nxt.append(level[i])
        idx //= 2
        level = nxt
    return proof


def verify_merkle_inclusion(leaf: bytes, index: int, tree_size: int, proof_hex: list[str], root_hex: str) -> bool:
    if tree_size <= 0 or index < 0 or index >= tree_size:
        return False
    try:
        node = hashlib.sha256(b"\x00" + leaf).digest()
        fn = index
        sn = tree_size - 1
        proof = [bytes.fromhex(p) for p in proof_hex]
        p = 0
        while sn > 0:
            if fn & 1 or fn == sn:
                if p >= len(proof):
                    return False
                node = hashlib.sha256(b"\x01" + proof[p] + node).digest()
                p += 1
                while fn and not (fn & 1):
                    fn >>= 1
                    sn >>= 1
            else:
                if p >= len(proof):
                    return False
                node = hashlib.sha256(b"\x01" + node + proof[p]).digest()
                p += 1
            fn >>= 1
            sn >>= 1
        return p == len(proof) and node.hex() == root_hex
    except Exception:
        return False


def _snapshot_payload(snapshot: dict) -> dict:
    return {k: snapshot[k] for k in (
        "backend", "snapshot_token", "snapshot_clock_time", "read_at",
        "projection_id", "projection_sha256", "manifest_root_sha256", "manifest_records"
    )}


def _policy_payload(decision: dict, query: dict, snapshot: dict, policy_run: dict) -> dict:
    return {
        "decision_id": decision["decision_id"],
        "decision_at": decision["decision_at"],
        "policy_id": decision["policy_id"],
        "policy_version": decision["policy_version"],
        "policy_build_sha256": decision["policy_build_sha256"],
        "query_id": query["query_id"],
        "query_sha256": query["query_sha256"],
        "transform_sha256": query["transform_sha256"],
        "schema_sha256": query["schema_sha256"],
        "snapshot_token": snapshot["snapshot_token"],
        "snapshot_manifest_root_sha256": snapshot["manifest_root_sha256"],
        "solver_run_id": policy_run["solver_run_id"],
        "executed_at": policy_run["executed_at"],
        "input_record_ids": policy_run["input_record_ids"],
        "input_root_sha256": policy_run["input_root_sha256"],
    }


def _assess_records(certificate: dict, record_digests: dict[str, str], snapshot_ids: set[str], consumed_ids: set[str]) -> list[dict]:
    decision_at = _parse_time(certificate["decision"]["decision_at"], "decision.decision_at")
    assessments = []
    for record in sorted(certificate["evidence_records"], key=lambda r: r["record_id"]):
        rid = record["record_id"]
        try:
            occurred = _parse_time(record.get("occurred_at"), f"evidence_records.{rid}.occurred_at")
            observed = _parse_time(record.get("observed_at"), f"evidence_records.{rid}.observed_at")
            committed = _parse_time(record.get("committed_at"), f"evidence_records.{rid}.committed_at")
        except CertificateError:
            time_status = "UNRESOLVED"
            time_reason = "REQUIRED_TIME_MISSING_OR_INVALID"
        else:
            if occurred > decision_at:
                time_status = "EXCLUDED"
                time_reason = "EVENT_AFTER_DECISION"
            elif observed > decision_at or committed > decision_at:
                time_status = "LATER_CORROBORATED"
                time_reason = "OBSERVED_OR_COMMITTED_AFTER_DECISION"
            else:
                time_status = "ELIGIBLE_BY_TIME"
                time_reason = "ALL_REQUIRED_TIMES_AT_OR_BEFORE_DECISION"
        snapshot_status = "PRESENT_IN_DECISION_SNAPSHOT" if rid in snapshot_ids else "ABSENT_FROM_DECISION_SNAPSHOT"
        policy_status = "CONSUMED_BY_POLICY" if rid in consumed_ids else "NOT_CONSUMED_BY_POLICY"
        if policy_status == "CONSUMED_BY_POLICY" and (time_status != "ELIGIBLE_BY_TIME" or snapshot_status != "PRESENT_IN_DECISION_SNAPSHOT"):
            raise CertificateError("POLICY_CONSUMED_INELIGIBLE_OR_ABSENT_RECORD")
        assessments.append({
            "record_id": rid,
            "record_sha256": record_digests[rid],
            "time_status": time_status,
            "time_reason": time_reason,
            "snapshot_status": snapshot_status,
            "policy_status": policy_status,
        })
    return assessments


def verify_certificate(certificate: dict, trust_store: dict) -> dict:
    """Verify canonical digest, snapshot attestation, policy receipt, roots and claims."""
    if certificate.get("schema_version") != CERT_VERSION:
        raise CertificateError("UNSUPPORTED_CERTIFICATE_VERSION")
    required_top = ("certificate_id", "trust_context", "decision", "query", "snapshot", "policy_run", "evidence_records", "record_assessments", "certificate_digest_sha256")
    for key in required_top:
        _required(certificate, key, "certificate")
    decision = certificate["decision"]
    query = certificate["query"]
    snapshot = certificate["snapshot"]
    policy_run = certificate["policy_run"]
    evidence = certificate["evidence_records"]
    if not all(isinstance(x, dict) for x in (decision, query, snapshot, policy_run)) or not isinstance(evidence, list):
        raise CertificateError("INVALID_CERTIFICATE_SHAPE")

    # Bind the certificate to the exact caller-supplied trust bundle. This does
    # not authenticate the bundle's distribution; that remains an external root.
    trust_context = certificate["trust_context"]
    if trust_context.get("trust_store_version") != trust_store.get("trust_store_version"):
        raise CertificateError("TRUST_STORE_VERSION_MISMATCH")
    if trust_context.get("trust_store_sha256") != digest_object(trust_store):
        raise CertificateError("TRUST_STORE_DIGEST_MISMATCH")

    # Canonical digest protects the complete certificate representation.
    digest_body = {k: v for k, v in certificate.items() if k != "certificate_digest_sha256"}
    actual_certificate_digest = digest_object(digest_body)
    if actual_certificate_digest != _require_digest(certificate["certificate_digest_sha256"], "certificate_digest_sha256"):
        raise CertificateError("CERTIFICATE_DIGEST_MISMATCH")

    # Strong required metadata: all hashes are pinned, not empty placeholders.
    for key in ("policy_build_sha256",):
        _require_digest(_required(decision, key, "decision"), f"decision.{key}")
    for key in ("query_sha256", "transform_sha256", "schema_sha256"):
        _require_digest(_required(query, key, "query"), f"query.{key}")
    _parse_time(_required(decision, "decision_at", "decision"), "decision.decision_at")
    snapshot_clock = _parse_time(_required(snapshot, "snapshot_clock_time", "snapshot"), "snapshot.snapshot_clock_time")
    snapshot_read_at = _parse_time(_required(snapshot, "read_at", "snapshot"), "snapshot.read_at")
    if snapshot_clock != _parse_time(decision["decision_at"], "decision.decision_at"):
        raise CertificateError("SNAPSHOT_CLOCK_TIME_MUST_MATCH_DECISION_TIME")

    # Validate candidate record identities and payload digests.
    record_digests: dict[str, str] = {}
    for i, record in enumerate(evidence):
        if not isinstance(record, dict):
            raise CertificateError("INVALID_EVIDENCE_RECORD")
        rid = _required(record, "record_id", f"evidence_records[{i}]")
        if not isinstance(rid, str) or not rid or rid in record_digests:
            raise CertificateError("DUPLICATE_OR_INVALID_EVIDENCE_RECORD_ID")
        _required(record, "payload", f"evidence_records[{i}]")
        _required(record, "policy_input", f"evidence_records[{i}]")
        record_digests[rid] = digest_object(record)

    # Verify complete snapshot manifest root and trusted backend attestation.
    manifest = _required(snapshot, "manifest_records", "snapshot")
    if not isinstance(manifest, list):
        raise CertificateError("INVALID_SNAPSHOT_MANIFEST")
    manifest_by_id = {}
    for i, row in enumerate(manifest):
        if not isinstance(row, dict):
            raise CertificateError("INVALID_SNAPSHOT_MANIFEST_ROW")
        rid = _required(row, "record_id", f"snapshot.manifest_records[{i}]")
        if not isinstance(rid, str) or not rid:
            raise CertificateError("INVALID_SNAPSHOT_RECORD_ID")
        rd = _require_digest(_required(row, "record_sha256", "snapshot.manifest_records"), "snapshot.manifest_records.record_sha256")
        if rid in manifest_by_id:
            raise CertificateError("DUPLICATE_SNAPSHOT_RECORD_ID")
        manifest_by_id[rid] = rd
        if rid in record_digests and record_digests[rid] != rd:
            raise CertificateError("SNAPSHOT_RECORD_DIGEST_MISMATCH")
    root = _manifest_root(manifest)
    if root != _require_digest(snapshot["manifest_root_sha256"], "snapshot.manifest_root_sha256"):
        raise CertificateError("SNAPSHOT_MANIFEST_ROOT_MISMATCH")
    snap_att = _required(snapshot, "attestation", "snapshot")
    snap_payload = SNAPSHOT_DOMAIN + canonical_bytes(_snapshot_payload(snapshot))
    _verify_key_signature(
        trust_store=trust_store,
        key_id=_required(snap_att, "key_id", "snapshot.attestation"),
        role="snapshot_provider",
        signed_at=_required(snap_att, "signed_at", "snapshot.attestation"),
        payload=snap_payload,
        signature_b64=_required(snap_att, "signature_ed25519_b64", "snapshot.attestation"),
    )

    # Verify actual policy-run input root and signed consumer receipt.
    executed_at = _parse_time(_required(policy_run, "executed_at", "policy_run"), "policy_run.executed_at")
    if executed_at != _parse_time(decision["decision_at"], "decision.decision_at"):
        raise CertificateError("POLICY_EXECUTION_TIME_MUST_MATCH_DECISION_TIME")
    if snapshot_read_at > executed_at:
        raise CertificateError("SNAPSHOT_READ_AFTER_POLICY_EXECUTION")
    input_ids = _required(policy_run, "input_record_ids", "policy_run")
    if (not isinstance(input_ids, list) or
        not all(isinstance(rid, str) and rid for rid in input_ids) or
        len(input_ids) != len(set(input_ids))):
        raise CertificateError("DUPLICATE_OR_INVALID_POLICY_INPUT_IDS")
    for rid in input_ids:
        if rid not in record_digests or rid not in manifest_by_id:
            raise CertificateError("POLICY_INPUT_NOT_IN_PINNED_SNAPSHOT")
    evidence_by_id = {r["record_id"]: r for r in evidence}
    input_rows = [{"record_id": rid, "input_sha256": digest_object(evidence_by_id[rid]["policy_input"])} for rid in input_ids]
    input_root = digest_object({"ordered_records": input_rows})
    if input_root != _require_digest(policy_run["input_root_sha256"], "policy_run.input_root_sha256"):
        raise CertificateError("POLICY_INPUT_ROOT_MISMATCH")
    if decision.get("input_root_sha256") != input_root:
        raise CertificateError("DECISION_INPUT_ROOT_MISMATCH")
    if policy_run.get("policy_build_sha256") != decision["policy_build_sha256"]:
        raise CertificateError("POLICY_BUILD_MISMATCH")
    if policy_run.get("snapshot_token") != snapshot.get("snapshot_token"):
        raise CertificateError("POLICY_SNAPSHOT_TOKEN_MISMATCH")
    pol_receipt = _required(policy_run, "receipt", "policy_run")
    policy_signed_at = _parse_time(_required(pol_receipt, "signed_at", "policy_run.receipt"), "policy_run.receipt.signed_at")
    if policy_signed_at < executed_at:
        raise CertificateError("POLICY_RECEIPT_PREDATES_EXECUTION")
    snapshot_signed_at = _parse_time(snap_att["signed_at"], "snapshot.attestation.signed_at")
    if snapshot_signed_at < snapshot_read_at:
        raise CertificateError("SNAPSHOT_ATTESTATION_PREDATES_SNAPSHOT_READ")
    policy_payload = POLICY_DOMAIN + canonical_bytes(_policy_payload(decision, query, snapshot, policy_run))
    _verify_key_signature(
        trust_store=trust_store,
        key_id=_required(pol_receipt, "key_id", "policy_run.receipt"),
        role="policy_runner",
        signed_at=_required(pol_receipt, "signed_at", "policy_run.receipt"),
        payload=policy_payload,
        signature_b64=_required(pol_receipt, "signature_ed25519_b64", "policy_run.receipt"),
    )

    assessments = _assess_records(certificate, record_digests, set(manifest_by_id), set(input_ids))
    if certificate["record_assessments"] != assessments:
        raise CertificateError("RECORD_ASSESSMENTS_MISMATCH")

    # A weaker time-only reconstruction is explicitly named; only this verifier's
    # two signed attestations establish snapshot presence and policy consumption.
    return {
        "verified": True,
        "verification_profile": "SIGNED_SNAPSHOT_AND_POLICY_RECEIPTS_VERIFIED",
        "certificate_digest_sha256": actual_certificate_digest,
        "trust_store_sha256": digest_object(trust_store),
        "snapshot_manifest_root_sha256": root,
        "policy_input_root_sha256": input_root,
        "evidence_record_count": len(evidence),
        "snapshot_record_count": len(manifest),
        "consumed_record_count": len(input_ids),
        "counts": {
            status: sum(1 for a in assessments if a["time_status"] == status)
            for status in ("ELIGIBLE_BY_TIME", "LATER_CORROBORATED", "EXCLUDED", "UNRESOLVED")
        },
        "claim_ceiling": "Verifies signed snapshot and policy input assertions; does not prove human cognition, comprehension, truth of source claims, or moral correctness.",
    }


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--certificate", required=True)
    parser.add_argument("--trust-store", required=True)
    args = parser.parse_args()
    try:
        result = verify_certificate(load_json(args.certificate), load_json(args.trust_store))
        print(json.dumps(result, indent=2, ensure_ascii=False, sort_keys=True))
        return 0
    except CertificateError as exc:
        print(json.dumps({"verified": False, "error": str(exc)}, indent=2), file=sys.stderr)
        return 2


if __name__ == "__main__":
    raise SystemExit(main())
