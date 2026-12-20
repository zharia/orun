#!/usr/bin/env python3
"""Validate and fingerprint the incremental Redox branding inputs.

This is a host-only tool. It never prepares Redox, invokes Podman/Make, edits a
guest image, or writes to the accepted runtime image.
"""
from __future__ import annotations

import argparse
import hashlib
import json
import re
import runpy
import shutil
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
BRAND_PATH = ROOT / "config/branding/brand.json"
LAYERS_PATH = ROOT / "config/branding/layers.json"
HEX = re.compile(r"^#[0-9A-Fa-f]{6}$")
REQUIRED_PALETTE = {
    "steel-azure": "#084386",
    "cool-horizon": "#64A6F7",
    "steel-azure-2": "#0B4587",
    "ink-black": "#020A13",
    "white": "#FFFFFF",
}


def load_json(path: Path) -> dict:
    try:
        value = json.loads(path.read_text(encoding="utf-8"))
    except (OSError, json.JSONDecodeError) as exc:
        raise ValueError(f"cannot read {path.relative_to(ROOT)}: {exc}") from exc
    if not isinstance(value, dict):
        raise ValueError(f"{path.relative_to(ROOT)} must contain a JSON object")
    return value


def validate() -> tuple[dict, dict]:
    brand = load_json(BRAND_PATH)
    layers = load_json(LAYERS_PATH)
    if brand.get("schema_version") != 1 or brand.get("identity") != "orun":
        raise ValueError("unsupported brand manifest schema or identity")
    palette = brand.get("palette")
    if not isinstance(palette, dict):
        raise ValueError("palette must be an object")
    if palette != REQUIRED_PALETTE:
        raise ValueError("canonical palette names/values differ from the approved identity")
    if any(not isinstance(value, str) or not HEX.fullmatch(value) for value in palette.values()):
        raise ValueError("palette values must be six-digit hexadecimal colours")
    navy = brand.get("derived_tokens", {}).get("orun-navy", {})
    if navy.get("value") != "#071B2D" or navy.get("status") != "proposed":
        raise ValueError("Orun Navy must remain a proposed derived token")
    graph = layers.get("layers")
    if layers.get("schema_version") != 1 or not isinstance(graph, dict):
        raise ValueError("unsupported layer manifest schema")
    for layer_id, layer in graph.items():
        if not isinstance(layer, dict):
            raise ValueError(f"{layer_id} must be an object")
        if not isinstance(layer.get("dependencies"), list) or not isinstance(layer.get("inputs"), list):
            raise ValueError(f"{layer_id} dependencies and inputs must be arrays")
        for rel in layer["inputs"]:
            candidate = (ROOT / rel).resolve()
            if ROOT not in candidate.parents or not candidate.is_file():
                raise ValueError(f"{layer_id} input is missing or escapes repository: {rel}")
    for layer_id, layer in graph.items():
        for dependency in layer["dependencies"]:
            if dependency not in graph:
                raise ValueError(f"{layer_id} has unknown dependency {dependency}")
    _check_acyclic(graph)
    return brand, layers


def _check_acyclic(graph: dict) -> None:
    visiting: set[str] = set()
    visited: set[str] = set()

    def visit(node: str) -> None:
        if node in visiting:
            raise ValueError(f"layer dependency cycle at {node}")
        if node in visited:
            return
        visiting.add(node)
        for dep in graph[node]["dependencies"]:
            visit(dep)
        visiting.remove(node)
        visited.add(node)

    for node in graph:
        visit(node)


