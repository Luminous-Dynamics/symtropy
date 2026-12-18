#!/usr/bin/env python3
"""Build an actor-specific evidence-exposure view with bitemporal cutoffs.

This records evidence of delivery/ingestion/access/acknowledgement/attestation.
It never infers cognition, comprehension, intention, or actual reading.
Standard-library only.
"""
from __future__ import annotations

import argparse
import hashlib
import json
import re
import sys
from datetime import datetime, timezone
from pathlib import Path
from typing import Any

LEDGER_SCHEMA = "sa-lifeline-actor-exposure-ledger/0.1"
OUTPUT_SCHEMA = "sa-lifeline-actor-exposure-frontier/0.1"
HEX64 = re.compile(r"^[0-9a-f]{64}$")
EVENT_EVIDENCE_CLASS = {
    "DELIVERY_ACCEPTED": "VERIFIED_TRANSPORT_RECEIPT",
    "INGESTED": "VERIFIED_SYSTEM_INGESTION_RECORD",
    "ACCESSED": "VERIFIED_ACCESS_TELEMETRY",
    "ACKNOWLEDGED": "VERIFIED_ACTOR_ACKNOWLEDGEMENT",
    "ATTESTED_KNOWN": "VERIFIED_ACTOR_ATTESTATION",
}
EXPOSURE_KEYS = {
    "DELIVERY_ACCEPTED": "delivery_accepted_event_ids",
    "INGESTED": "ingestion_event_ids",
    "ACCESSED": "access_event_ids",
    "ACKNOWLEDGED": "acknowledgement_event_ids",
    "ATTESTED_KNOWN": "attestation_event_ids",
}


class ExposureError(ValueError):
    """Malformed or inconsistent actor-exposure input."""


def require(ok: bool, message: str) -> None:
    if not ok:
        raise ExposureError(message)


def canonical_json(value: Any) -> bytes:
    return json.dumps(value, sort_keys=True, separators=(",", ":"), ensure_ascii=False).encode("utf-8")


def digest(value: Any) -> str:
    return hashlib.sha256(canonical_json(value)).hexdigest()


def parse_instant(value: str, label: str) -> datetime:
    require(isinstance(value, str) and value, f"{label}: timestamp missing")
    try:
        parsed = datetime.fromisoformat(value)
    except ValueError as exc:
        raise ExposureError(f"{label}: invalid ISO-8601 timestamp") from exc
    require(parsed.tzinfo is not None and parsed.utcoffset() is not None,
            f"{label}: timestamp must carry an explicit UTC offset")
    return parsed.astimezone(timezone.utc)


def validate_window(window: Any, label: str) -> tuple[datetime | None, datetime | None, str]:
    require(isinstance(window, dict), f"{label}: time window missing")
    precision = window.get("precision")
    require(precision in {"EXACT", "INTERVAL", "UNKNOWN"}, f"{label}: invalid precision")
    if precision == "UNKNOWN":
        require(window.get("earliest") is None and window.get("latest") is None,
                f"{label}: UNKNOWN window cannot carry inferred timestamps")
        return None, None, precision
    earliest = parse_instant(window.get("earliest"), f"{label}.earliest")
    latest = parse_instant(window.get("latest"), f"{label}.latest")
    require(earliest <= latest, f"{label}: earliest is after latest")
    if precision == "EXACT":
        require(earliest == latest, f"{label}: EXACT requires equal earliest/latest")
    return earliest, latest, precision


def time_disposition(window: dict, cutoff: datetime, label: str) -> str:
    earliest, latest, precision = validate_window(window, label)
    if precision == "UNKNOWN":
        return "TIME_UNKNOWN"
    assert earliest is not None and latest is not None
    if latest <= cutoff:
        return "BY_CUTOFF"
    if earliest > cutoff:
        return "AFTER_CUTOFF"
    return "OVERLAPS_CUTOFF"


