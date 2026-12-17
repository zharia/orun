#!/usr/bin/env python3
"""Run manifest-defined acceptance checks and emit machine-readable evidence."""
from __future__ import annotations
import argparse
import datetime as dt
import json
import os
from pathlib import Path
import subprocess
import time
import tomllib

ROOT = Path(__file__).resolve().parents[2]

def main() -> int:
    parser = argparse.ArgumentParser()
    parser.add_argument("--stage", required=True, choices=("fast", "host-integration"))
    parser.add_argument("--manifest", type=Path, default=ROOT / "engineering/acceptance/manifest.toml")
    parser.add_argument("--evidence", type=Path, default=ROOT / ".orun/evidence/acceptance")
    args = parser.parse_args()
    manifest = tomllib.loads(args.manifest.resolve().read_text(encoding="utf-8"))
    if manifest.get("version") != 1:
        raise SystemExit("unsupported acceptance manifest version")
    evidence = args.evidence.resolve()
    evidence.mkdir(parents=True, exist_ok=True)
    results = []
    for check in (item for item in manifest.get("checks", []) if item.get("stage") == args.stage):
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
                log_path.write_text(completed.stdout, encoding="utf-8")
                result = {"id": check_id, "status": "passed" if completed.returncode == 0 else "failed",
                          "exit_code": completed.returncode}
            except subprocess.TimeoutExpired as error:
                output = error.stdout or ""
                if isinstance(output, bytes):
                    output = output.decode("utf-8", errors="replace")
                log_path.write_text(output + "\nCHECK TIMED OUT\n", encoding="utf-8")
                result = {"id": check_id, "status": "failed", "reason": "timeout"}
        result["duration_seconds"] = round(time.monotonic() - started, 3)
        result["log"] = str(log_path.relative_to(ROOT)) if log_path.is_relative_to(ROOT) else str(log_path)
        results.append(result)
        print(f"[{result['status'].upper()}] {check_id} ({result['duration_seconds']}s)")
    if not results:
        raise SystemExit(f"manifest contains no checks for stage {args.stage!r}")
    document = {"schema_version": 1, "stage": args.stage,
        "started_at": dt.datetime.now(dt.timezone.utc).isoformat(), "results": results,
        "summary": {"passed": sum(x["status"] == "passed" for x in results),
                    "failed": sum(x["status"] == "failed" for x in results),
                    "blocked": sum(x["status"] == "blocked" for x in results)}}
    report = evidence / f"{args.stage}-results.json"
    report.write_text(json.dumps(document, indent=2) + "\n", encoding="utf-8")
    print(f"Evidence report: {report}")
    return 1 if document["summary"]["failed"] or document["summary"]["blocked"] else 0

if __name__ == "__main__":
    raise SystemExit(main())
