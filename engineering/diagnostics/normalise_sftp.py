#!/usr/bin/env python3
"""Extract versioned SFTP diagnostic events from daemon logs."""
import argparse
import json
from pathlib import Path

PREFIX = "orun-sftp-event: "
REQUIRED = {"schema_version", "event", "session_id", "monotonic_ns", "stage", "message"}
STAGES = {"transport", "key-exchange", "host-key", "authentication", "channel", "subsystem", "sftp", "filesystem", "diagnostic"}

def main() -> int:
    parser = argparse.ArgumentParser()
    parser.add_argument("log", type=Path)
    parser.add_argument("--output", type=Path, required=True)
    args = parser.parse_args()
    events = []
    malformed = []
    for number, line in enumerate(args.log.read_text(encoding="utf-8", errors="replace").splitlines(), 1):
        if not line.startswith(PREFIX):
            continue
        try:
            event = json.loads(line[len(PREFIX):])
            if set(event) != REQUIRED or event["schema_version"] != 1 or event["event"] != "orun.sftp.state":
                raise ValueError("unexpected event schema")
            if event["stage"] not in STAGES or not isinstance(event["monotonic_ns"], int):
                raise ValueError("invalid stage or monotonic timestamp")
            events.append(event)
        except (json.JSONDecodeError, TypeError, ValueError) as error:
            malformed.append({"line": number, "error": str(error)})
    args.output.parent.mkdir(parents=True, exist_ok=True)
    args.output.write_text("".join(json.dumps(event, sort_keys=True) + "\n" for event in events), encoding="utf-8")
    print(json.dumps({"events": len(events), "malformed": malformed,
        "stages": list(dict.fromkeys(event["stage"] for event in events))}, indent=2))
    return 1 if malformed else 0

if __name__ == "__main__":
    raise SystemExit(main())