def validate_public_frontier(frontier: dict) -> tuple[dict[str, dict], dict[str, dict]]:
    require(isinstance(frontier, dict), "public frontier must be an object")
    require(frontier.get("schema_version") == "sa-lifeline-observable-frontier/0.1",
            "unsupported public frontier schema")
    require(isinstance(frontier.get("bundle_id"), str) and frontier["bundle_id"],
            "public frontier bundle_id missing")
    require(isinstance(frontier.get("observable_history_id"), str)
            and HEX64.fullmatch(frontier["observable_history_id"]),
            "public frontier observable_history_id invalid")
    sources = {}
    for row in frontier.get("source_dispositions", []):
        sid = row.get("source_id")
        require(isinstance(sid, str) and sid and sid not in sources, "duplicate/missing source disposition")
        require(isinstance(row.get("source_version_id"), str) and row["source_version_id"],
                f"{sid}: source_version_id missing")
        sources[sid] = row
    require(bool(sources), "public frontier has no source dispositions")
    claims: dict[str, dict] = {}
    for row in frontier.get("visible_claims", []):
        cid = row.get("claim_id")
        require(isinstance(cid, str) and cid and cid not in claims, "duplicate/missing visible claim")
        claims[cid] = {"source_id": row.get("source_id"), "source_version_id": row.get("source_version_id"),
                       "visibility": "PUBLICLY_AVAILABLE_BY"}
    for row in frontier.get("excluded_claims", []):
        cid = row.get("claim_id")
        require(isinstance(cid, str) and cid and cid not in claims, "duplicate/missing excluded claim")
        claims[cid] = {"source_id": row.get("source_id"), "source_version_id": None,
                       "visibility": row.get("reason", "UNKNOWN")}
    for cid, row in claims.items():
        sid = row["source_id"]
        require(sid in sources, f"{cid}: source has no disposition")
        row["source_version_id"] = sources[sid]["source_version_id"]
    return sources, claims


