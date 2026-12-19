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

    def test_overlay_rejects_symlinked_intermediate_l1_directory(self):
        with tempfile.TemporaryDirectory() as temp:
            base = Path(temp)
            bundle, outside, output = base / "bundle", base / "outside", base / "overlay"
            result = self.run_command(BRANDING, "build-assets", "--output", bundle)
            self.assertEqual(result.returncode, 0, result.stderr)
            (outside / "share/ui").mkdir(parents=True)
            (outside / "share/ui/background.png").write_bytes(
                (bundle / "usr/share/ui/background.png").read_bytes()
            )
            (bundle / "usr").rename(bundle / "usr-real")
            (bundle / "usr").symlink_to(outside, target_is_directory=True)
            result = self.run_command(OVERLAY, "--bundle", bundle, "--output", output)
            self.assertNotEqual(result.returncode, 0)
            self.assertIn("symlink", result.stderr)

    def test_overlay_rejects_symlinked_asset_manifest(self):
        with tempfile.TemporaryDirectory() as temp:
            base = Path(temp)
            bundle, outside, output = base / "bundle", base / "manifest.json", base / "overlay"
            result = self.run_command(BRANDING, "build-assets", "--output", bundle)
            self.assertEqual(result.returncode, 0, result.stderr)
            (bundle / "asset-manifest.json").rename(outside)
            (bundle / "asset-manifest.json").symlink_to(outside)
            result = self.run_command(OVERLAY, "--bundle", bundle, "--output", output)
            self.assertNotEqual(result.returncode, 0)
            self.assertIn("symlink", result.stderr)

    def test_overlay_rejects_symlinked_bundle_root(self):
        with tempfile.TemporaryDirectory() as temp:
            base = Path(temp)
            real_bundle, bundle_link, output = base / "real-bundle", base / "bundle-link", base / "overlay"
            result = self.run_command(BRANDING, "build-assets", "--output", real_bundle)
            self.assertEqual(result.returncode, 0, result.stderr)
            bundle_link.symlink_to(real_bundle, target_is_directory=True)
            result = self.run_command(OVERLAY, "--bundle", bundle_link, "--output", output)
            self.assertNotEqual(result.returncode, 0)
            self.assertIn("L1 bundle path contains a symlink", result.stderr)

    def test_overlay_rejects_symlinked_output_root(self):
        with tempfile.TemporaryDirectory() as temp:
            base = Path(temp)
            bundle, output_target, output_link = base / "bundle", base / "target", base / "overlay-link"
            result = self.run_command(BRANDING, "build-assets", "--output", bundle)
            self.assertEqual(result.returncode, 0, result.stderr)
            output_target.mkdir()
            output_link.symlink_to(output_target, target_is_directory=True)
            result = self.run_command(OVERLAY, "--bundle", bundle, "--output", output_link)
            self.assertNotEqual(result.returncode, 0)
            self.assertIn("overlay output path contains a symlink", result.stderr)
            self.assertEqual(list(output_target.iterdir()), [])

    def test_overlay_rejects_duplicate_targets(self):
        with tempfile.TemporaryDirectory() as temp:
            base = Path(temp)
            bundle, output = base / "bundle", base / "overlay"
            result = self.run_command(BRANDING, "build-assets", "--output", bundle)
            self.assertEqual(result.returncode, 0, result.stderr)
            mapping = ROOT / "config/branding/overlay/overlay.json"
            original = json.loads(mapping.read_text())
            duplicate = dict(original["files"][0])
            original["files"].append(duplicate)
            temporary_mapping = base / "overlay.json"
            temporary_mapping.write_text(json.dumps(original))
            harness = (
                "import importlib.util,sys; "
                "spec=importlib.util.spec_from_file_location('overlay',sys.argv[1]); "
                "m=importlib.util.module_from_spec(spec); spec.loader.exec_module(m); "
                "m.MAPPING=__import__('pathlib').Path(sys.argv[4]); "
                "m.compose(__import__('pathlib').Path(sys.argv[2]),"
                "__import__('pathlib').Path(sys.argv[3]))"
            )
            result = subprocess.run(
                [sys.executable, "-c", harness, str(OVERLAY), str(bundle), str(output), str(temporary_mapping)],
                cwd=ROOT, capture_output=True, text=True,
            )
            self.assertNotEqual(result.returncode, 0)
            self.assertIn("duplicate overlay target", result.stderr)


    def test_overlay_rejects_symlinked_bundle_ancestor(self):
        with tempfile.TemporaryDirectory() as temp:
            base = Path(temp)
            real_parent, linked_parent = base / "real-parent", base / "linked-parent"
            bundle, output = real_parent / "bundle", base / "overlay"
            result = self.run_command(BRANDING, "build-assets", "--output", bundle)
            self.assertEqual(result.returncode, 0, result.stderr)
            linked_parent.symlink_to(real_parent, target_is_directory=True)
            supplied_bundle = linked_parent / "bundle"
            result = self.run_command(OVERLAY, "--bundle", supplied_bundle, "--output", output)
            self.assertNotEqual(result.returncode, 0)
            self.assertIn("L1 bundle path contains a symlink", result.stderr)

    def test_overlay_rejects_symlinked_output_ancestor(self):
        with tempfile.TemporaryDirectory() as temp:
            base = Path(temp)
            bundle, real_parent, linked_parent = base / "bundle", base / "real-parent", base / "linked-parent"
            result = self.run_command(BRANDING, "build-assets", "--output", bundle)
            self.assertEqual(result.returncode, 0, result.stderr)
            real_parent.mkdir()
            linked_parent.symlink_to(real_parent, target_is_directory=True)
            supplied_output = linked_parent / "overlay"
            result = self.run_command(OVERLAY, "--bundle", bundle, "--output", supplied_output)
            self.assertNotEqual(result.returncode, 0)
            self.assertIn("overlay output path contains a symlink", result.stderr)
            self.assertFalse((real_parent / "overlay").exists())

    def test_overlay_rejects_malformed_mapping_records(self):
        with tempfile.TemporaryDirectory() as temp:
            base = Path(temp)
            bundle, output = base / "bundle", base / "overlay"
            result = self.run_command(BRANDING, "build-assets", "--output", bundle)
            self.assertEqual(result.returncode, 0, result.stderr)
            mapping = ROOT / "config/branding/overlay/overlay.json"
            original_mapping = json.loads(mapping.read_text())
            original_mapping["files"][0]["purpose"] = ""
            temporary_mapping = base / "overlay.json"
            temporary_mapping.write_text(json.dumps(original_mapping))
            harness = (
                "import importlib.util,sys; "
                "spec=importlib.util.spec_from_file_location('overlay',sys.argv[1]); "
                "m=importlib.util.module_from_spec(spec); spec.loader.exec_module(m); "
                "m.MAPPING=__import__('pathlib').Path(sys.argv[4]); "
                "m.compose(__import__('pathlib').Path(sys.argv[2]),"
                "__import__('pathlib').Path(sys.argv[3]))"
            )
            result = subprocess.run(
                [sys.executable, "-c", harness, str(OVERLAY), str(bundle), str(output), str(temporary_mapping)],
                cwd=ROOT, capture_output=True, text=True,
            )
            self.assertNotEqual(result.returncode, 0)
            self.assertIn("invalid purpose", result.stderr)
            self.assertFalse(output.exists())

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
