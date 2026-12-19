#!/usr/bin/env python3
"""Regression tests for the WS-10 run-level evidence aggregator."""
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile

ROOT = Path(__file__).resolve().parents[2]
SCRIPT = ROOT / "scripts/ci/aggregate-ws10-evidence.py"


def main() -> None:
    with tempfile.TemporaryDirectory() as temporary:
        base = Path(temporary)
        host = base / "host"
        package = base / "package"
        guest = base / "guest"
        for directory in (host, package, guest):
            directory.mkdir()
        (host / "protocol.log").write_text("authorization=Bearer abc123\nordinary event\n")
        (host / "id_ed25519").write_text("PRIVATE KEY MUST NOT BE COPIED")
        (package / "build.txt").write_text("package build passed\n")
        (guest / "capture.pcap").write_bytes(b"\x00\x01\x02")
        output = base / "aggregate"
        env = dict(os.environ)
        env["GITHUB_STEP_SUMMARY"] = str(base / "summary.md")
        subprocess.run([
            sys.executable, str(SCRIPT), "--output", str(output),
            "--input", f"host={host}", "--input", f"package={package}",
            "--input", f"guest={guest}", "--input", f"absent={base / 'absent'}",
            "--job-result", "host-sftp=success",
            "--job-result", "package-repository=success",
            "--job-result", "guest-sftp=failure",
        ], check=True, env=env)

        manifest = json.loads((output / "evidence-manifest.json").read_text())
        summary = json.loads((output / "ws10-run-summary.json").read_text())
        assert summary["jobs"]["guest-sftp"] == "failure"
        assert summary["evidence_files"] == 3
        assert summary["evidence"]["excluded-sensitive-name"] == 1
        assert summary["missing_sources"] == ["absent"]
        copied_logs = list(output.glob("*protocol.log"))
        assert len(copied_logs) == 1
        assert "Bearer abc123" not in copied_logs[0].read_text()
        assert not list(output.rglob("id_ed25519"))
        assert list(output.glob("*capture.pcap"))[0].read_bytes() == b"\x00\x01\x02"
        assert (base / "summary.md").exists()
        assert any(item["status"] == "missing" for item in manifest["files"])


if __name__ == "__main__":
    main()
