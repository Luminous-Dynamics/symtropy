#!/usr/bin/env python3
"""Build explicitly synthetic decision-input certificate fixtures for tests/CI."""
from __future__ import annotations
import base64, json, sys
from datetime import datetime
from pathlib import Path
from cryptography.hazmat.primitives import serialization
from cryptography.hazmat.primitives.asymmetric.ed25519 import Ed25519PrivateKey
sys.path.insert(0, str(Path(__file__).resolve().parent))
from decision_input_certificate import (  # noqa: E402
    CERT_VERSION, SNAPSHOT_DOMAIN, POLICY_DOMAIN, canonical_bytes, digest_object,
    merkle_root, _snapshot_payload, _policy_payload, _manifest_root, _assess_records,
)

# Deterministic keys are intentionally public test material. Never use for deployment.
SNAPSHOT_SEED = bytes(range(32))
POLICY_SEED = bytes(range(32, 64))
snapshot_private = Ed25519PrivateKey.from_private_bytes(SNAPSHOT_SEED)
policy_private = Ed25519PrivateKey.from_private_bytes(POLICY_SEED)

def b64(b: bytes) -> str: return base64.b64encode(b).decode("ascii")
def pub(k): return b64(k.public_key().public_bytes(serialization.Encoding.Raw, serialization.PublicFormat.Raw))
def sign(k, domain, payload): return b64(k.sign(domain + canonical_bytes(payload)))

records = [
 {"record_id":"ev-access-001","occurred_at":"2026-09-29T09:10:00+02:00","observed_at":"2026-09-29T09:10:01+02:00","committed_at":"2026-09-29T09:10:02+02:00","payload":{"actor_pseudonym":"actor-a","source_id":"source-water-01","source_version_id":"release-2026-09-28-a1","claim_ids":["claim-pressure-low"],"evidence_kind":"ACCESSED","channel":"secure-portal"},"policy_input":{"actor":"actor-a","source_version_id":"release-2026-09-28-a1","claim_ids":["claim-pressure-low"],"evidence_kind":"ACCESSED"}},
 {"record_id":"ev-late-001","occurred_at":"2026-09-29T10:00:00+02:00","observed_at":"2026-09-29T13:30:00+02:00","committed_at":"2026-09-29T13:31:00+02:00","payload":{"actor_pseudonym":"actor-a","source_id":"source-water-01","source_version_id":"release-2026-09-28-a1","claim_ids":["claim-boil-advice"],"evidence_kind":"ACKNOWLEDGED","channel":"secure-portal"},"policy_input":{"actor":"actor-a","source_version_id":"release-2026-09-28-a1","claim_ids":["claim-boil-advice"],"evidence_kind":"ACKNOWLEDGED"}},
 {"record_id":"ev-future-001","occurred_at":"2026-09-29T15:00:00+02:00","observed_at":"2026-09-29T15:00:01+02:00","committed_at":"2026-09-29T15:00:02+02:00","payload":{"actor_pseudonym":"actor-a","source_id":"source-water-01","source_version_id":"release-2026-09-28-a1","claim_ids":["claim-restoration"],"evidence_kind":"INGESTED","channel":"system"},"policy_input":{"actor":"actor-a","source_version_id":"release-2026-09-28-a1","claim_ids":["claim-restoration"],"evidence_kind":"INGESTED"}},
 {"record_id":"ev-eligible-not-consumed","occurred_at":"2026-09-29T09:30:00+02:00","observed_at":"2026-09-29T09:30:01+02:00","committed_at":"2026-09-29T09:30:02+02:00","payload":{"actor_pseudonym":"actor-a","source_id":"source-water-01","source_version_id":"release-2026-09-28-a1","claim_ids":["claim-pressure-low"],"evidence_kind":"DELIVERY_ACCEPTED","channel":"email"},"policy_input":{"actor":"actor-a","source_version_id":"release-2026-09-28-a1","claim_ids":["claim-pressure-low"],"evidence_kind":"DELIVERY_ACCEPTED"}}
]
record_digests = {r["record_id"]:digest_object(r) for r in records}
# The synthetic database snapshot excludes the late event and future event.
manifest = [{"record_id":rid,"record_sha256":record_digests[rid]} for rid in ["ev-access-001","ev-eligible-not-consumed"]]
snapshot = {
 "backend":"synthetic-xtdb-adapter",
 "snapshot_token":"SYNTHETIC-SNAPSHOT-TOKEN-00017",
 "snapshot_clock_time":"2026-09-29T12:00:00+02:00",
 "read_at":"2026-09-29T11:59:59+02:00",
 "projection_id":"actor-exposure-v0.1",
 "projection_sha256":"a"*64,
 "manifest_records":manifest,
}
snapshot["manifest_root_sha256"]=_manifest_root(manifest)
snapshot["attestation"]={"key_id":"test-snapshot-key","signed_at":"2026-09-29T12:00:04+02:00"}
snapshot["attestation"]["signature_ed25519_b64"]=sign(snapshot_private,SNAPSHOT_DOMAIN,_snapshot_payload(snapshot))