def fingerprint(layer_id: str, graph: dict, memo: dict[str, str] | None = None) -> str:
    memo = memo if memo is not None else {}
    if layer_id in memo:
        return memo[layer_id]
    if layer_id not in graph:
        raise ValueError(f"unknown layer: {layer_id}")
    layer = graph[layer_id]
    records = {
        "schema_version": 1,
        "layer": layer_id,
        "name": layer["name"],
        "inputs": [],
        "dependencies": [],
    }
    for rel in sorted(layer["inputs"]):
        path = ROOT / rel
        records["inputs"].append({
            "path": rel,
            "sha256": hashlib.sha256(path.read_bytes()).hexdigest(),
        })
    for dep in sorted(layer["dependencies"]):
        records["dependencies"].append({
            "layer": dep,
            "fingerprint": fingerprint(dep, graph, memo),
        })
    encoded = json.dumps(records, sort_keys=True, separators=(",", ":")).encode()
    memo[layer_id] = hashlib.sha256(encoded).hexdigest()
    return memo[layer_id]


def build_assets(output: Path) -> None:
    output = output.resolve()
    if output == ROOT or ROOT in output.parents:
        raise ValueError('asset output must be outside the source checkout')
    if output.exists() and any(output.iterdir()):
        raise ValueError(f'asset output must be absent or empty: {output}')
    output.mkdir(parents=True, exist_ok=True)
    brand, _ = validate()
    ui = output / 'usr/share/ui'
    ui.mkdir(parents=True, exist_ok=True)
    wallpaper = ui / 'background.png'
    generator = ROOT / 'scripts/redox/generate-wallpaper.py'
    subprocess.run([sys.executable, str(generator), str(wallpaper)], check=True)
    header = wallpaper.read_bytes()[:24]
    if header[:8] != bytes.fromhex('89504e470d0a1a0a'):
        raise ValueError('wallpaper generator did not produce a PNG')
    width, height = int.from_bytes(header[16:20], 'big'), int.from_bytes(header[20:24], 'big')
    if (width, height) != (1920, 1080):
        raise ValueError(f'unexpected wallpaper dimensions: {width}x{height}')
    shutil.copyfile(BRAND_PATH, output / 'brand.json')
    shutil.copyfile(wallpaper, ui / 'login.png')
    records = {
        'schema_version': 1, 'layer': 'L1', 'identity': brand['identity'],
        'generator_version': runpy.run_path(str(generator))["VERSION"],
        'assets': [
            {'path': 'usr/share/ui/background.png', 'format': 'PNG', 'width': width, 'height': height, 'sha256': hashlib.sha256(wallpaper.read_bytes()).hexdigest()},
            {'path': 'usr/share/ui/login.png', 'format': 'PNG', 'width': width, 'height': height, 'sha256': hashlib.sha256((ui / 'login.png').read_bytes()).hexdigest()},
            {'path': 'brand.json', 'format': 'JSON', 'sha256': hashlib.sha256((output / 'brand.json').read_bytes()).hexdigest()},
        ],
        'provenance': {
            'generator': 'scripts/redox/generate-wallpaper.py',
            'generator_sha256': hashlib.sha256(generator.read_bytes()).hexdigest(),
            'brand_manifest': 'config/branding/brand.json',
            'brand_manifest_sha256': hashlib.sha256(BRAND_PATH.read_bytes()).hexdigest(),
        },
    }
    (output / 'asset-manifest.json').write_text(json.dumps(records, sort_keys=True, indent=2) + chr(10), encoding='utf-8')

def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    sub = parser.add_subparsers(dest="command", required=True)
    sub.add_parser("validate", help="validate brand tokens and layer graph")
    build = sub.add_parser("build-assets", help="build the isolated L1 identity asset bundle")
    build.add_argument("--output", type=Path, required=True)
    fp = sub.add_parser("fingerprint", help="print deterministic content fingerprint(s)")
    fp.add_argument("--layer", choices=["all", "L1", "L2", "L3"], default="all")
    args = parser.parse_args()
    try:
        _, manifest = validate()
        graph = manifest["layers"]
        if args.command == "validate":
            print("Brand tokens and layer graph are valid.")
        elif args.command == "build-assets":
            build_assets(args.output)
            print(f"L1 identity assets built at {args.output}")
        else:
            selected = list(graph) if args.layer == "all" else [args.layer]
            for layer_id in selected:
                print(f"{layer_id} {fingerprint(layer_id, graph)}")
    except ValueError as exc:
        print(f"branding: error: {exc}", file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
