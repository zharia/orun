from __future__ import annotations

import importlib.util
import json
from pathlib import Path
import tempfile
import unittest
from types import SimpleNamespace
from unittest import mock

ROOT = Path(__file__).resolve().parents[2]
SCRIPT = ROOT / "scripts/redox/compose-branding-candidate.py"
SPEC = importlib.util.spec_from_file_location("branding_candidate", SCRIPT)
assert SPEC and SPEC.loader
CANDIDATE = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(CANDIDATE)


class BrandingCandidateTests(unittest.TestCase):
    def test_package_stage_requires_exact_declared_files_and_modes(self):
        with tempfile.TemporaryDirectory() as temp:
            root = Path(temp)
            for relative, mode in CANDIDATE.PACKAGE_FILES.items():
                path = root / relative
                path.parent.mkdir(parents=True, exist_ok=True)
                path.write_bytes(b"candidate")
                path.chmod(mode)
            records = CANDIDATE.regular_tree(root, CANDIDATE.PACKAGE_FILES, "package")
            self.assertEqual({record["path"] for record in records}, set(CANDIDATE.PACKAGE_FILES))

    def test_package_stage_restores_declared_modes_after_artifact_transport(self):
        with tempfile.TemporaryDirectory() as temp:
            root = Path(temp)
            for relative in CANDIDATE.PACKAGE_FILES:
                path = root / relative
                path.parent.mkdir(parents=True, exist_ok=True)
                path.write_bytes(b"transported")
                path.chmod(0o644)
            CANDIDATE.restore_package_transport_modes(root)
            for relative, mode in CANDIDATE.PACKAGE_FILES.items():
                self.assertEqual((root / relative).stat().st_mode & 0o777, mode)
            records = CANDIDATE.regular_tree(root, CANDIDATE.PACKAGE_FILES, "package")
            self.assertEqual(len(records), len(CANDIDATE.PACKAGE_FILES))

    def test_package_mode_restoration_rejects_symlinks_and_unexpected_files(self):
        with tempfile.TemporaryDirectory() as temp:
            root = Path(temp)
            for relative in CANDIDATE.PACKAGE_FILES:
                path = root / relative
                path.parent.mkdir(parents=True, exist_ok=True)
                path.write_bytes(b"transported")
            victim = root / "usr/bin/background"
            victim.unlink()
            victim.symlink_to(root / "usr/bin/launcher")
            with self.assertRaisesRegex(ValueError, "symlink"):
                CANDIDATE.restore_package_transport_modes(root)

    def test_overlay_accepts_its_composition_manifest_but_not_other_files(self):
        with tempfile.TemporaryDirectory() as temp:
            root = Path(temp)
            for relative, mode in CANDIDATE.OVERLAY_FILES.items():
                path = root / relative
                path.parent.mkdir(parents=True, exist_ok=True)
                path.write_bytes(b"overlay")
                path.chmod(mode)
            (root / "composition-manifest.json").write_text("{}")
            records = CANDIDATE.regular_tree(
                root, CANDIDATE.OVERLAY_FILES, "overlay", ("composition-manifest.json",)
            )
            self.assertEqual(len(records), len(CANDIDATE.OVERLAY_FILES))
            (root / "unexpected.txt").write_text("no")
            with self.assertRaisesRegex(ValueError, "file set mismatch"):
                CANDIDATE.regular_tree(
                    root, CANDIDATE.OVERLAY_FILES, "overlay", ("composition-manifest.json",)
                )

    def test_source_tree_rejects_symlinks(self):
        with tempfile.TemporaryDirectory() as temp:
            root = Path(temp)
            target = root / "real"
            target.write_bytes(b"data")
            (root / "usr").mkdir()
            (root / "usr/bin").symlink_to(target)
            with self.assertRaisesRegex(ValueError, "symlink"):
                CANDIDATE.regular_tree(root, {"usr/bin": 0o644}, "package")

    def test_partition_geometry_selects_third_gpt_partition(self):
        with tempfile.TemporaryDirectory() as temp:
            image = Path(temp) / "harddrive.img"
            image.write_bytes(b"x" * (10000 * 512))
            payload = {
                "partitiontable": {
                    "label": "gpt",
                    "sectorsize": 512,
                    "partitions": [
                        {"node": str(image) + "1", "start": 2048, "size": 2048},
                        {"node": str(image) + "2", "start": 4096, "size": 2048},
                        {"node": str(image) + "13", "start": 7000, "size": 500},
                        {"node": str(image) + "3", "start": 6144, "size": 3000},
                    ],
                }
            }
            with mock.patch.object(
                CANDIDATE.subprocess, "run",
                return_value=SimpleNamespace(stdout=json.dumps(payload)),
            ):
                self.assertEqual(CANDIDATE.partition_geometry(image), (6144 * 512, 3000 * 512))

    def test_partition_geometry_rejects_non_gpt_image(self):
        with tempfile.TemporaryDirectory() as temp:
            image = Path(temp) / "harddrive.img"
            image.write_bytes(b"x" * (10000 * 512))
            with mock.patch.object(
                CANDIDATE.subprocess, "run",
                return_value=SimpleNamespace(stdout=json.dumps({"partitiontable": {"label": "dos"}})),
            ):
                with self.assertRaisesRegex(ValueError, "not GPT"):
                    CANDIDATE.partition_geometry(image)


if __name__ == "__main__":
    unittest.main()
