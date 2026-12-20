#!/usr/bin/env python3
"""Compose a branded RedoxFS filesystem into a disposable copy of an accepted disk.

This does not invoke the Redox build system. The source image is read-only input;
all filesystem writes target a newly-created output image.
"""
from __future__ import annotations

import argparse
import hashlib
import json
import os
import re
from pathlib import Path, PurePosixPath
import shutil
import subprocess
import sys
import time

ACCEPTED_IMAGE_SHA256 = "701dfc4e53060287d5362902577bb581e6349c2ba3c5d9dad54e40ee741da374"
REDOXFS_REVISION = "581378a4d6f4e2750478c1d010a65cdaca24cf03"
PACKAGE_FILES = {
    "usr/bin/background": 0o755,
    "usr/bin/launcher": 0o755,
    "usr/bin/orblogin": 0o755,
    "usr/bin/viewer": 0o755,
    "usr/share/ui/apps/60_viewer": 0o644,
}
OVERLAY_FILES = {
    "usr/share/ui/background.png": 0o644,
    "usr/share/ui/login.png": 0o644,
    "usr/share/orun/brand.json": 0o644,
}


def sha256(path: Path) -> str:
    digest = hashlib.sha256()
    with path.open("rb") as stream:
        for block in iter(lambda: stream.read(1024 * 1024), b""):
            digest.update(block)
    return digest.hexdigest()


def regular_tree(root: Path, expected: dict[str, int], label: str, metadata_files: tuple[str, ...] = ()) -> list[dict]:
    if root.is_symlink() or not root.is_dir():
        raise ValueError(f"{label} must be a real directory")
    found: set[str] = set()
    for item in root.rglob("*"):
        if item.is_symlink():
            raise ValueError(f"{label} contains a symlink: {item.relative_to(root)}")
        if item.is_file():
            found.add(item.relative_to(root).as_posix())
        elif not item.is_dir():
            raise ValueError(f"{label} contains a special file: {item.relative_to(root)}")
    allowed = set(expected) | set(metadata_files)
    if found != allowed:
        missing = sorted(set(expected) - found)
        unexpected = sorted(found - allowed)
        raise ValueError(f"{label} file set mismatch; missing={missing}, unexpected={unexpected}")
    records = []
    for relative, mode in sorted(expected.items()):
        path = root / relative
        if not path.is_file() or path.stat().st_mode & 0o777 != mode:
            raise ValueError(f"{label} file has invalid type or mode: {relative}")
        records.append({
            "path": relative,
            "sha256": sha256(path),
            "size": path.stat().st_size,
            "mode": format(mode, "04o"),
        })
    return records


def restore_package_transport_modes(root: Path, manifest_path: Path) -> None:
    """Verify package-stage bytes against build evidence, then restore transport modes."""
    if root.is_symlink() or not root.is_dir():
        raise ValueError("OrbUtils package stage must be a real directory")
    if manifest_path.is_symlink() or not manifest_path.is_file():
        raise ValueError("OrbUtils package-stage manifest is missing or is a symlink")
    manifest = json.loads(manifest_path.read_text(encoding="utf-8"))
    if not isinstance(manifest, dict) or manifest.get("schema_version") != 1:
        raise ValueError("OrbUtils package-stage manifest schema is unsupported")
    entries = manifest.get("files")
    if not isinstance(entries, list):
        raise ValueError("OrbUtils package-stage manifest files must be an array")
    declared = {}
    for entry in entries:
        if not isinstance(entry, dict) or not isinstance(entry.get("path"), str):
            raise ValueError("OrbUtils package-stage manifest contains a malformed file record")
        relative = entry["path"]
        if relative in declared:
            raise ValueError(f"duplicate package-stage manifest path: {relative}")
        declared[relative] = entry
    if set(declared) != set(PACKAGE_FILES):
        raise ValueError("OrbUtils package-stage manifest file set differs from declared inventory")

    found: set[str] = set()
    for item in root.rglob("*"):
        relative = item.relative_to(root).as_posix()
        if item.is_symlink():
            raise ValueError(f"OrbUtils package stage contains a symlink: {relative}")
        if item.is_file():
            found.add(relative)
        elif not item.is_dir():
            raise ValueError(f"OrbUtils package stage contains a special file: {relative}")
    if found != set(PACKAGE_FILES):
        missing = sorted(set(PACKAGE_FILES) - found)
        unexpected = sorted(found - set(PACKAGE_FILES))
        raise ValueError(
            f"OrbUtils package stage file set mismatch; missing={missing}, unexpected={unexpected}"
        )

    for relative, expected_mode in PACKAGE_FILES.items():
        record = declared[relative]
        path = root / relative
        if record.get("mode") != format(expected_mode, "04o"):
            raise ValueError(f"package-stage manifest has an unexpected mode: {relative}")
        if record.get("size") != path.stat().st_size or record.get("sha256") != sha256(path):
            raise ValueError(f"package-stage content does not match build manifest: {relative}")
        os.chmod(path, expected_mode)


