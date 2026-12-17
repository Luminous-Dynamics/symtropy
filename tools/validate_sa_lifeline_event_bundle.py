"""Fail-closed event-bundle validator for SA-LIFELINE-REPLAY-001."""
from __future__ import annotations
import argparse, hashlib, json, sys
from datetime import datetime
from pathlib import Path

ALLOWED_ROLES = {
    "official_catalog_listing", "secondary_republication", "secondary_event_report",
    "quoted_municipal_spokesperson", "third_party_board_transcription", "third_party_methodology"
}
ALLOWED_PRECISION = {"APPROXIMATE_MINUTE", "REPORTED_TO_MINUTE", "BOARD_PRINTED_MINUTE"}

class BundleError(ValueError):
    pass

def require(ok, message):
    if not ok:
        raise BundleError(message)

def parse_time(obj, label):
    require(isinstance(obj, dict), f"{label}: missing time object")
    require(obj.get("timezone") == "Africa/Johannesburg", f"{label}: timezone mismatch")
    require(obj.get("precision") in ALLOWED_PRECISION, f"{label}: precision missing")
    try:
        t = datetime.fromisoformat(obj["timestamp"])
    except (KeyError, TypeError, ValueError) as exc:
        raise BundleError(f"{label}: invalid ISO timestamp") from exc
    require(t.utcoffset() is not None and t.utcoffset().total_seconds() == 7200,
            f"{label}: expected SAST UTC+02:00")
    return t

def unique_index(items, key, label):
    out = {}
    for item in items:
        value = item.get(key)
        require(isinstance(value, str) and value, f"{label}: missing {key}")
        require(value not in out, f"{label}: duplicate {key} {value}")
        out[value] = item
    return out

