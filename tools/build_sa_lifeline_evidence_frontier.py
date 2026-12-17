#!/usr/bin/env python3
"""Build a conservative decision-time evidence frontier for SA lifeline replay.

Standard-library only. Public publication availability is not proof that a
particular operator, authority, or decision-maker actually received or used a
source. Unknown or same-day date-only availability fails closed.
"""
from __future__ import annotations

import argparse
import hashlib
import json
import sys
from datetime import date, datetime, time, timedelta, timezone
from pathlib import Path
from zoneinfo import ZoneInfo, ZoneInfoNotFoundError

SCHEMA_VERSION = "sa-lifeline-source-availability/0.1"
FRONTIER_SCHEMA_VERSION = "sa-lifeline-observable-frontier/0.1"
ALLOWED_PUBLICATION_STATUS = {"DATE_ONLY", "UNKNOWN"}
SEMANTIC_ROLES = {
    "archive_catalog_claim": "CATALOG_ONLY",
    "event_time": "REPORTED_EVENT_TIME_NOT_INSTRUMENTED_STATE",
    "recovery_expectation": "EXPECTATION_NOT_OBSERVED_RECOVERY",
    "affected_system_list": "REPORTED_SCOPE_NOT_VERIFIED_HOUSEHOLD_FOOTPRINT",
    "reported_status_observation": "REPORTED_ASSET_STATUS_NOT_TAP_MEASUREMENT",
    "reported_network_association": "REPORTED_ASSOCIATION_NOT_VERIFIED_TOPOLOGY",
    "reported_missingness_summary": "MISSINGNESS_NOT_NORMAL_AVAILABILITY",
}


class FrontierError(ValueError):
    """Raised when source availability or bundle semantics are malformed."""


def _require(condition: bool, message: str) -> None:
    if not condition:
        raise FrontierError(message)


def canonical_json(value: object) -> bytes:
    return json.dumps(value, sort_keys=True, separators=(",", ":"), ensure_ascii=False).encode("utf-8")


def sha256_json(value: object) -> str:
    return hashlib.sha256(canonical_json(value)).hexdigest()


def parse_decision_time(value: str, timezone_name: str) -> datetime:
    try:
        parsed = datetime.fromisoformat(value)
        zone = ZoneInfo(timezone_name)
    except (TypeError, ValueError, ZoneInfoNotFoundError) as exc:
        raise FrontierError("decision time or timezone is invalid") from exc
    _require(parsed.tzinfo is not None and parsed.utcoffset() is not None,
             "decision time must include an explicit UTC offset")
    local = parsed.astimezone(zone)
    _require(local.utcoffset() == parsed.utcoffset(),
             "decision time offset does not match declared bundle timezone")
    return local


def date_only_window(published_date: str, timezone_name: str) -> tuple[datetime, datetime]:
    try:
        day = date.fromisoformat(published_date)
        zone = ZoneInfo(timezone_name)
    except (TypeError, ValueError, ZoneInfoNotFoundError) as exc:
        raise FrontierError(f"invalid publication date/timezone: {published_date!r}") from exc
    lower = datetime.combine(day, time.min, tzinfo=zone)
    upper = datetime.combine(day + timedelta(days=1), time.min, tzinfo=zone)
    return lower, upper


def _validate_bundle(bundle: dict) -> tuple[dict[str, dict], dict[str, dict]]:
    _require(isinstance(bundle, dict), "bundle must be an object")
    _require(isinstance(bundle.get("bundle_id"), str) and bundle["bundle_id"], "bundle_id missing")
    _require(bundle.get("timezone") == "Africa/Johannesburg", "unexpected bundle timezone")
    sources = bundle.get("sources")
    claims = bundle.get("claims")
    _require(isinstance(sources, list) and sources, "bundle sources must be a non-empty array")
    _require(isinstance(claims, list), "bundle claims must be an array")
    source_index: dict[str, dict] = {}
    for source in sources:
        _require(isinstance(source, dict), "source record must be an object")
        sid = source.get("source_id")
        _require(isinstance(sid, str) and sid, "source_id missing")
        _require(sid not in source_index, f"duplicate source_id: {sid}")
        _require(isinstance(source.get("source_family_id"), str) and source["source_family_id"],
                 f"{sid}: source_family_id missing")
        source_index[sid] = source
    claim_index: dict[str, dict] = {}
    for claim in claims:
        _require(isinstance(claim, dict), "claim record must be an object")
        cid = claim.get("claim_id")
        _require(isinstance(cid, str) and cid, "claim_id missing")
        _require(cid not in claim_index, f"duplicate claim_id: {cid}")
        sid = claim.get("source_id")
        _require(sid in source_index, f"{cid}: unknown source_id")
        _require(claim.get("source_family_id") == source_index[sid]["source_family_id"],
                 f"{cid}: source-family mismatch")
        _require(isinstance(claim.get("type"), str) and claim["type"], f"{cid}: claim type missing")
        _require(isinstance(claim.get("evidence_class"), str) and claim["evidence_class"],
                 f"{cid}: evidence class missing")
        _require(isinstance(claim.get("limitations"), list) and claim["limitations"],
                 f"{cid}: limitations missing")
        claim_index[cid] = claim
    return source_index, claim_index


