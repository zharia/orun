#!/usr/bin/env python3
"""Validate the engineering acceptance guide's local links and required references."""
from pathlib import Path
import re
import sys

ROOT = Path(__file__).resolve().parents[2]
DOCUMENT = ROOT / "docs/engineering/ACCEPTANCE.md"
REQUIRED = [
    "engineering/acceptance/manifest.toml",
    "engineering/acceptance/run.py",
    "engineering/acceptance/classify_failure.py",
    "engineering/diagnostics/collect.py",
    "engineering/diagnostics/sftp-event.schema.json",
    "tests/sftp/run-openssh-acceptance.sh",
    "engineering/cache/validate-redox.sh",
]

def main() -> int:
    content = DOCUMENT.read_text(encoding="utf-8")
    errors = []
    if "\\n" in content:
        errors.append("documentation contains a literal escaped newline sequence")
    for path in REQUIRED:
        if not (ROOT / path).exists():
            errors.append(f"referenced implementation path does not exist: {path}")
    for target in re.findall(r"\[[^\]]+\]\(([^)]+)\)", content):
        if target.startswith(("https://", "http://", "mailto:", "#")):
            continue
        local = (DOCUMENT.parent / target.split("#", 1)[0]).resolve()
        if not local.exists():
            errors.append(f"broken local link: {target}")
    if errors:
        print("\n".join(errors), file=sys.stderr)
        return 1
    print("Engineering acceptance documentation links and implementation references are valid.")
    return 0

if __name__ == "__main__":
    raise SystemExit(main())
