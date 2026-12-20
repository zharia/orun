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


def restore_package_transport_modes(root: Path) -> None:
    """Restore declared modes lost when Actions transports individual files.

    Content is still checked against the package artifact's independently
    verified archive digest. This routine changes metadata only; it refuses
    symlinks, special files, missing files and unexpected paths.
    """
    if root.is_symlink() or not root.is_dir():
        raise ValueError("OrbUtils package stage must be a real directory")
    found: set[str] = set()
    for item in root.rglob("*"):
        relative = item.relative_to(root).as_posix()
        if item.is_symlink():
            raise ValueError(f"OrbUtils package stage contains a symlink: {relative}")
        if item.is_file():
            found.add(relative)
        elif not item.is_dir():
            raise ValueError(f"OrbUtils package stage contains a special file: {relative}")
    expected = set(PACKAGE_FILES)
    if found != expected:
        missing = sorted(expected - found)
        unexpected = sorted(found - expected)
        raise ValueError(
            f"OrbUtils package stage file set mismatch; missing={missing}, unexpected={unexpected}"
        )
    for relative, mode in PACKAGE_FILES.items():
        os.chmod(root / relative, mode)


def partition_geometry(image: Path, partition_number: int = 3) -> tuple[int, int]:
    """Return byte offset and byte length for the RedoxFS GPT partition."""
    result = subprocess.run(
        ["sfdisk", "--json", str(image)],
        check=True, capture_output=True, text=True,
    )
    data = json.loads(result.stdout)
    table = data.get("partitiontable", {})
    if table.get("label") != "gpt":
        raise ValueError("accepted disk is not GPT-partitioned")
    partitions = table.get("partitions")
    if not isinstance(partitions, list):
        raise ValueError("GPT partition table has no partition list")
    selected = None
    for item in partitions:
        node = item.get("node", "")
        # Avoid treating partition 13 as partition 3.
        if isinstance(node, str) and re.search(r"(?<![0-9])" + str(partition_number) + r"$", node):
            if selected is not None:
                raise ValueError(f"GPT partition {partition_number} is ambiguous")
            selected = item
    if selected is None:
        raise ValueError(f"GPT partition {partition_number} is missing")
    start, size = selected.get("start"), selected.get("size")
    sector_size = table.get("sectorsize", 512)
    if not all(isinstance(value, int) and value > 0 for value in (start, size, sector_size)):
        raise ValueError("GPT RedoxFS partition geometry is invalid")
    image_sectors = image.stat().st_size // sector_size
    if start + size > image_sectors:
        raise ValueError("GPT RedoxFS partition extends beyond the disk image")
    return start * sector_size, size * sector_size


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
        raise ValueError("candidate composition must run as root for loop-device and FUSE access")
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

    restore_package_transport_modes(args.package_stage)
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

    offset, length = partition_geometry(output)
    mountpoint = args.mountpoint
    if mountpoint.is_symlink():
        raise ValueError("RedoxFS mountpoint must not be a symlink")
    mountpoint.mkdir(parents=True, exist_ok=True)
    if any(mountpoint.iterdir()):
        raise ValueError("RedoxFS mountpoint must be empty")
    loop_device = None
    mounted = False
    try:
        attached = subprocess.run(
            ["losetup", "--find", "--show", "--offset", str(offset),
             "--sizelimit", str(length), str(output)],
            check=True, capture_output=True, text=True,
        )
        loop_device = attached.stdout.strip()
        if not loop_device.startswith("/dev/loop"):
            raise ValueError(f"losetup returned an unexpected device: {loop_device}")
        subprocess.run([str(args.redoxfs), loop_device, str(mountpoint)], check=True)
        mounted = os.path.ismount(mountpoint)
        if not mounted:
            raise ValueError("RedoxFS command returned without mounting the candidate partition")
        if not (mountpoint / "boot/kernel").is_file():
            raise ValueError("mounted filesystem does not contain the expected Redox /boot/kernel")
        package_installed = copy_declared_files(args.package_stage, mountpoint, PACKAGE_FILES)
        overlay_installed = copy_declared_files(args.overlay_root, mountpoint, OVERLAY_FILES)
        for record in package_installed + overlay_installed:
            installed = mountpoint / record["path"]
            if sha256(installed) != record["sha256"]:
                raise ValueError(f"installed guest file checksum mismatch: {record['path']}")
        subprocess.run(["sync", "-f", str(output)], check=True)
    finally:
        try:
            if mounted or os.path.ismount(mountpoint):
                unmount = shutil.which("fusermount3") or shutil.which("fusermount")
                if unmount:
                    command = [unmount, "-u", str(mountpoint)]
                    subprocess.run(command, check=True)
                else:
                    subprocess.run(["umount", str(mountpoint)], check=True)
        finally:
            if loop_device:
                subprocess.run(["losetup", "-d", loop_device], check=True)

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
            "partition_number": 3,
            "partition_offset_bytes": offset,
            "partition_size_bytes": length,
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
