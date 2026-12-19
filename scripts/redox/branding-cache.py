#!/usr/bin/env python3
"""Create and verify content manifests for isolated branding-layer artefacts."""
from __future__ import annotations

import argparse
import hashlib
import json
import os
import sys
import tempfile
from pathlib import Path


def digest(path: Path) -> str:
    hasher = hashlib.sha256()
    with path.open("rb") as stream:
        for chunk in iter(lambda: stream.read(1024 * 1024), b""):
            hasher.update(chunk)
    return hasher.hexdigest()


def inventory(root: Path) -> list[dict]:
    if not root.is_dir() or root.is_symlink():
        raise ValueError(f"artifact root must be a real directory: {root}")
    entries = []
    for path in sorted(root.rglob("*")):
        if path.is_symlink():
            raise ValueError(f"symlinks are forbidden in branding artefacts: {path}")
        if path.is_dir():
            continue
        if not path.is_file():
            raise ValueError(f"non-regular artifact is forbidden: {path}")
        rel = path.relative_to(root).as_posix()
        if rel.startswith("/") or ".." in Path(rel).parts:
            raise ValueError(f"unsafe artifact path: {rel}")
        entries.append({"path": rel, "size": path.stat().st_size, "sha256": digest(path)})
    return entries


def seal(root: Path, manifest: Path, layer: str, key: str) -> None:
    if manifest.resolve().is_relative_to(root.resolve()):
        raise ValueError("manifest must be stored outside the artifact root")
    payload = {
        "schema_version": 1,
        "layer": layer,
        "fingerprint": key,
        "files": inventory(root),
    }
    manifest.parent.mkdir(parents=True, exist_ok=True)
    fd, temporary = tempfile.mkstemp(prefix=".branding-manifest-", dir=manifest.parent)
    try:
        with os.fdopen(fd, "w", encoding="utf-8") as stream:
            json.dump(payload, stream, sort_keys=True, separators=(",", ":"))
            stream.write("\n")
            stream.flush()
            os.fsync(stream.fileno())
        os.replace(temporary, manifest)
    finally:
        if os.path.exists(temporary):
            os.unlink(temporary)


def verify(root: Path, manifest: Path, layer: str, key: str) -> None:
    try:
        payload = json.loads(manifest.read_text(encoding="utf-8"))
    except (OSError, json.JSONDecodeError) as exc:
        raise ValueError(f"cannot read artifact manifest: {exc}") from exc
    if payload.get("schema_version") != 1 or payload.get("layer") != layer:
        raise ValueError("artifact manifest schema or layer mismatch")
    if payload.get("fingerprint") != key:
        raise ValueError("artifact fingerprint mismatch")
    expected = payload.get("files")
    if not isinstance(expected, list):
        raise ValueError("artifact manifest files must be an array")
    actual = inventory(root)
    if actual != expected:
        raise ValueError("artifact inventory or checksum mismatch")
    print(f"Verified {len(actual)} files for {layer} ({key}).")


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    sub = parser.add_subparsers(dest="command", required=True)
    for name in ("seal", "verify"):
        command = sub.add_parser(name)
        command.add_argument("--root", type=Path, required=True)
        command.add_argument("--manifest", type=Path, required=True)
        command.add_argument("--layer", required=True)
        command.add_argument("--fingerprint", required=True)
    args = parser.parse_args()
    try:
        if args.command == "seal":
            seal(args.root, args.manifest, args.layer, args.fingerprint)
            print(f"Sealed {args.layer} artifact manifest: {args.manifest}")
        else:
            verify(args.root, args.manifest, args.layer, args.fingerprint)
    except (OSError, ValueError) as exc:
        print(f"branding-cache: error: {exc}", file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