def unmount_redoxfs(mountpoint: Path) -> None:
    """Try the FUSE helper first, then umount; never silently leave a live mount."""
    commands = []
    fusermount = shutil.which("fusermount3") or shutil.which("fusermount")
    if fusermount:
        commands.append([fusermount, "-u", str(mountpoint)])
    commands.append(["umount", str(mountpoint)])
    failures = []
    for command in commands:
        try:
            subprocess.run(command, check=True)
        except subprocess.CalledProcessError as error:
            failures.append(f"{command[0]} exited {error.returncode}")
        if not os.path.ismount(mountpoint):
            return
    detail = "; ".join(failures) if failures else "mount remained active"
    raise RuntimeError(f"unable to unmount RedoxFS at {mountpoint}: {detail}")


def mount_redoxfs(redoxfs: Path, image: Path, mountpoint: Path) -> None:
    """Mount a complete Redox disk image; RedoxFS discovers its filesystem header."""
    subprocess.run([str(redoxfs), str(image), str(mountpoint)], check=True)


def validate_guest_root(root: Path) -> None:
    """Validate the mounted Redox userspace root, not the separate boot partition."""
    if root.is_symlink() or not root.is_dir():
        raise ValueError("mounted RedoxFS root is not a real directory")
    required_directories = ("etc", "usr", "usr/bin", "var")
    missing_directories = [name for name in required_directories if not (root / name).is_dir()]
    if missing_directories:
        raise ValueError(
            "mounted RedoxFS root is missing required userspace directories: "
            f"{missing_directories}"
        )
    if not (root / "filesystem.toml").is_file():
        raise ValueError("mounted RedoxFS root is missing filesystem.toml")


def copy_declared_files(source: Path, destination: Path, expected: dict[str, int]) -> list[dict]:
    records = []
    for relative, mode in sorted(expected.items()):
        rel = PurePosixPath(relative)
        target = destination.joinpath(*rel.parts)
        current = destination
        for part in rel.parts[:-1]:
            current = current / part
            if current.is_symlink():
                raise ValueError(f"guest destination traverses a symlink: {relative}")
        target.parent.mkdir(parents=True, exist_ok=True)
        if target.is_symlink():
            raise ValueError(f"guest destination is a symlink: {relative}")
        shutil.copyfile(source / relative, target)
        os.chmod(target, mode)
        records.append({
            "path": relative,
            "sha256": sha256(target),
            "size": target.stat().st_size,
            "mode": format(mode, "04o"),
        })
    return records


