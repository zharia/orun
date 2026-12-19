#!/usr/bin/env python3
"""Compose a validated, data-only Redox overlay in a disposable output tree."""
from __future__ import annotations

import argparse
import hashlib
import json
import os
import shutil
import sys
from pathlib import Path, PurePosixPath

ROOT = Path(__file__).resolve().parents[2]
MAPPING = ROOT / "config/branding/overlay/overlay.json"


def sha256(path: Path) -> str:
    digest = hashlib.sha256()
    with path.open("rb") as stream:
        for block in iter(lambda: stream.read(1024 * 1024), b""):
            digest.update(block)
    return digest.hexdigest()


def safe_relative(value: str) -> PurePosixPath:
    if not isinstance(value, str) or not value or "\x00" in value:
        raise ValueError(f"unsafe overlay path: {value!r}")
    path = PurePosixPath(value)
    if path.is_absolute() or not path.parts or any(part in ("", ".", "..") for part in path.parts):
        raise ValueError(f"unsafe overlay path: {value}")
    if "\\" in value or ":" in value:
        raise ValueError(f"unsafe overlay path: {value}")
    return path


def reject_symlink_components(path: Path, label: str) -> Path:
    """Reject symlinks in the entire lexical absolute path, including ancestors."""
    absolute = Path(os.path.abspath(path))
    current = Path(absolute.anchor)
    for part in absolute.parts[1:]:
        current = current / part
        if current.is_symlink():
            raise ValueError(f"{label} path contains a symlink: {current}")
    return absolute


def bundle_file(bundle: Path, relative: PurePosixPath) -> Path:
    """Resolve an L1 file without following symlinks in any path component."""
    current = bundle
    for part in relative.parts:
        if current.is_symlink():
            raise ValueError(f"L1 bundle path traverses a symlink: {relative.as_posix()}")
        current = current / part
    if current.is_symlink():
        raise ValueError(f"L1 bundle path is a symlink: {relative.as_posix()}")
    if not current.is_file():
        raise ValueError(f"L1 asset is not a regular file: {relative.as_posix()}")
    return current


def load_bundle(bundle: Path) -> dict:
    if bundle.is_symlink():
        raise ValueError("L1 bundle directory must not be a symlink")
    if not bundle.is_dir():
        raise ValueError("L1 bundle must be a real directory")
    manifest_path = bundle_file(bundle, PurePosixPath("asset-manifest.json"))
    manifest = json.loads(manifest_path.read_text(encoding="utf-8"))
    if not isinstance(manifest, dict):
        raise ValueError("L1 asset manifest must be a JSON object")
    if manifest.get("schema_version") != 1 or manifest.get("layer") != "L1":
        raise ValueError("unsupported L1 asset manifest")
    assets = manifest.get("assets")
    if not isinstance(assets, list) or not assets:
        raise ValueError("L1 asset manifest must contain a non-empty assets array")
    seen = set()
    for item in assets:
        if not isinstance(item, dict) or not isinstance(item.get("path"), str):
            raise ValueError("malformed L1 asset record")
        rel = safe_relative(item["path"])
        if rel.as_posix() in seen:
            raise ValueError(f"duplicate L1 asset path: {rel.as_posix()}")
        seen.add(rel.as_posix())
        expected = item.get("sha256")
        if not isinstance(expected, str) or len(expected) != 64 or any(c not in "0123456789abcdef" for c in expected):
            raise ValueError(f"invalid L1 asset checksum: {rel.as_posix()}")
        source = bundle_file(bundle, rel)
        if sha256(source) != expected:
            raise ValueError(f"L1 asset missing or checksum mismatch: {item['path']}")
    return manifest


def load_mapping() -> dict:
    mapping = json.loads(MAPPING.read_text(encoding="utf-8"))
    if not isinstance(mapping, dict) or mapping.get("schema_version") != 1:
        raise ValueError("unsupported overlay mapping")
    entries = mapping.get("files")
    if not isinstance(entries, list) or not entries:
        raise ValueError("overlay mapping must contain a non-empty files array")
    for index, entry in enumerate(entries):
        if not isinstance(entry, dict):
            raise ValueError(f"overlay mapping entry {index} must be an object")
        for field in ("source", "target", "mode", "owner", "group", "purpose"):
            if not isinstance(entry.get(field), str) or not entry[field].strip():
                raise ValueError(f"overlay mapping entry {index} has invalid {field}")
        safe_relative(entry["source"])
        safe_relative(entry["target"])
        if entry["mode"] != "0644":
            raise ValueError(f"unsafe overlay mode: {entry['mode']}")
    return mapping


def compose(bundle: Path, output: Path) -> None:
    # Preserve lexical paths so symlinks in ancestors cannot be hidden by resolve().
    bundle = reject_symlink_components(bundle, "L1 bundle")
    output = reject_symlink_components(output, "overlay output")
    if not bundle.is_dir():
        raise ValueError("L1 bundle must be a real directory")
    if output == ROOT or ROOT in output.parents or output == bundle or bundle in output.parents:
        raise ValueError("overlay output must be an isolated directory outside source and bundle")
    if output.exists() and any(output.iterdir()):
        raise ValueError(f"overlay output must be absent or empty: {output}")
    l1 = load_bundle(bundle)
    mapping = load_mapping()
    output.mkdir(parents=True, exist_ok=True)
    records = []
    targets = set()
    declared = {asset["path"] for asset in l1["assets"]}
    for entry in mapping["files"]:
        source_rel = safe_relative(entry["source"])
        target_rel = safe_relative(entry["target"])
        if target_rel.as_posix() in targets:
            raise ValueError(f"duplicate overlay target: {target_rel.as_posix()}")
        targets.add(target_rel.as_posix())
        if entry["source"] not in declared:
            raise ValueError(f"overlay source is not declared by L1: {entry['source']}")
        source = bundle_file(bundle, source_rel)
        mode = int(entry["mode"], 8)
        target = output.joinpath(*target_rel.parts)
        target.parent.mkdir(parents=True, exist_ok=True)
        shutil.copyfile(source, target)
        os.chmod(target, mode)
        records.append({
            "path": target_rel.as_posix(),
            "sha256": sha256(target),
            "size": target.stat().st_size,
            "owner": entry["owner"],
            "group": entry["group"],
            "mode": format(mode, "04o"),
            "purpose": entry["purpose"],
        })
    composition = {
        "schema_version": 1,
        "layer": "L2",
        "l1_manifest_sha256": sha256(bundle / "asset-manifest.json"),
        "overlay_mapping_sha256": sha256(MAPPING),
        "files": records,
        "note": "Staged overlay tree only; not installed into or merged with a Redox image.",
    }
    (output / "composition-manifest.json").write_text(
        json.dumps(composition, sort_keys=True, indent=2) + "\n", encoding="utf-8"
    )


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--bundle", type=Path, required=True)
    parser.add_argument("--output", type=Path, required=True)
    args = parser.parse_args()
    try:
        compose(args.bundle, args.output)
    except (OSError, ValueError, KeyError, TypeError, json.JSONDecodeError) as exc:
        print(f"branding-overlay: error: {exc}", file=sys.stderr)
        return 1
    print(f"Validated L2 overlay staged at {args.output}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
