#!/usr/bin/env python3
"""Run manifest-defined acceptance checks and emit machine-readable evidence."""
from __future__ import annotations
import argparse
import datetime as dt
import fnmatch
import json
import os
from pathlib import Path
import subprocess
import sys
import time
import tomllib

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT))

from engineering.acceptance.classify_failure import classify
from engineering.diagnostics.collect import sanitise

def select_checks(checks: list[dict], stage: str, changed_paths: list[str] | None) -> list[dict]:
    candidates = [item for item in checks if item.get("stage") == stage]
    if changed_paths is None:
        return candidates
    selected = []
    for item in candidates:
        patterns = item.get("paths", [])
        if item.get("always", False) or not patterns or any(
            fnmatch.fnmatchcase(path, pattern)
            for path in changed_paths for pattern in patterns
        ):
            selected.append(item)
    return selected


def changed_files(base: str) -> list[str] | None:
    if not base or set(base) == {"0"}:
        return None
    result = subprocess.run(["git", "diff", "--name-only", f"{base}...HEAD"],
        cwd=ROOT, text=True, stdout=subprocess.PIPE, stderr=subprocess.PIPE, check=False)
    if result.returncode:
        print(f"warning: unable to compute changed paths; running full stage: {result.stderr.strip()}")
        return None
    return [line for line in result.stdout.splitlines() if line]


def main() -> int:
    parser = argparse.ArgumentParser()
    parser.add_argument("--stage", required=True, choices=("fast", "host-integration"))
    parser.add_argument("--manifest", type=Path, default=ROOT / "engineering/acceptance/manifest.toml")
    parser.add_argument("--evidence", type=Path, default=ROOT / ".orun/evidence/acceptance")
    parser.add_argument("--changed-from", default="")
    args = parser.parse_args()
    manifest = tomllib.loads(args.manifest.resolve().read_text(encoding="utf-8"))
    if manifest.get("version") != 1:
        raise SystemExit("unsupported acceptance manifest version")
    evidence = args.evidence.resolve()
    evidence.mkdir(parents=True, exist_ok=True)
    changed = changed_files(args.changed_from) if args.changed_from else None
    selected = select_checks(manifest.get("checks", []), args.stage, changed)
    print(f"Selected {len(selected)} checks for stage {args.stage}; changed-path filtering {'enabled' if changed is not None else 'disabled'}")
    started_at = dt.datetime.now(dt.timezone.utc).isoformat()
    results = []
    for check in selected:
        check_id = check["id"]
        missing = [name for name in check.get("required_env", []) if not os.environ.get(name)]
        started = time.monotonic()
        log_path = evidence / f"{check_id}.log"
        if missing:
            result = {"id": check_id, "status": "blocked", "reason": "missing environment variables: " + ", ".join(missing)}
            log_path.write_text(result["reason"] + "\n", encoding="utf-8")
        else:
            try:
                completed = subprocess.run(check["command"], cwd=(ROOT / check.get("cwd", ".")).resolve(),
                    text=True, stdout=subprocess.PIPE, stderr=subprocess.STDOUT,
                    timeout=int(check.get("timeout_seconds", 300)), check=False, env=os.environ.copy())
                safe_output = sanitise(completed.stdout)
                log_path.write_text(safe_output, encoding="utf-8")
                result = {"id": check_id, "status": "passed" if completed.returncode == 0 else "failed",
                          "exit_code": completed.returncode}
            except subprocess.TimeoutExpired as error:
                output = error.stdout or ""
                if isinstance(output, bytes):
                    output = output.decode("utf-8", errors="replace")
                log_path.write_text(sanitise(output + "\nCHECK TIMED OUT\n"), encoding="utf-8")
                result = {"id": check_id, "status": "failed", "reason": "timeout"}
        result["duration_seconds"] = round(time.monotonic() - started, 3)
        if result["status"] == "failed":
            category, evidence_text = classify(log_path.read_text(encoding="utf-8", errors="replace"))
            result["failure_category"] = category
            result["failure_evidence"] = evidence_text
        result["log"] = str(log_path.relative_to(ROOT)) if log_path.is_relative_to(ROOT) else str(log_path)
        results.append(result)
        print(f"[{result['status'].upper()}] {check_id} ({result['duration_seconds']}s)")
    if not results:
        raise SystemExit(f"manifest contains no checks for stage {args.stage!r}")
    document = {"schema_version": 1, "stage": args.stage,
        "started_at": started_at, "results": results,
        "summary": {"passed": sum(x["status"] == "passed" for x in results),
                    "failed": sum(x["status"] == "failed" for x in results),
                    "blocked": sum(x["status"] == "blocked" for x in results)}}
    report = evidence / f"{args.stage}-results.json"
    report.write_text(json.dumps(document, indent=2) + "\n", encoding="utf-8")
    print(f"Evidence report: {report}")
    return 1 if document["summary"]["failed"] or document["summary"]["blocked"] else 0

if __name__ == "__main__":
    raise SystemExit(main())