decision = {
 "decision_id":"synthetic-decision-2026-09-29T12-00",
 "decision_at":"2026-09-29T12:00:00+02:00",
 "policy_id":"lifeline-observation-policy",
 "policy_version":"0.1.0",
 "policy_build_sha256":"b"*64,
}
query = {
 "query_id":"actor-exposure-claims-by-actor",
 "query_sha256":"c"*64,
 "transform_sha256":"d"*64,
 "schema_sha256":"e"*64,
}
input_ids=["ev-access-001"]
input_rows=[{"record_id":rid,"input_sha256":digest_object(next(r for r in records if r["record_id"]==rid)["policy_input"])} for rid in input_ids]
input_root=digest_object({"ordered_records":input_rows})
decision["input_root_sha256"]=input_root
policy_run={
 "solver_run_id":"synthetic-policy-run-00017",
 "executed_at":decision["decision_at"],
 "policy_build_sha256":decision["policy_build_sha256"],
 "snapshot_token":snapshot["snapshot_token"],
 "input_record_ids":input_ids,
 "input_root_sha256":input_root,
}
policy_run["receipt"]={"key_id":"test-policy-key","signed_at":"2026-09-29T12:00:05+02:00"}
policy_run["receipt"]["signature_ed25519_b64"]=sign(policy_private,POLICY_DOMAIN,_policy_payload(decision,query,snapshot,policy_run))
cert={
 "schema_version":CERT_VERSION,
 "certificate_id":"synthetic-decision-input-certificate-00017",
 "decision":decision,"query":query,"snapshot":snapshot,"policy_run":policy_run,
 "evidence_records":records,
}
cert["record_assessments"]=_assess_records(cert,record_digests,{r["record_id"] for r in manifest},set(input_ids))
cert["certificate_digest_sha256"]=digest_object(cert)
trust={"trust_store_version":"synthetic-test-trust-store/0.1","keys":[
 {"key_id":"test-snapshot-key","role":"snapshot_provider","public_key_ed25519_b64":pub(snapshot_private),"not_before":"2026-01-01T00:00:00Z","not_after":"2027-01-01T00:00:00Z","revoked_at":None},
 {"key_id":"test-policy-key","role":"policy_runner","public_key_ed25519_b64":pub(policy_private),"not_before":"2026-01-01T00:00:00Z","not_after":"2027-01-01T00:00:00Z","revoked_at":None},
]}
root=Path(__file__).resolve().parents[1]/"fixtures"
root.mkdir(exist_ok=True)
(root/"synthetic-decision-input-certificate.json").write_text(json.dumps(cert,indent=2,ensure_ascii=False)+"\n",encoding="utf-8")
(root/"synthetic-trust-store.json").write_text(json.dumps(trust,indent=2,ensure_ascii=False)+"\n",encoding="utf-8")
print("wrote synthetic certificate and trust store")