def compose(args: argparse.Namespace) -> dict:
    if os.geteuid() != 0:
        raise ValueError("candidate composition must run as root for block-image access and FUSE mounting")
    base = args.base_image
    output = args.output_image
    if base.is_symlink() or not base.is_file() or base.stat().st_size == 0:
        raise ValueError("base image must be a non-empty regular file, not a symlink")
    if output.exists() or output.is_symlink():
        raise ValueError(f"candidate output must not already exist: {output}")
    if base.resolve() == output.resolve():
        raise ValueError("candidate output must be distinct from the accepted base image")
    if args.expected_base_sha256 != ACCEPTED_IMAGE_SHA256:
        raise ValueError("expected base digest does not match the approved accepted-image identity")
    base_digest = sha256(base)
    if base_digest != args.expected_base_sha256:
        raise ValueError(f"accepted image digest mismatch: {base_digest}")

    restore_package_transport_modes(args.package_stage, args.package_stage_manifest)
    package_records = regular_tree(args.package_stage, PACKAGE_FILES, "OrbUtils package stage")
    overlay_records = regular_tree(
        args.overlay_root, OVERLAY_FILES, "L2 overlay", ("composition-manifest.json",)
    )
    overlay_manifest = json.loads(
        (args.overlay_root / "composition-manifest.json").read_text(encoding="utf-8")
    )
    if overlay_manifest.get("schema_version") != 1 or overlay_manifest.get("layer") != "L2":
        raise ValueError("L2 composition manifest has an unsupported schema")
    declared_overlay = {
        item.get("path"): item.get("sha256")
        for item in overlay_manifest.get("files", [])
        if isinstance(item, dict)
    }
    manifest_files = overlay_manifest.get("files")
    if not isinstance(manifest_files, list) or len(manifest_files) != len(declared_overlay):
        raise ValueError("L2 composition manifest contains malformed or duplicate file records")
    if declared_overlay != {item["path"]: item["sha256"] for item in overlay_records}:
        raise ValueError("L2 composition manifest does not bind the supplied overlay files")
    if not args.package_archive.is_file() or args.package_archive.is_symlink():
        raise ValueError("OrbUtils package archive is missing or is a symlink")
    if sha256(args.package_archive) != args.expected_package_sha256:
        raise ValueError("OrbUtils package archive checksum does not match its build evidence")
    if not args.reason.strip():
        raise ValueError("a non-empty composition reason is required")
    if not args.redoxfs.is_file() or not os.access(args.redoxfs, os.X_OK):
        raise ValueError("pinned RedoxFS host mount executable is missing or not executable")

    output.parent.mkdir(parents=True, exist_ok=True)
    shutil.copyfile(base, output)
    shutil.copystat(base, output)
    if output.stat().st_size != base.stat().st_size or sha256(output) != base_digest:
        raise ValueError("disposable image copy failed byte-for-byte verification")

    # Match the upstream Redox build system: mk/disk.mk mounts the complete
    # harddrive.img with redoxfs. RedoxFS scans its header ring itself; mounting
    # a guessed GPT partition as a standalone filesystem changes the block
    # address space and can expose an empty/wrong root.
    mountpoint = args.mountpoint
    if mountpoint.is_symlink():
        raise ValueError("RedoxFS mountpoint must not be a symlink")
    mountpoint.mkdir(parents=True, exist_ok=True)
    if any(mountpoint.iterdir()):
        raise ValueError("RedoxFS mountpoint must be empty")
    mounted = False
    try:
        mount_redoxfs(args.redoxfs, output, mountpoint)
        mounted = os.path.ismount(mountpoint)
        if not mounted:
            raise ValueError("RedoxFS command returned without mounting the accepted disk image")
        validate_guest_root(mountpoint)
        package_installed = copy_declared_files(args.package_stage, mountpoint, PACKAGE_FILES)
        overlay_installed = copy_declared_files(args.overlay_root, mountpoint, OVERLAY_FILES)
        for record in package_installed + overlay_installed:
            installed = mountpoint / record["path"]
            if sha256(installed) != record["sha256"]:
                raise ValueError(f"installed guest file checksum mismatch: {record['path']}")
        subprocess.run(["sync", "-f", str(output)], check=True)
    finally:
        if mounted or os.path.ismount(mountpoint):
            unmount_redoxfs(mountpoint)

    candidate_digest = sha256(output)
    if sha256(base) != base_digest:
        raise ValueError("accepted base image changed during candidate composition")
    if output.stat().st_size != base.stat().st_size:
        raise ValueError("candidate disk geometry changed during composition")
    evidence = {
        "schema_version": 1,
        "result": "composed-not-yet-guest-accepted",
        "reason": args.reason.strip(),
        "accepted_base_image": {
            "path": str(base),
            "sha256_before": base_digest,
            "sha256_after": sha256(base),
            "size_bytes": base.stat().st_size,
            "modified": False,
        },
        "candidate_image": {
            "path": str(output),
            "sha256": candidate_digest,
            "size_bytes": output.stat().st_size,
        },
        "orbutils_package_archive": {
            "path": str(args.package_archive),
            "sha256": sha256(args.package_archive),
            "size_bytes": args.package_archive.stat().st_size,
        },
        "redoxfs_host_tool": {
            "revision": REDOXFS_REVISION,
            "path": str(args.redoxfs),
            "mount_source": "complete disposable disk image",
            "filesystem_discovery": "RedoxFS header-ring scan, matching upstream mk/disk.mk",
        },
        "orbutils_package_files": package_installed,
        "l2_overlay_files": overlay_installed,
        "package_database": "not-updated; direct file replacement is for disposable acceptance only",
        "created_utc": time.strftime("%Y-%m-%dT%H:%M:%SZ", time.gmtime()),
        "full_os_build": "not-invoked",
    }
    args.evidence.parent.mkdir(parents=True, exist_ok=True)
    args.evidence.write_text(json.dumps(evidence, indent=2, sort_keys=True) + "\n", encoding="utf-8")
    return evidence


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--base-image", required=True, type=Path)
    parser.add_argument("--expected-base-sha256", required=True)
    parser.add_argument("--package-stage", required=True, type=Path)
    parser.add_argument("--package-archive", required=True, type=Path)
    parser.add_argument("--package-stage-manifest", required=True, type=Path)
    parser.add_argument("--expected-package-sha256", required=True)
    parser.add_argument("--overlay-root", required=True, type=Path)
    parser.add_argument("--output-image", required=True, type=Path)
    parser.add_argument("--evidence", required=True, type=Path)
    parser.add_argument("--redoxfs", required=True, type=Path)
    parser.add_argument("--mountpoint", required=True, type=Path)
    parser.add_argument("--reason", required=True)
    args = parser.parse_args()
    try:
        result = compose(args)
    except (OSError, ValueError, subprocess.CalledProcessError, json.JSONDecodeError) as error:
        print(f"branding-candidate: error: {error}", file=sys.stderr)
        return 1
    print(f"Disposable branded candidate composed: {result['candidate_image']['sha256']}")
    print(f"Accepted base unchanged: {result['accepted_base_image']['sha256_after']}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
