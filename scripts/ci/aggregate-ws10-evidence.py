#!/usr/bin/env python3
"""Aggregate WS-10 evidence artifacts and publish a run-level outcome summary."""
from __future__ import annotations

import argparse
import json
import os
from pathlib import Path
import subprocess
import sys


def parse_result(value: str) -> tuple[str, str]:
    if "=" not in value:
        raise argparse.ArgumentTypeError("expected JOB=RESULT")
    job, result = value.split("=", 1)
    if not job or result not in {"success", "failure", "cancelled", "skipped"}:
        raise argparse.ArgumentTypeError("invalid job result")
    return job, result


def main() -> int:
    parser = argparse.ArgumentParser()
    parser.add_argument("--output", type=Path, required=True)
    parser.add_argument("--input", action="append", default=[], metavar="LABEL=PATH")
    parser.add_argument("--job-result", action="append", default=[], type=parse_result)
    args = parser.parse_args()

    output = args.output.resolve()
    output.mkdir(parents=True, exist_ok=True)
    inputs: list[str] = []
    for item in args.input:
        if "=" not in item:
            parser.error(f"invalid input {item!r}; expected LABEL=PATH")
        label, raw_path = item.split("=", 1)
        if not label or not raw_path:
            parser.error(f"invalid input {item!r}; label and path are required")
        inputs.extend(["--input", f"{label}={raw_path}"])

    collector = Path(__file__).resolve().parents[2] / "engineering/diagnostics/collect.py"
    command = [sys.executable, str(collector), "--output", str(output), *inputs]
    subprocess.run(command, check=True)

    manifest_path = output / "evidence-manifest.json"
    manifest = json.loads(manifest_path.read_text(encoding="utf-8"))
    counts: dict[str, int] = {}
    for entry in manifest["files"]:
        status = entry["status"]
        counts[status] = counts.get(status, 0) + 1

    jobs = dict(args.job_result)
    summary = {
        "schema_version": 1,
        "jobs": jobs,
        "evidence": counts,
        "evidence_files": sum(counts.get(key, 0) for key in ("collected",)),
        "missing_sources": [entry["label"] for entry in manifest["files"] if entry["status"] == "missing"],
    }
    (output / "ws10-run-summary.json").write_text(
        json.dumps(summary, indent=2, sort_keys=True) + "\n", encoding="utf-8"
    )

    lines = [
        "## WS-10 acceptance evidence",
        "",
        "| Stage | Result |",
        "|---|---|",
    ]
    lines.extend(f"| {job} | {result} |" for job, result in sorted(jobs.items()))
    lines.extend([
        "",
        f"Collected evidence files: **{summary['evidence_files']}**",
        f"Excluded sensitive-name files: **{counts.get('excluded-sensitive-name', 0)}**",
        f"Missing evidence sources: **{len(summary['missing_sources'])}**",
        "",
        "The run-level evidence artifact contains the redacted, consolidated files, "
        "the source manifest, and this stage-outcome summary.",
    ])
    markdown = "\n".join(lines) + "\n"
    summary_path = os.environ.get("GITHUB_STEP_SUMMARY")
    if summary_path:
        with open(summary_path, "a", encoding="utf-8") as stream:
            stream.write(markdown)
    print(markdown)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