def _validate_manifest(bundle: dict, manifest: dict, source_index: dict[str, dict]) -> dict[str, dict]:
    _require(isinstance(manifest, dict), "manifest must be an object")
    _require(manifest.get("schema_version") == SCHEMA_VERSION, "unsupported manifest schema")
    _require(manifest.get("bundle_id") == bundle.get("bundle_id"), "manifest bundle_id mismatch")
    _require(manifest.get("timezone") == bundle.get("timezone"), "manifest timezone mismatch")
    _require(manifest.get("availability_basis") == "PUBLICATION_DATE_ONLY_OR_UNKNOWN",
             "unsupported availability basis")
    _require(manifest.get("actor_receipt_claimed") is False,
             "public availability cannot assert actual actor receipt")
    records = manifest.get("sources")
    _require(isinstance(records, list), "manifest sources must be an array")
    manifest_index: dict[str, dict] = {}
    for record in records:
        _require(isinstance(record, dict), "manifest source record must be an object")
        sid = record.get("source_id")
        _require(isinstance(sid, str) and sid, "manifest source_id missing")
        _require(sid not in manifest_index, f"duplicate manifest source_id: {sid}")
        _require(sid in source_index, f"manifest contains unknown source_id: {sid}")
        _require(record.get("source_family_id") == source_index[sid]["source_family_id"],
                 f"{sid}: manifest source-family mismatch")
        version_id = record.get("source_version_id")
        _require(isinstance(version_id, str) and version_id.strip(),
                 f"{sid}: source_version_id missing")
        status = record.get("publication_status")
        _require(status in ALLOWED_PUBLICATION_STATUS, f"{sid}: invalid publication_status")
        _require(isinstance(record.get("basis_url"), str) and record["basis_url"].startswith("https://"),
                 f"{sid}: basis_url missing")
        _require(isinstance(record.get("basis_locator"), str) and record["basis_locator"].strip(),
                 f"{sid}: basis_locator missing")
        _require(isinstance(record.get("limitations"), list) and record["limitations"],
                 f"{sid}: availability limitations missing")
        if status == "DATE_ONLY":
            _require(isinstance(record.get("published_date"), str), f"{sid}: published_date missing")
            # Parse now so malformed dates fail before any frontier is built.
            date_only_window(record["published_date"], bundle["timezone"])
        else:
            _require(record.get("published_date") is None,
                     f"{sid}: UNKNOWN publication must not carry an inferred date")
        manifest_index[sid] = record
    # Later observations of a mutable publisher URL are supplemental revisions.
    # They must never be silently substituted for a source version pinned by the bundle.
    supplemental = manifest.get("superseding_revisions", [])
    _require(isinstance(supplemental, list), "superseding_revisions must be an array")
    for revision in supplemental:
        _require(isinstance(revision, dict), "supplemental revision must be an object")
        sid = revision.get("source_id")
        _require(sid in source_index, "supplemental revision references unknown source")
        _require(revision.get("source_family_id") == source_index[sid]["source_family_id"],
                 f"{sid}: supplemental revision source-family mismatch")
        _require(isinstance(revision.get("source_version_id"), str) and revision["source_version_id"].strip(),
                 f"{sid}: supplemental revision version id missing")
        _require(revision["source_version_id"] != manifest_index[sid]["source_version_id"],
                 f"{sid}: supplemental revision reuses pinned source_version_id")
        if manifest_index[sid]["publication_status"] == "DATE_ONLY":
            _require(revision["published_date"] >= manifest_index[sid]["published_date"],
                     f"{sid}: supplemental revision predates pinned source version")
        _require(revision.get("binding_status") == "SUPPLEMENTAL_REVISION_NOT_BOUND_TO_FROZEN_BUNDLE_CLAIMS",
                 f"{sid}: supplemental revision must remain unbound to frozen claims")
        _require(isinstance(revision.get("published_date"), str),
                 f"{sid}: supplemental revision publication date missing")
        date_only_window(revision["published_date"], bundle["timezone"])
        _require(isinstance(revision.get("limitations"), list) and revision["limitations"],
                 f"{sid}: supplemental revision limitations missing")
    _require(set(manifest_index) == set(source_index),
             "manifest must contain exactly one availability record for every bundle source")
    return manifest_index


def _disposition(record: dict, decision_time: datetime, timezone_name: str) -> tuple[str, dict | None]:
    if record["publication_status"] == "UNKNOWN":
        return "AVAILABILITY_UNKNOWN", None
    lower, upper = date_only_window(record["published_date"], timezone_name)
    window = {"lower_inclusive": lower.isoformat(), "upper_exclusive": upper.isoformat(),
              "precision": "DATE_ONLY"}
    if decision_time < lower:
        return "NOT_YET_PUBLIC", window
    if decision_time >= upper:
        return "PUBLICLY_AVAILABLE_BY", window
    return "PUBLICATION_TIME_UNRESOLVED", window


