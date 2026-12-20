from __future__ import annotations

import importlib.util
import json
from pathlib import Path
import tempfile
import unittest
from unittest import mock

ROOT = Path(__file__).resolve().parents[2]
SCRIPT = ROOT / "scripts/redox/compose-branding-candidate.py"
SPEC = importlib.util.spec_from_file_location("branding_candidate", SCRIPT)
assert SPEC and SPEC.loader
CANDIDATE = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(CANDIDATE)


def make_stage_manifest(root: Path, manifest: Path) -> None:
    records = []
    for relative, mode in sorted(CANDIDATE.PACKAGE_FILES.items()):
        path = root / relative
        records.append({
            "path": relative,
            "sha256": CANDIDATE.sha256(path),
            "size": path.stat().st_size,
            "mode": format(mode, "04o"),
        })
    manifest.write_text(json.dumps({"schema_version": 1, "files": records}), encoding="utf-8")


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
            manifest = root.parent / "package-stage-manifest.json"
            make_stage_manifest(root, manifest)
            CANDIDATE.restore_package_transport_modes(root, manifest)
            for relative, mode in CANDIDATE.PACKAGE_FILES.items():
                self.assertEqual((root / relative).stat().st_mode & 0o777, mode)
            records = CANDIDATE.regular_tree(root, CANDIDATE.PACKAGE_FILES, "package")
            self.assertEqual(len(records), len(CANDIDATE.PACKAGE_FILES))

    def test_package_stage_rejects_content_changed_after_build_manifest(self):
        with tempfile.TemporaryDirectory() as temp:
            root = Path(temp)
            for relative, mode in CANDIDATE.PACKAGE_FILES.items():
                path = root / relative
                path.parent.mkdir(parents=True, exist_ok=True)
                path.write_bytes(b"built-content")
                path.chmod(mode)
            manifest = root.parent / "package-stage-manifest.json"
            make_stage_manifest(root, manifest)
            (root / "usr/bin/background").write_bytes(b"tampered")
            with self.assertRaisesRegex(ValueError, "does not match build manifest"):
                CANDIDATE.restore_package_transport_modes(root, manifest)

    def test_package_mode_restoration_rejects_symlinks_and_unexpected_files(self):
        with tempfile.TemporaryDirectory() as temp:
            root = Path(temp)
            for relative in CANDIDATE.PACKAGE_FILES:
                path = root / relative
                path.parent.mkdir(parents=True, exist_ok=True)
                path.write_bytes(b"transported")
            manifest = root.parent / "package-stage-manifest.json"
            make_stage_manifest(root, manifest)
            victim = root / "usr/bin/background"
            victim.unlink()
            victim.symlink_to(root / "usr/bin/launcher")
            with self.assertRaisesRegex(ValueError, "symlink"):
                CANDIDATE.restore_package_transport_modes(root, manifest)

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

    def test_redoxfs_unmount_falls_back_to_umount(self):
        with tempfile.TemporaryDirectory() as temp:
            mountpoint = Path(temp) / "mount"
            with mock.patch.object(CANDIDATE.shutil, "which", return_value="fusermount3"), \
                 mock.patch.object(
                     CANDIDATE.subprocess, "run",
                     side_effect=[CANDIDATE.subprocess.CalledProcessError(1, ["fusermount3"]), None],
                 ) as run, \
                 mock.patch.object(CANDIDATE.os.path, "ismount", side_effect=[True, False]):
                CANDIDATE.unmount_redoxfs(mountpoint)
            self.assertEqual(run.call_count, 2)
            self.assertEqual(run.call_args_list[1].args[0], ["umount", str(mountpoint)])

    def test_mounted_redox_root_accepts_userspace_layout_without_boot_partition(self):
        with tempfile.TemporaryDirectory() as temp:
            root = Path(temp)
            for directory in ("etc", "usr/bin", "var"):
                (root / directory).mkdir(parents=True, exist_ok=True)
            (root / "filesystem.toml").write_text("[filesystem]\\n", encoding="utf-8")
            CANDIDATE.validate_guest_root(root)

    def test_mounted_redox_root_rejects_incomplete_userspace_layout(self):
        with tempfile.TemporaryDirectory() as temp:
            root = Path(temp)
            (root / "filesystem.toml").write_text("[filesystem]\\n", encoding="utf-8")
            (root / "usr/bin").mkdir(parents=True)
            with self.assertRaisesRegex(ValueError, "missing required userspace directories"):
                CANDIDATE.validate_guest_root(root)

    def test_redoxfs_mount_uses_complete_disk_image(self):
        with tempfile.TemporaryDirectory() as temp:
            root = Path(temp)
            redoxfs = root / "redoxfs"
            image = root / "harddrive.img"
            mountpoint = root / "mount"
            redoxfs.write_bytes(b"tool")
            image.write_bytes(b"disk")
            with mock.patch.object(CANDIDATE.subprocess, "run") as run:
                CANDIDATE.mount_redoxfs(redoxfs, image, mountpoint)
            run.assert_called_once_with(
                [str(redoxfs), str(image), str(mountpoint)], check=True
            )


if __name__ == "__main__":
    unittest.main()
