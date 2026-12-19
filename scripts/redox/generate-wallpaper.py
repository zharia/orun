#!/usr/bin/env python3
"""Generate original, deterministic dark figured-walnut Ọ̀run wallpaper PNG."""
from __future__ import annotations

import argparse
import math
import struct
import zlib
from pathlib import Path

VERSION = "1"
WIDTH = 1920
HEIGHT = 1080


def chunk(kind: bytes, data: bytes) -> bytes:
    body = kind + data
    return struct.pack(">I", len(data)) + body + struct.pack(">I", zlib.crc32(body) & 0xFFFFFFFF)


def pixel(x: int, y: int) -> tuple[int, int, int]:
    # Distorted longitudinal grain with nested cathedral figure and restrained
    # mineral-blue light at the upper-right horizon.
    u = x / (WIDTH - 1)
    v = y / (HEIGHT - 1)
    warp = (
        0.11 * math.sin(v * 8.2 + math.sin(u * 5.4) * 1.7)
        + 0.035 * math.sin(v * 27.0 + u * 3.1)
        + 0.018 * math.sin(v * 71.0 - u * 8.0)
    )
    grain = math.sin((v + warp + 0.025 * math.sin(u * 12.0)) * 115.0)
    cathedral = math.sin((u - 0.53) * 8.0 + math.sin(v * 4.2) * 1.8)
    figure = (0.5 + 0.5 * math.cos((grain * 0.72 + cathedral * 0.28) * 2.4)) ** 5
    fine = math.sin(v * 510.0 + math.sin(u * 19.0) * 2.0) * 0.5
    shade = 0.70 + 0.24 * figure + 0.035 * fine
    edge = 0.84 + 0.16 * math.sin(math.pi * u) * math.sin(math.pi * v)
    r = 29.0 * shade * edge
    g = 17.0 * shade * edge
    b = 13.0 * shade * edge
    # A subdued Azure horizon, fading naturally into the walnut field.
    horizon = math.exp(-((v - (0.20 + 0.035 * math.sin(u * 4.0))) / 0.11) ** 2)
    horizon *= max(0.0, (u - 0.42) / 0.58) ** 1.7 * 0.22
    r += 4.0 * horizon
    g += 20.0 * horizon
    b += 43.0 * horizon
    # Deep navy lower field preserves quiet space behind working content.
    lower = max(0.0, (v - 0.68) / 0.32)
    r *= 1.0 - 0.20 * lower
    g *= 1.0 - 0.17 * lower
    b += 2.0 * lower
    return tuple(max(0, min(255, int(c))) for c in (r, g, b))


def generate(destination: Path) -> None:
    destination.parent.mkdir(parents=True, exist_ok=True)
    compressor = zlib.compressobj(level=9)
    compressed = bytearray()
    stride = WIDTH * 3
    for y in range(HEIGHT):
        row = bytearray(stride + 1)
        for x in range(WIDTH):
            offset = 1 + x * 3
            row[offset:offset + 3] = bytes(pixel(x, y))
        compressed.extend(compressor.compress(row))
    compressed.extend(compressor.flush())
    data = (
        b"\x89PNG\r\n\x1a\n"
        + chunk(b"IHDR", struct.pack(">2I5B", WIDTH, HEIGHT, 8, 2, 0, 0, 0))
        + chunk(b"tEXt", b"Software\x00Orun deterministic wallpaper generator " + VERSION.encode())
        + chunk(b"IDAT", bytes(compressed))
        + chunk(b"IEND", b"")
    )
    destination.write_bytes(data)


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("output", type=Path)
    args = parser.parse_args()
    generate(args.output)
    print(f"Generated {WIDTH}x{HEIGHT} RGB PNG: {args.output}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
