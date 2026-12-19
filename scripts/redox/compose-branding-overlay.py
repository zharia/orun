#!/usr/bin/env python3
"""Compose a validated, data-only Redox overlay in a disposable output tree."""
from __future__ import annotations

import argparse
import hashlib
import json
import os
import shutil
import stat
import sys
import tempfile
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
    path = PurePosixPath(value)
    if path.is_absolute() or not path.parts or any(part in ("", ".", "..") for part in path.parts):
        raise ValueError(f"unsafe overlay path: {value}")
    if "\\" in value or ":" in value:
        raise ValueError(f"unsafe overlay path: {value}")
    return path


def load_bundle(bundle: Path) -> dict:
    if bundle.is_symlink() or not bundle.is_dir():
        raise ValueError("L1 bundle must be a real directory")
    manifest_path = bundle / "asset-manifest.json"
    manifest = json.loads(manifest_path.read_text(encoding="utf-8"))
    if manifest.get("schema_version") != 1 or manifest.get("layer") != "L1":
        raise ValueError("unsupported L1 asset manifest")
    for item in manifest.get("assets", []):
        rel = safe_relative(item["path"])
        source = bundle.joinpath(*rel.parts)
        if source.is_symlink() or not source.is_file() or sha256(source) != item["sha256"]:
            raise ValueError(f"L1 asset missing or checksum mismatch: {item['path']}")
    return manifest


def compose(bundle: Path, output: Path) -> None:
    bundle = bundle.resolve()
    output = output.resolve()
    if output == ROOT or ROOT in output.parents or output == bundle or bundle in output.parents:
        raise ValueError("overlay output must be an isolated directory outside source and bundle")
    if output.exists() and any(output.iterdir()):
        raise ValueError(f"overlay output must be absent or empty: {output}")
    l1 = load_bundle(bundle)
    mapping = json.loads(MAPPING.read_text(encoding="utf-8"))
    if mapping.get("schema_version") != 1 or not isinstance(mapping.get("files"), list):
        raise ValueError("unsupported overlay mapping")
    output.mkdir(parents=True, exist_ok=True)
    records = []
    for entry in mapping["files"]:
        source_rel = safe_relative(entry["source"])
        target_rel = safe_relative(entry["target"])
        source = bundle.joinpath(*source_rel.parts)
        if source.is_symlink() or not source.is_file():
            raise ValueError(f"overlay source is not a regular file: {entry['source']}")
        if not any(asset["path"] == entry["source"] for asset in l1["assets"]):
            raise ValueError(f"overlay source is not declared by L1: {entry['source']}")
        mode = int(entry["mode"], 8)
        if mode & 0o7000 or mode & 0o022 or mode != 0o644:
            raise ValueError(f"unsafe overlay mode: {entry['mode']}")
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
        json.dumps(composition, sort_keys=True, indent=2) + "\\n", encoding="utf-8"
    )


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--bundle", type=Path, required=True)
    parser.add_argument("--output", type=Path, required=True)
    args = parser.parse_args()
    try:
        compose(args.bundle, args.output)
    except (OSError, ValueError, KeyError, json.JSONDecodeError) as exc:
        print(f"branding-overlay: error: {exc}", file=sys.stderr)
        return 1
    print(f"Validated L2 overlay staged at {args.output}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
