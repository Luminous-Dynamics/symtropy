#!/usr/bin/env python3
"""Reproducible microbenchmark for verification and evidence-root construction.

The 4-record end-to-end verifier benchmark is distinct from the scale-path
component benchmark. Neither compares a live XTDB/Datomic/SQL deployment.
"""
from __future__ import annotations
import json, statistics, sys, time, tracemalloc
from pathlib import Path
ROOT=Path(__file__).resolve().parents[1]
sys.path.insert(0,str(ROOT/"tools"))
from decision_input_certificate import canonical_bytes, digest_object, merkle_root, verify_certificate, load_json

CERT=load_json(ROOT/"fixtures/synthetic-decision-input-certificate.json")
TRUST=load_json(ROOT/"fixtures/synthetic-trust-store.json")

def pct(values,p):
    vals=sorted(values)
    return vals[min(len(vals)-1, max(0, int((len(vals)-1)*p)))]

def full_verify(samples=100):
    for _ in range(10): verify_certificate(CERT,TRUST)
    values=[]
    for _ in range(samples):
        t=time.perf_counter_ns(); verify_certificate(CERT,TRUST); values.append(time.perf_counter_ns()-t)
    return {"samples":samples,"p50_ms":statistics.median(values)/1e6,"p95_ms":pct(values,.95)/1e6,"p99_ms":pct(values,.99)/1e6}

def scale_once(n):
    records=[]
    for i in range(n):
        records.append({
          "record_id":f"record-{i:08d}",
          "occurred_at":"2026-09-29T09:00:00+02:00",
          "observed_at":"2026-09-29T09:00:01+02:00",
          "committed_at":"2026-09-29T09:00:02+02:00",
          "payload":{"claim_id":f"claim-{i%127:03d}","actor":"actor-pseudonym","body_digest":f"{i:064x}"}
        })
    t0=time.perf_counter_ns()
    pairs=[(r["record_id"],digest_object(r)) for r in records]
    manifest=[{"record_id":rid,"record_sha256":digest} for rid,digest in pairs]
    manifest.sort(key=lambda x:x["record_id"])
    root=merkle_root([canonical_bytes(x) for x in manifest]).hex()
    policy_root=digest_object({"ordered_records":manifest[:min(100,n)]})
    elapsed=(time.perf_counter_ns()-t0)/1e6
    return {"records":n,"elapsed_ms":elapsed,"manifest_root_sha256":root,"policy_input_root_sample_sha256":policy_root}

def main():
    results={
      "benchmark_id":"decision-input-certificate-v0.1-local-2026-12-18",
      "python":sys.version.split()[0],
      "end_to_end_verifier_small_fixture":full_verify(100),
      "scale_components_single_pass":[scale_once(n) for n in (100,1000,10000,100000)],
      "scope":"The end-to-end verifier distribution is for the four-record synthetic certificate. Scale rows measure canonical per-record hashing, sorting, RFC9162-style manifest Merkle-root construction and a capped 100-record policy-root sample. No live storage backend, signature service, network, concurrency, or vendor baseline is included. Single-pass scale timings are not p95.",
    }
    out=ROOT/"benchmarks"/"LOCAL_BENCHMARK_2026-12-18.json"
    out.write_text(json.dumps(results,indent=2)+"\n",encoding="utf-8")
    print(json.dumps(results,indent=2))
if __name__=="__main__":main()
