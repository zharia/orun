#!/usr/bin/env python3
"""Collect and redact diagnostic files into a portable evidence bundle."""
import argparse
import hashlib
import json
from pathlib import Path
import re
import time

REDACTIONS = [
    (re.compile(r"(?i)(password|passwd|token|authorization|secret)(\s*[=:]\s*)(?:Bearer\s+)?([^\s,;]+)"), r"\1\2[REDACTED]"),
    (re.compile(r"(?i)(-----BEGIN [A-Z ]*PRIVATE KEY-----)[\s\S]*?(-----END [A-Z ]*PRIVATE KEY-----)"), r"\1[REDACTED]\2"),
]
SENSITIVE_NAME = re.compile(r"(?i)(^id_[^/]+|\.pem$|\.key$|\.p12$|\.pfx$|\.env$|password|passwd|secret|token)")

def sanitise(value: str) -> str:
    for pattern, replacement in REDACTIONS:
        value = pattern.sub(replacement, value)
    return value

def main() -> int:
    parser = argparse.ArgumentParser()
    parser.add_argument("--output", required=True, type=Path)
    parser.add_argument("--input", action="append", default=[], metavar="LABEL=PATH")
    args = parser.parse_args()
    output = args.output.resolve()
    output.mkdir(parents=True, exist_ok=True)
    manifest = []
    for item in args.input:
        if "=" not in item:
            raise SystemExit(f"invalid input {item!r}; expected LABEL=PATH")
        label, raw_path = item.split("=", 1)
        source = Path(raw_path)
        if not source.exists():
            manifest.append({"label": label, "source": raw_path, "status": "missing"})
            continue
        candidates = [source] if source.is_file() else sorted(p for p in source.rglob("*") if p.is_file())
        for index, file in enumerate(candidates):
            if SENSITIVE_NAME.search(file.name):
                manifest.append({"label": label, "source": str(file), "status": "excluded-sensitive-name"})
                continue
            target = output / f"{label}-{index:03d}-{file.name}"
            raw = file.read_bytes()
            try:
                payload = sanitise(raw.decode("utf-8")).encode("utf-8")
            except UnicodeDecodeError:
                payload = raw
            target.write_bytes(payload)
            manifest.append({"label": label, "source": str(file), "destination": target.name,
                "sha256": hashlib.sha256(payload).hexdigest(), "bytes": len(payload), "status": "collected"})
    document = {"schema_version": 1, "collected_at_epoch": int(time.time()), "files": manifest}
    (output / "evidence-manifest.json").write_text(json.dumps(document, indent=2) + "\n", encoding="utf-8")
    print(f"Collected {sum(x['status'] == 'collected' for x in manifest)} files into {output}")
    return 0

if __name__ == "__main__":
    raise SystemExit(main())
