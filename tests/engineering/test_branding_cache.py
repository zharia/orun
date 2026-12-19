from __future__ import annotations

import json
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
SCRIPT = ROOT / "scripts/redox/branding-cache.py"


class BrandingCacheManifestTests(unittest.TestCase):
    def invoke(self, command, root, manifest, *, key="a" * 64):
        return subprocess.run(
            [
                sys.executable, str(SCRIPT), command,
                "--root", str(root),
                "--manifest", str(manifest),
                "--layer", "L1",
                "--fingerprint", key,
            ],
            cwd=ROOT,
            capture_output=True,
            text=True,
        )

    def test_seal_and_verify_exact_artifact_inventory(self):
        with tempfile.TemporaryDirectory() as temp:
            base = Path(temp)
            root = base / "artifact"
            root.mkdir()
            (root / "asset.bin").write_bytes(b"orun-brand")
            manifest = base / "cache-manifest.json"
            sealed = self.invoke("seal", root, manifest)
            self.assertEqual(sealed.returncode, 0, sealed.stderr)
            verified = self.invoke("verify", root, manifest)
            self.assertEqual(verified.returncode, 0, verified.stderr)
            (root / "asset.bin").write_bytes(b"tampered")
            rejected = self.invoke("verify", root, manifest)
            self.assertNotEqual(rejected.returncode, 0)
            self.assertIn("checksum mismatch", rejected.stderr)

    def test_unexpected_files_and_wrong_fingerprint_are_rejected(self):
        with tempfile.TemporaryDirectory() as temp:
            base = Path(temp)
            root = base / "artifact"
            root.mkdir()
            (root / "one").write_text("one", encoding="utf-8")
            manifest = base / "cache-manifest.json"
            self.assertEqual(self.invoke("seal", root, manifest).returncode, 0)
            (root / "unexpected").write_text("extra", encoding="utf-8")
            self.assertNotEqual(self.invoke("verify", root, manifest).returncode, 0)
            (root / "unexpected").unlink()
            self.assertNotEqual(
                self.invoke("verify", root, manifest, key="b" * 64).returncode, 0
            )

    def test_symlinks_are_rejected(self):
        with tempfile.TemporaryDirectory() as temp:
            base = Path(temp)
            root = base / "artifact"
            root.mkdir()
            (root / "target").write_text("safe", encoding="utf-8")
            (root / "link").symlink_to(root / "target")
            manifest = base / "cache-manifest.json"
            result = self.invoke("seal", root, manifest)
            self.assertNotEqual(result.returncode, 0)
            self.assertIn("symlinks are forbidden", result.stderr)


if __name__ == "__main__":
    unittest.main()
