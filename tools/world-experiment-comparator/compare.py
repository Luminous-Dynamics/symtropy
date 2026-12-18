from __future__ import annotations

import os
import tempfile

from core import *  # shared contract primitives
from metrics import metric_compare

def compare_files(
    evidence_root: Path, left_manifest_path: str, right_manifest_path: str,
    metrics: Iterable[str], scopes: dict[str, str] | None = None,
) -> dict[str, Any]:
    root = evidence_root.resolve(strict=True)
    if not root.is_dir():
        raise ComparatorError("evidence root must be a directory")
    left_path = safe_relative_file(root, left_manifest_path, limit=MAX_MANIFEST_BYTES)
    right_path = safe_relative_file(root, right_manifest_path, limit=MAX_MANIFEST_BYTES)
    left, left_bytes = load_json_file(left_path, MAX_MANIFEST_BYTES, root)
    right, right_bytes = load_json_file(right_path, MAX_MANIFEST_BYTES, root)
    manifest_validator, pair_validator = load_validators()
    validate_document(manifest_validator, left, "left manifest")
    validate_document(manifest_validator, right, "right manifest")

    rel_left = left_path.relative_to(root).as_posix()
    rel_right = right_path.relative_to(root).as_posix()
    left_id, right_id = left["run_id"], right["run_id"]
    left_manifest_digest = hashlib.sha256(left_bytes).hexdigest()
    right_manifest_digest = hashlib.sha256(right_bytes).hexdigest()
    left_ref = {
        "artifact_id": "left-run-manifest", "kind": "run_manifest", "uri": rel_left,
        "sha256": left_manifest_digest, "media_type": "application/json", "visibility": "owner_internal",
    }
    right_ref = {
        "artifact_id": "right-run-manifest", "kind": "run_manifest", "uri": rel_right,
        "sha256": right_manifest_digest, "media_type": "application/json", "visibility": "owner_internal",
    }
    left_errors, left_unsupported = verify_manifest_evidence(left, root)
    right_errors, right_unsupported = verify_manifest_evidence(right, root)
    errors = left_errors + right_errors
    unsupported = left_unsupported + right_unsupported

    output = {
        "schema_version": "0.1",
        "comparison_id": f"comparison-{left_manifest_digest[:16]}-{right_manifest_digest[:16]}",
        "left_run_id": left_id,
        "right_run_id": right_id,
        "auditor": {
            "name": "symtropy-world-experiment-comparator",
            "version": "0.1.0",
            "build_digest": comparator_build_digest(),
        },
        "left_manifest_ref": left_ref,
        "right_manifest_ref": right_ref,
        "metrics": [
            metric_compare(metric, left, right, "left", "right", (scopes or {}).get(metric), errors, unsupported)
            for metric in metrics
        ],
    }
    validate_document(pair_validator, output, "comparison report")
    return output


def parse_scopes(values: list[str]) -> dict[str, str]:
    result: dict[str, str] = {}
    allowed = {"same_process", "same_build_cross_process", "same_platform", "cross_platform", "matched_physical_reference", "real_world_deployment"}
    for item in values:
        if "=" not in item:
            raise ComparatorError(f"--scope must be metric=scope, got {item!r}")
        metric, scope = item.split("=", 1)
        if metric not in METRICS or scope not in allowed:
            raise ComparatorError(f"unknown metric/scope in --scope {item!r}")
        if metric in result:
            raise ComparatorError(f"duplicate --scope override for metric {metric!r}")
        result[metric] = scope
    return result


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--evidence-root", required=True, help="Root directory for manifests and all referenced local evidence")
    parser.add_argument("--left", required=True, help="Root-relative left run manifest path")
    parser.add_argument("--right", required=True, help="Root-relative right run manifest path")
    parser.add_argument("--metric", action="append", required=True, choices=sorted(METRICS), help="Metric to compare; repeat to request several")
    parser.add_argument("--scope", action="append", default=[], help="Optional metric=scope override; repeat as needed")
    parser.add_argument("--out", required=True, help="Output JSON comparison report path")
    args = parser.parse_args(argv)
    try:
        if len(set(args.metric)) != len(args.metric):
            raise ComparatorError("--metric values must be unique")
        scopes = parse_scopes(args.scope)
        evidence_root = Path(args.evidence_root).resolve(strict=True)
        report = compare_files(evidence_root, args.left, args.right, args.metric, scopes)
        encoded = json.dumps(report, sort_keys=True, indent=2, ensure_ascii=False) + "\n"
        out = Path(args.out)
        resolved_out = out.resolve(strict=False)
        try:
            resolved_out.relative_to(evidence_root)
        except ValueError:
            pass
        else:
            raise ComparatorError("comparison report output must be outside the evidence root; evidence inputs are read-only")
        out.parent.mkdir(parents=True, exist_ok=True)
        fd, temp_name = tempfile.mkstemp(prefix=f".{out.name}.", suffix=".tmp", dir=out.parent)
        try:
            with os.fdopen(fd, "w", encoding="utf-8", newline="\n") as stream:
                stream.write(encoded)
                stream.flush()
                os.fsync(stream.fileno())
            os.replace(temp_name, out)
        except Exception:
            try:
                os.unlink(temp_name)
            except OSError:
                pass
            raise
        dispositions = [row["disposition"] for row in report["metrics"]]
        print(f"wrote {out}: " + ", ".join(f"{row['metric_id']}={row['disposition']}" for row in report["metrics"]))
        if "INVALID" in dispositions:
            return 2
        return 1 if any(status != "COMPARABLE" for status in dispositions) else 0
    except (ComparatorError, OSError, NotImplementedError, ValidationError, ValueError) as exc:
        print(f"ERROR: {exc}", file=sys.stderr)
        return 2


if __name__ == "__main__":
    raise SystemExit(main())