def build_frontier(bundle: dict, manifest: dict, decision_at: str) -> dict:
    source_index, claim_index = _validate_bundle(bundle)
    manifest_index = _validate_manifest(bundle, manifest, source_index)
    decision_time = parse_decision_time(decision_at, bundle["timezone"])
    timezone_name = bundle["timezone"]

    dispositions: list[dict] = []
    source_status: dict[str, str] = {}
    visible_source_ids: set[str] = set()
    for sid in sorted(source_index):
        record = manifest_index[sid]
        status, window = _disposition(record, decision_time, timezone_name)
        source_status[sid] = status
        if status == "PUBLICLY_AVAILABLE_BY":
            visible_source_ids.add(sid)
        dispositions.append({
            "source_id": sid,
            "source_family_id": source_index[sid]["source_family_id"],
            "source_version_id": record["source_version_id"],
            "publication_status": record["publication_status"],
            "published_date": record.get("published_date"),
            "availability_disposition": status,
            "publication_window": window,
            "basis_url": record["basis_url"],
            "basis_locator": record["basis_locator"],
        })

    visible_claims: list[dict] = []
    excluded_claims: list[dict] = []
    for cid in sorted(claim_index):
        claim = claim_index[cid]
        sid = claim["source_id"]
        status = source_status[sid]
        if status != "PUBLICLY_AVAILABLE_BY":
            excluded_claims.append({"claim_id": cid, "source_id": sid, "reason": status})
            continue
        semantic_role = SEMANTIC_ROLES.get(claim["type"], "SOURCE_CLAIM_TYPE_PRESERVED")
        visible_claims.append({
            "claim_id": cid,
            "source_id": sid,
            "source_family_id": claim["source_family_id"],
            "source_version_id": manifest_index[sid]["source_version_id"],
            "claim_type": claim["type"],
            "admission": claim.get("admission"),
            "evidence_class": claim["evidence_class"],
            "scope": claim.get("scope"),
            "boundary": claim.get("boundary"),
            "limitations": claim["limitations"],
            "valid_or_observation_time": claim.get("time"),
            "expectation": claim.get("expectation"),
            "value": claim.get("value"),
            "epistemic_role": semantic_role,
            "source_publication": {
                "status": manifest_index[sid]["publication_status"],
                "published_date": manifest_index[sid].get("published_date"),
                "basis_url": manifest_index[sid]["basis_url"],
            },
        })

    # The observable ID deliberately excludes decision_at and every hidden-world/model label.
    # It represents only the visible evidence and its declared source-family lineage.
    observable_payload = {
        "bundle_id": bundle["bundle_id"],
        "claims": visible_claims,
    }
    observable_history_id = sha256_json(observable_payload)
    visible_families = sorted({claim["source_family_id"] for claim in visible_claims})
    result = {
        "schema_version": FRONTIER_SCHEMA_VERSION,
        "bundle_id": bundle["bundle_id"],
        "decision_at": decision_time.isoformat(),
        "availability_basis": "PUBLIC_PUBLICATION_WINDOW_ONLY",
        "actor_receipt_or_use_established": False,
        "hidden_world_or_model_labels_included": False,
        "claim_semantics_preserved": True,
        "physical_state_reconstruction_performed": False,
        "causal_inference_performed": False,
        "source_dispositions": dispositions,
        "supplemental_revisions_not_bound_to_frozen_claims": manifest.get("superseding_revisions", []),
        "visible_source_ids": sorted(visible_source_ids),
        "visible_source_family_ids": visible_families,
        "visible_source_family_count": len(visible_families),
        "visible_claims": visible_claims,
        "excluded_claims": excluded_claims,
        "observable_history_id": observable_history_id,
    }
    result["frontier_sha256"] = sha256_json(result)
    return result


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--bundle", required=True, type=Path)
    parser.add_argument("--availability", required=True, type=Path)
    parser.add_argument("--decision-at", required=True)
    parser.add_argument("--out", type=Path)
    args = parser.parse_args()
    try:
        bundle = json.loads(args.bundle.read_text(encoding="utf-8"))
        manifest = json.loads(args.availability.read_text(encoding="utf-8"))
        result = build_frontier(bundle, manifest, args.decision_at)
    except (OSError, json.JSONDecodeError, FrontierError) as exc:
        print(f"ERROR: {exc}", file=sys.stderr)
        return 2
    encoded = json.dumps(result, indent=2, sort_keys=True, ensure_ascii=False) + "\n"
    if args.out:
        args.out.parent.mkdir(parents=True, exist_ok=True)
        args.out.write_text(encoded, encoding="utf-8")
    else:
        print(encoded, end="")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