def validate_ledger(ledger: dict, frontier: dict) -> tuple[dict[str, dict], dict[str, dict], dict[str, dict]]:
    require(isinstance(ledger, dict), "ledger must be an object")
    require(ledger.get("schema_version") == LEDGER_SCHEMA, "unsupported actor-exposure ledger schema")
    require(ledger.get("bundle_id") == frontier.get("bundle_id"), "ledger/public frontier bundle mismatch")
    actors = {}
    actor_rows = ledger.get("actors")
    event_rows = ledger.get("events")
    require(isinstance(actor_rows, list), "ledger actors must be an array")
    require(isinstance(event_rows, list), "ledger events must be an array")
    for actor in actor_rows:
        require(isinstance(actor, dict), "actor record must be an object")
        aid = actor.get("actor_id")
        require(isinstance(aid, str) and aid and aid not in actors, "duplicate/missing actor_id")
        require(actor.get("subject_kind") in {"HUMAN", "SYSTEM_ENDPOINT", "SERVICE_ACCOUNT", "SHARED_MAILBOX"},
                f"{aid}: invalid subject_kind")
        require(actor.get("identity_resolution") in {"VERIFIED", "UNRESOLVED", "REJECTED"},
                f"{aid}: invalid identity_resolution")
        actors[aid] = actor
    require(bool(actors), "ledger has no actors")
    events = {}
    source_index, claim_index = validate_public_frontier(frontier)
    for event in event_rows:
        require(isinstance(event, dict), "exposure event must be an object")
        eid = event.get("event_id")
        require(isinstance(eid, str) and eid and eid not in events, "duplicate/missing event_id")
        aid = event.get("actor_id")
        require(aid in actors, f"{eid}: unknown actor_id")
        require(event.get("event_kind") in set(EVENT_EVIDENCE_CLASS) | {"ACCESS_REVOKED"},
                f"{eid}: invalid event_kind")
        sid = event.get("source_id")
        require(sid in source_index, f"{eid}: unknown source_id")
        require(event.get("source_version_id") == source_index[sid]["source_version_id"],
                f"{eid}: source-version mismatch")
        claim_ids = event.get("claim_ids")
        require(isinstance(claim_ids, list) and claim_ids, f"{eid}: claim_ids must be non-empty")
        require(all(isinstance(cid, str) and cid for cid in claim_ids), f"{eid}: claim ids must be non-empty strings")
        require(len(claim_ids) == len(set(claim_ids)), f"{eid}: duplicate claim id")
        for cid in claim_ids:
            require(cid in claim_index, f"{eid}: unknown claim_id {cid}")
            require(claim_index[cid]["source_id"] == sid, f"{eid}: claim/source mismatch for {cid}")
        require(isinstance(event.get("channel"), str) and event["channel"].strip(),
                f"{eid}: channel missing")
        validate_window(event.get("occurred_time"), f"{eid}.occurred_time")
        validate_window(event.get("recorded_time"), f"{eid}.recorded_time")
        require(event.get("verification_status") in {"VERIFIED", "UNVERIFIED", "REJECTED"},
                f"{eid}: invalid verification_status")
        require(event.get("identity_resolution") in {"VERIFIED", "UNRESOLVED", "REJECTED"},
                f"{eid}: invalid event identity_resolution")
        if event.get("verification_status") == "VERIFIED":
            expected_class = EVENT_EVIDENCE_CLASS.get(event["event_kind"])
            if expected_class:
                require(event.get("evidence_class") == expected_class,
                        f"{eid}: evidence class does not match event kind")
            else:
                require(event.get("evidence_class") == "VERIFIED_ACCESS_REVOCATION",
                        f"{eid}: revocation evidence class mismatch")
            proof = event.get("evidence_proof", {})
            require(isinstance(proof, dict), f"{eid}: evidence_proof missing")
            require(isinstance(proof.get("evidence_digest"), str) and HEX64.fullmatch(proof["evidence_digest"]),
                    f"{eid}: verified event requires SHA-256 evidence digest")
            require(isinstance(proof.get("verifier_profile_id"), str) and proof["verifier_profile_id"].strip(),
                    f"{eid}: verified event requires verifier profile")
        events[eid] = event
    return actors, events, claim_index