def validate(bundle):
    require(bundle.get("schema_version") == "sa-lifeline-event-bundle/0.1", "unsupported schema version")
    require(bundle.get("timezone") == "Africa/Johannesburg", "timezone mismatch")
    require(bundle.get("claim_ceiling") == "PUBLIC_SOURCE_REPORTED_EVENT_AND_ASSET_STATUS_ONLY",
            "claim ceiling cannot be raised")
    sources = unique_index(bundle.get("sources", []), "source_id", "sources")
    events = unique_index(bundle.get("events", []), "event_id", "events")
    claims = unique_index(bundle.get("claims", []), "claim_id", "claims")
    require(len(events) >= 2, "two distinct events required")
    for sid, source in sources.items():
        require(source.get("role") in ALLOWED_ROLES, f"{sid}: invalid source role")
        if source.get("digest_status") == "not_captured":
            require(source.get("sha256") is None, f"{sid}: digest invented for uncaptured bytes")
        elif source.get("digest_status") == "captured":
            require(source.get("capture_status") == "source_bytes_captured", f"{sid}: captured bytes missing")
            digest = source.get("sha256", "")
            require(len(digest) == 64 and all(c in "0123456789abcdef" for c in digest), f"{sid}: invalid SHA-256")
        else:
            raise BundleError(f"{sid}: invalid digest status")
        require(source.get("rights_status") in {"public_citation_only", "review_required", "permission_confirmed"},
                f"{sid}: rights state missing")
        for parent_id in source.get("derived_from", []):
            require(parent_id in sources, f"{sid}: unknown derivation parent")
            require(sources[parent_id].get("source_family_id") == source.get("source_family_id"),
                    f"{sid}: republication incorrectly counted as independent source family")
        if source.get("role") == "secondary_republication":
            require(bool(source.get("derived_from")), f"{sid}: republication requires origin")

    for cid, claim in claims.items():
        sid = claim.get("source_id")
        require(sid in sources, f"{cid}: unknown source")
        source = sources[sid]
        require(claim.get("source_family_id") == source.get("source_family_id"), f"{cid}: source family mismatch")
        require(isinstance(claim.get("limitations"), list) and claim["limitations"], f"{cid}: limitations required")
        require(isinstance(claim.get("scope"), str) and claim["scope"].strip(), f"{cid}: explicit scope required")
        require(isinstance(claim.get("evidence_class"), str) and claim["evidence_class"].strip(), f"{cid}: evidence class required")
        if source.get("capture_status") == "catalog_only":
            require(claim.get("type") == "archive_catalog_claim", f"{cid}: catalog-only source supports catalog claim only")
        if claim.get("type") in {"event_time", "reported_status_observation"}:
            parse_time(claim.get("time"), cid)
        if claim.get("type") == "recovery_expectation":
            exp = claim.get("expectation", {})
            require(exp.get("observed") is False, f"{cid}: expectation cannot be observed")
            require(exp.get("qualifier") in {"approximately", "at_least", "up_to"}, f"{cid}: qualifier required")
        if claim.get("type") == "reported_status_observation":
            require(claim.get("admission") == "REPORTED_ASSET_STATE_ONLY", f"{cid}: board state admission invalid")
            boundary = claim.get("boundary", "").lower()
            require(any(w in boundary for w in ("tower", "reservoir", "pump station")), f"{cid}: asset boundary required")
            limitations = " ".join(claim["limitations"]).lower()
            require("tap" in limitations, f"{cid}: explicit no-tap limitation required")
        if claim.get("type") == "reported_network_association":
            require(claim.get("admission") == "REPORTED_NETWORK_ASSOCIATION_ONLY", f"{cid}: relation admission invalid")
            require(claim.get("value", {}).get("verified_physical_topology") is False, f"{cid}: topology promotion")
        if claim.get("type") == "reported_missingness_summary":
            val = claim.get("value", {})
            require(val.get("no_report_count", 0) > 0, f"{cid}: missingness not represented")
            require(val.get("no_report_imputed_as_normal") is False, f"{cid}: no-report imputed")
        require(claim.get("admission") != "DELIVERED_SERVICE", f"{cid}: public reports cannot prove delivered service")
        require(claim.get("evidence_class") != "MEASURED_HOUSEHOLD_SERVICE", f"{cid}: household measurement absent")

    event_times = {}
    for eid, event in events.items():
        require(event.get("causal_linkage") == "NOT_ESTABLISHED", f"{eid}: causality overclaimed")
        start, restore, expectation = (event.get(k) for k in
            ("start_claim_id", "restore_claim_id", "recovery_expectation_claim_id"))
        require(start in claims and restore in claims and expectation in claims, f"{eid}: claim reference missing")
        require(claims[start].get("type") == "event_time" and claims[restore].get("type") == "event_time",
                f"{eid}: event timestamps must be event-time claims")
        require(claims[expectation].get("type") == "recovery_expectation", f"{eid}: recovery must remain expectation")
        t0, t1 = parse_time(claims[start]["time"], start), parse_time(claims[restore]["time"], restore)
        require(t0 < t1, f"{eid}: restoration precedes start")
        event_times[eid] = (t0, t1, claims[start]["time"]["precision"], claims[restore]["time"]["precision"])

    seq = bundle.get("event_sequence", {})
    order = seq.get("event_ids", [])
    require(seq.get("semantics") == "CHRONOLOGICAL_CO_OCCURRENCE_NOT_CAUSAL_CHAIN", "sequence semantics invalid")
    require(seq.get("causal_linkage") == "NOT_ESTABLISHED", "sequence causality overclaimed")
    require(len(order) == len(set(order)) and set(order) == set(events), "event sequence accounting mismatch")
    require([event_times[e][0] for e in order] == sorted(event_times[e][0] for e in order), "event ordering invalid")
    for left, right in zip(order, order[1:]):
        require(event_times[left][1] < event_times[right][0], "events must remain distinct, not merged")

    accounting = bundle.get("accounting", {})
    require(accounting.get("source_count") == len(sources), "source count mismatch")
    require(accounting.get("event_count") == len(events), "event count mismatch")
    require(accounting.get("claim_count") == len(claims), "claim count mismatch")
    require(accounting.get("tap_level_measurements_included") is False, "tap-level evidence not present")

    families = {}
    for sid, source in sources.items():
        families.setdefault(source["source_family_id"], []).append(sid)
    board = sorted((c for c in claims.values() if c.get("type") == "reported_status_observation"),
                   key=lambda c: c["time"]["timestamp"])
    board_delta = None
    if len(board) >= 2:
        require(board[0].get("subject") == board[1].get("subject"), "board timestamps must refer to same asset")
        ta, tb = parse_time(board[0]["time"], board[0]["claim_id"]), parse_time(board[1]["time"], board[1]["claim_id"])
        board_delta = {"minutes_between_board_records": int((tb-ta).total_seconds()/60),
                       "meaning": "BOARD_TIMESTAMP_DIFFERENCE_ONLY_NOT_CONTINUOUS_TAP_OUTAGE"}
    payload = {
        "bundle_id": bundle.get("bundle_id"), "source_count": len(sources),
        "source_family_count": len(families), "event_count": len(events), "claim_count": len(claims),
        "source_family_members": {k: sorted(v) for k, v in sorted(families.items())},
        "reported_event_time_differences": {
            eid: {"minutes": int((t1-t0).total_seconds()/60),
                  "precision": "APPROXIMATE_REPORTED_TIME_DIFFERENCE"
                    if "APPROXIMATE" in p0 or "APPROXIMATE" in p1 else "REPORTED_TIME_DIFFERENCE"}
            for eid, (t0,t1,p0,p1) in event_times.items()
        },
        "downstream_board_interval": board_delta,
        "causal_linkage": "NOT_ESTABLISHED",
        "tap_level_measurements_included": False,
        "qualification_status": "EVIDENCE_BUNDLE_SEMANTICS_ONLY"
    }
    canonical = json.dumps(payload, sort_keys=True, separators=(",", ":")).encode()
    payload["receipt_sha256"] = hashlib.sha256(canonical).hexdigest()
    return payload

def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("bundle", type=Path)
    ap.add_argument("--out", type=Path)
    args = ap.parse_args()
    try:
        data = json.loads(args.bundle.read_text(encoding="utf-8"))
        receipt = validate(data)
    except (OSError, json.JSONDecodeError, BundleError) as exc:
        print(f"FAIL: {exc}", file=sys.stderr)
        return 2
    rendered = json.dumps(receipt, indent=2, sort_keys=True) + "\n"
    if args.out:
        args.out.write_text(rendered, encoding="utf-8")
    print(rendered, end="")
    return 0

if __name__ == "__main__":
    raise SystemExit(main())
