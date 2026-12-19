from __future__ import annotations

import json
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
BRANDING = ROOT / "scripts/redox/branding.py"
OVERLAY = ROOT / "scripts/redox/compose-branding-overlay.py"


class BrandingBuildTests(unittest.TestCase):
    def run_command(self, *args):
        return subprocess.run(
            [sys.executable, *map(str, args)],
            cwd=ROOT,
            capture_output=True,
            text=True,
        )

    def test_l1_asset_bundle_is_deterministic_and_provenanced(self):
        with tempfile.TemporaryDirectory() as temp:
            base = Path(temp)
            first, second = base / "first", base / "second"
            result = self.run_command(BRANDING, "build-assets", "--output", first)
            self.assertEqual(result.returncode, 0, result.stderr)
            result = self.run_command(BRANDING, "build-assets", "--output", second)
            self.assertEqual(result.returncode, 0, result.stderr)
            one = json.loads((first / "asset-manifest.json").read_text())
            two = json.loads((second / "asset-manifest.json").read_text())
            self.assertEqual(one, two)
            image = first / "usr/share/ui/background.png"
            header = image.read_bytes()[:24]
            self.assertEqual(header[:8], bytes.fromhex("89504e470d0a1a0a"))
            self.assertEqual((int.from_bytes(header[16:20], "big"), int.from_bytes(header[20:24], "big")), (1920, 1080))
            self.assertEqual(one["provenance"]["generator"], "scripts/redox/generate-wallpaper.py")
            self.assertEqual((first / "usr/share/ui/login.png").read_bytes(), image.read_bytes())
            self.assertIn("usr/share/ui/login.png", {asset["path"] for asset in one["assets"]})
            fingerprints = self.run_command(BRANDING, "fingerprint", "--layer", "L3")
            self.assertEqual(fingerprints.returncode, 0, fingerprints.stderr)
            self.assertTrue(fingerprints.stdout.startswith("L3 "))

    def test_l2_overlay_isolated_and_has_path_hash_mode_manifest(self):
        with tempfile.TemporaryDirectory() as temp:
            base = Path(temp)
            bundle, output = base / "bundle", base / "overlay"
            result = self.run_command(BRANDING, "build-assets", "--output", bundle)
            self.assertEqual(result.returncode, 0, result.stderr)
            result = self.run_command(OVERLAY, "--bundle", bundle, "--output", output)
            self.assertEqual(result.returncode, 0, result.stderr)
            manifest = json.loads((output / "composition-manifest.json").read_text())
            self.assertEqual(manifest["layer"], "L2")
            files = {entry["path"]: entry for entry in manifest["files"]}
            self.assertEqual(set(files), {"usr/share/ui/background.png", "usr/share/ui/login.png", "usr/share/orun/brand.json"})
            wallpaper = output / "usr/share/ui/background.png"
            self.assertEqual(files["usr/share/ui/background.png"]["sha256"], __import__("hashlib").sha256(wallpaper.read_bytes()).hexdigest())
            self.assertEqual(files["usr/share/ui/background.png"]["mode"], "0644")
            self.assertIn("not installed", manifest["note"])

    def test_overlay_rejects_tampered_l1_asset(self):
        with tempfile.TemporaryDirectory() as temp:
            base = Path(temp)
            bundle, output = base / "bundle", base / "overlay"
            result = self.run_command(BRANDING, "build-assets", "--output", bundle)
            self.assertEqual(result.returncode, 0, result.stderr)
            (bundle / "usr/share/ui/background.png").write_bytes(b"tampered")
            result = self.run_command(OVERLAY, "--bundle", bundle, "--output", output)
            self.assertNotEqual(result.returncode, 0)
            self.assertIn("checksum mismatch", result.stderr)

    def test_builders_refuse_nonempty_output(self):
        with tempfile.TemporaryDirectory() as temp:
            base = Path(temp)
            output = base / "occupied"
            output.mkdir()
            (output / "keep").write_text("untouched")
            result = self.run_command(BRANDING, "build-assets", "--output", output)
            self.assertNotEqual(result.returncode, 0)
            self.assertEqual((output / "keep").read_text(), "untouched")


if __name__ == "__main__":
    unittest.main()
