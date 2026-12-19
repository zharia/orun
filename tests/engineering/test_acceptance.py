from __future__ import annotations

import ast
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile
import tomllib
import unittest

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT))
from engineering.acceptance.classify_failure import classify
from engineering.acceptance.run import select_checks
from engineering.diagnostics.collect import sanitise
from engineering.acceptance.ssh import public_key_material


class AcceptanceFrameworkTests(unittest.TestCase):
    def test_guest_verifier_imports_shared_ssh_normaliser(self) -> None:
        verifier = ROOT / "tests/redox/verify-sftp-guest.py"
        tree = ast.parse(verifier.read_text(encoding="utf-8"))
        imports = {
            alias.name
            for node in ast.walk(tree)
            if isinstance(node, ast.ImportFrom)
            and node.module == "engineering.acceptance.ssh"
            for alias in node.names
        }
        self.assertIn("public_key_material", imports)
        self.assertIn(
            "REPOSITORY_ROOT = Path(__file__).absolute().parents[2]",
            verifier.read_text(encoding="utf-8"),
        )
        # Execute the real entry point from an unrelated working directory.
        # A stub pexpect module isolates import-path behaviour from host deps.
        with tempfile.TemporaryDirectory() as directory:
            stub = Path(directory) / "pexpect.py"
            stub.write_text("# import-path smoke-test stub\\n", encoding="utf-8")
            env = {
                "PATH": os.environ.get("PATH", ""),
                "PYTHONPATH": directory,
            }
            result = subprocess.run(
                [sys.executable, str(verifier), "--help"],
                cwd=directory, env=env, text=True, capture_output=True, check=False,
            )
            self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
            self.assertIn("--checkout", result.stdout)

    def test_ssh_public_key_comment_is_not_embedded_as_key_material(self) -> None:
        key = "ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAExample runner@host-with-dashes"
        self.assertEqual(public_key_material(key), "ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAExample")

    def test_ssh_public_key_requires_algorithm_and_blob(self) -> None:
        with self.assertRaises(ValueError):
            public_key_material("runner@host")

    def test_manifest_has_unique_checks_and_known_stages(self) -> None:
        manifest = tomllib.loads((ROOT / "engineering/acceptance/manifest.toml").read_text())
        checks = manifest["checks"]
        identifiers = [check["id"] for check in checks]
        self.assertEqual(len(identifiers), len(set(identifiers)))
        self.assertTrue(all(check["stage"] in {"fast", "host-integration"} for check in checks))
        self.assertTrue(all(check["command"] for check in checks))
        framework = next(check for check in checks if check["id"] == "acceptance-framework-tests")
        self.assertGreaterEqual(framework["timeout_seconds"], 120)

    def test_host_stage_is_blocked_when_server_context_is_absent(self) -> None:
        with tempfile.TemporaryDirectory() as directory:
            env = {"PATH": os.environ.get("PATH", ""), "PYTHONPATH": str(ROOT)}
            result = subprocess.run(
                [sys.executable, str(ROOT / "engineering/acceptance/run.py"),
                 "--stage", "host-integration", "--evidence", directory],
                cwd=ROOT, env=env, text=True, capture_output=True, check=False,
            )
            self.assertEqual(result.returncode, 1, result.stdout + result.stderr)
            report = json.loads((Path(directory) / "host-integration-results.json").read_text())
            self.assertEqual(report["summary"]["blocked"], 1)
            self.assertEqual(report["results"][0]["status"], "blocked")

    def test_changed_paths_select_only_relevant_checks_and_always_checks(self) -> None:
        checks = [
            {"id": "core", "stage": "fast", "paths": ["crates/orun-sftp-core/**"]},
            {"id": "transport", "stage": "fast", "paths": ["crates/orun-sftp-libssh2/**"]},
            {"id": "framework", "stage": "fast", "always": True},
        ]
        selected = select_checks(checks, "fast", ["crates/orun-sftp-core/src/lib.rs"])
        self.assertEqual([item["id"] for item in selected], ["core", "framework"])

    def test_failure_classifier_identifies_recipe_toml_parse_errors(self) -> None:
        category, excerpt = classify("Package error: Failed parsing package: TOML parse error at line 17")
        self.assertEqual(category, "package")
        self.assertIn("TOML parse error", excerpt)

    def test_failure_classifier_identifies_authentication(self) -> None:
        category, excerpt = classify("debug: password authentication rejected by server")
        self.assertEqual(category, "ssh-authentication")
        self.assertIn("password authentication", excerpt)


    def test_sftp_event_normaliser_emits_versioned_jsonl(self) -> None:
        event = {
            "schema_version": 1, "event": "orun.sftp.state", "session_id": "test-session",
            "monotonic_ns": 42, "stage": "authentication", "message": "password authentication accepted",
        }
        with tempfile.TemporaryDirectory() as directory:
            log = Path(directory) / "daemon.log"
            output = Path(directory) / "events.jsonl"
            log.write_text("orun-sftp-event: " + json.dumps(event) + "\n", encoding="utf-8")
            result = subprocess.run(
                [sys.executable, str(ROOT / "engineering/diagnostics/normalise_sftp.py"),
                 str(log), "--output", str(output)],
                cwd=ROOT, text=True, capture_output=True, check=False,
            )
            self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
            self.assertEqual(json.loads(output.read_text().splitlines()[0]), event)

    def test_diagnostics_redact_credentials_and_private_keys(self) -> None:
        source = "password=hunter2\n-----BEGIN OPENSSH PRIVATE KEY-----\nsecret-bytes\n-----END OPENSSH PRIVATE KEY-----"
        result = sanitise(source)
        self.assertNotIn("hunter2", result)
        self.assertNotIn("secret-bytes", result)
        self.assertIn("[REDACTED]", result)


if __name__ == "__main__":
    unittest.main()