def build_actor_frontier(public_frontier: dict, ledger: dict, actor_id: str,
                         decision_at: str, audit_as_of: str) -> dict:
    sources, claims = validate_public_frontier(public_frontier)
    actors, events, claim_index = validate_ledger(ledger, public_frontier)
    require(actor_id in actors, "requested actor_id is unknown")
    decision = parse_instant(decision_at, "decision_at")
    audit = parse_instant(audit_as_of, "audit_as_of")
    if public_frontier.get("decision_at") is not None:
        frontier_decision = parse_instant(public_frontier["decision_at"], "public_frontier.decision_at")
        require(frontier_decision == decision,
                "public frontier decision_at must match actor frontier decision_at")
    require(audit >= decision, "audit_as_of must be at or after decision_at")
    mode = "ONLINE_AS_KNOWN" if audit == decision else "RETROSPECTIVE_RECONSTRUCTION"

    qualified: list[dict] = []
    excluded: list[dict] = []
    for eid in sorted(events):
        event = events[eid]
        if event["actor_id"] != actor_id:
            continue
        rec_state = time_disposition(event["recorded_time"], audit, f"{eid}.recorded_time")
        if rec_state != "BY_CUTOFF":
            excluded.append({"event_id": eid, "reason": {
                "AFTER_CUTOFF": "NOT_RECORDED_AS_OF_AUDIT_CUTOFF",
                "OVERLAPS_CUTOFF": "AUDIT_RECORD_TIME_UNRESOLVED",
                "TIME_UNKNOWN": "AUDIT_RECORD_TIME_UNKNOWN",
            }[rec_state]})
            continue
        occ_state = time_disposition(event["occurred_time"], decision, f"{eid}.occurred_time")
        if occ_state != "BY_CUTOFF":
            excluded.append({"event_id": eid, "reason": {
                "AFTER_CUTOFF": "NOT_OCCURRED_BY_DECISION_TIME",
                "OVERLAPS_CUTOFF": "OCCURRENCE_TIME_UNRESOLVED",
                "TIME_UNKNOWN": "OCCURRENCE_TIME_UNKNOWN",
            }[occ_state]})
            continue
        if event["verification_status"] != "VERIFIED":
            excluded.append({"event_id": eid, "reason": f"EVIDENCE_{event['verification_status']}"})
            continue
        actor = actors[actor_id]
        if actor["identity_resolution"] != "VERIFIED" or event["identity_resolution"] != "VERIFIED":
            excluded.append({"event_id": eid, "reason": "ACTOR_IDENTITY_UNRESOLVED_OR_REJECTED"})
            continue
        proof = event["evidence_proof"]
        record_relation = time_disposition(event["recorded_time"], decision, f"{eid}.recorded_time")
        qualified.append({
            "event_id": eid,
            "actor_id": actor_id,
            "subject_kind": actor["subject_kind"],
            "source_id": event["source_id"],
            "source_version_id": event["source_version_id"],
            "claim_ids": sorted(event["claim_ids"]),
            "event_kind": event["event_kind"],
            "channel": event["channel"],
            "evidence_class": event["evidence_class"],
            "verification_status": "VERIFIED",
            "identity_resolution": "VERIFIED",
            "occurred_time": event["occurred_time"],
            "recorded_time": event["recorded_time"],
            "recorded_time_relation_to_decision": record_relation,
            "online_available_at_decision": record_relation == "BY_CUTOFF",
            "recorded_after_decision": record_relation == "AFTER_CUTOFF",
            "recording_time_overlaps_decision": record_relation == "OVERLAPS_CUTOFF",
            "evidence_digest": proof["evidence_digest"],
            "verifier_profile_id": proof["verifier_profile_id"],
        })

    def exposure_rows(selected_events: list[dict]) -> dict[str, dict]:
        result: dict[str, dict] = {}
        for exposure_event in selected_events:
            for cid in exposure_event["claim_ids"]:
                row = result.setdefault(cid, {
                    "claim_id": cid,
                    "source_id": exposure_event["source_id"],
                    "source_version_id": exposure_event["source_version_id"],
                    "public_visibility_at_decision": claim_index[cid]["visibility"],
                    "delivery_accepted_event_ids": [],
                    "ingestion_event_ids": [],
                    "access_event_ids": [],
                    "acknowledgement_event_ids": [],
                    "attestation_event_ids": [],
                    "access_revocation_event_ids": [],
                })
                key = EXPOSURE_KEYS.get(exposure_event["event_kind"])
                if key:
                    row[key].append(exposure_event["event_id"])
                elif exposure_event["event_kind"] == "ACCESS_REVOKED":
                    row["access_revocation_event_ids"].append(exposure_event["event_id"])
        for row in result.values():
            for key in row:
                if key.endswith("event_ids"):
                    row[key].sort()
        return result

    decision_time_events = [event for event in qualified if event["online_available_at_decision"]]
    late_corroboration = [event for event in qualified if event["recorded_after_decision"]]
    ambiguous_recording_events = [event for event in qualified if event["recording_time_overlaps_decision"]]
    all_by_claim = exposure_rows(qualified)
    decision_by_claim = exposure_rows(decision_time_events)

    def stable_event(event: dict) -> dict:
        query_fields = {
            "recorded_time_relation_to_decision", "online_available_at_decision",
            "recorded_after_decision", "recording_time_overlaps_decision",
        }
        return {k: v for k, v in event.items() if k not in query_fields}

    def stable_claim_rows(rows: dict[str, dict]) -> list[dict]:
        return [
            {k: v for k, v in rows[cid].items() if k != "public_visibility_at_decision"}
            for cid in sorted(rows)
        ]

    # Audit-supported identity includes later-corroborating records in a retrospective query.
    exposure_id = digest({
        "bundle_id": public_frontier["bundle_id"],
        "actor_id": actor_id,
        "qualified_events": [stable_event(event) for event in qualified],
        "claim_exposure": stable_claim_rows(all_by_claim),
    })
    # This second ID is the only actor-evidence key safe to feed into a historical
    # online decision replay: it excludes records not yet present in the audit system at decision_at.
    decision_exposure_id = digest({
        "bundle_id": public_frontier["bundle_id"],
        "actor_id": actor_id,
        "qualified_events": [stable_event(event) for event in decision_time_events],
        "claim_exposure": stable_claim_rows(decision_by_claim),
    })
    output = {
        "schema_version": OUTPUT_SCHEMA,
        "bundle_id": public_frontier["bundle_id"],
        "actor_id": actor_id,
        "subject_kind": actors[actor_id]["subject_kind"],
        "decision_at": decision.isoformat(),
        "audit_as_of": audit.isoformat(),
        "query_mode": mode,
        "public_observable_history_id": public_frontier["observable_history_id"],
        "actor_receipt_or_cognition_inferred": False,
        "comprehension_inferred": False,
        "qualified_event_count": len(qualified),
        "decision_time_qualified_event_count": len(decision_time_events),
        "late_corroboration_event_count": len(late_corroboration),
        "ambiguous_recording_time_event_count": len(ambiguous_recording_events),
        "excluded_event_count": len(excluded),
        "unexposed_claim_ids": sorted(set(claim_index) - set(all_by_claim)),
        "decision_time_unexposed_claim_ids": sorted(set(claim_index) - set(decision_by_claim)),
        "qualified_events": qualified,
        "decision_time_observable_events": decision_time_events,
        "retrospective_late_corroboration": late_corroboration,
        "recording_time_ambiguous_events": ambiguous_recording_events,
        "excluded_events": excluded,
        "claim_exposure": [all_by_claim[k] for k in sorted(all_by_claim)],
        "decision_time_claim_exposure": [decision_by_claim[k] for k in sorted(decision_by_claim)],
        "actor_exposure_id": exposure_id,
        "decision_time_observable_exposure_id": decision_exposure_id,
        "audit_receipt_sha256": digest({
            "bundle_id": public_frontier["bundle_id"], "actor_id": actor_id,
            "decision_at": decision.isoformat(), "audit_as_of": audit.isoformat(),
            "query_mode": mode, "actor_exposure_id": exposure_id,
            "decision_time_observable_exposure_id": decision_exposure_id,
            "excluded_events": excluded,
        }),
    }
    return output


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--public-frontier", required=True, type=Path)
    parser.add_argument("--ledger", required=True, type=Path)
    parser.add_argument("--actor-id", required=True)
    parser.add_argument("--decision-at", required=True)
    parser.add_argument("--audit-as-of", required=True)
    parser.add_argument("--out", type=Path)
    args = parser.parse_args()
    try:
        public = json.loads(args.public_frontier.read_text(encoding="utf-8"))
        ledger = json.loads(args.ledger.read_text(encoding="utf-8"))
        output = build_actor_frontier(public, ledger, args.actor_id, args.decision_at, args.audit_as_of)
    except (OSError, json.JSONDecodeError, ExposureError) as exc:
        print(f"ERROR: {exc}", file=sys.stderr)
        return 2
    text = json.dumps(output, indent=2, sort_keys=True, ensure_ascii=False) + "\n"
    if args.out:
        args.out.parent.mkdir(parents=True, exist_ok=True)
        args.out.write_text(text, encoding="utf-8")
    else:
        print(text, end="")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
