#!/usr/bin/env python3
"""Render an acceptance JSON report as concise Markdown."""
import argparse
import json
from pathlib import Path
def main() -> int:
    parser = argparse.ArgumentParser()
    parser.add_argument("report", type=Path)
    data = json.loads(parser.parse_args().report.read_text(encoding="utf-8"))
    summary = data["summary"]
    print(f"# Acceptance: {data['stage']}\n")
    print(f"Passed: {summary['passed']} · Failed: {summary['failed']} · Blocked: {summary['blocked']}\n")
    print("| Check | Result | Category | Duration | Evidence |\n|---|---:|---|---:|---|")
    for item in data["results"]:
        print(f"| {item['id']} | {item['status']} | {item.get('failure_category', '—')} | {item['duration_seconds']}s | {item['log']} |")
    return 1 if summary["failed"] or summary["blocked"] else 0
if __name__ == "__main__":
    raise SystemExit(main())
