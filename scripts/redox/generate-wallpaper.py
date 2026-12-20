#!/usr/bin/env python3
"""Generate original, deterministic Deep Azure-dyed figured-timber Ọ̀run wallpaper PNG."""
from __future__ import annotations
import argparse
import math
import struct
import zlib
from pathlib import Path

VERSION = "2"
WIDTH = 1920
HEIGHT = 1080


def chunk(kind: bytes, data: bytes) -> bytes:
    body = kind + data
    return struct.pack(">I", len(data)) + body + struct.pack(">I", zlib.crc32(body) & 0xFFFFFFFF)


def pixel(x: int, y: int) -> tuple[int, int, int]:
    # One continuous piece of figured timber. Nested cathedral figure and
    # naturally wandering longitudinal grain are dyed Azure throughout;
    # there is deliberately no brown substrate or separate horizon panel.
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

    # Dye penetrates the whole material: Ink Black blue recesses transition
    # into Steel Azure ridges. Channel ratios remain unmistakably blue.
    dye = max(0.0, min(1.0, 0.34 + 0.66 * figure + 0.018 * fine))
    r = 2.0 + 6.0 * dye
    g = 10.0 + 57.0 * dye
    b = 19.0 + 115.0 * dye

    # Subtle directional satin reflection; no separate horizon or bright wash.
    sheen = math.exp(-(((u - 0.68) / 0.48) ** 2 + ((v - 0.28) / 0.62) ** 2))
    sheen *= (0.018 + 0.028 * figure)
    r += 1.0 * sheen
    g += 22.0 * sheen
    b += 43.0 * sheen

    # Quiet lower field, retaining the same continuous dyed material.
    lower = max(0.0, (v - 0.72) / 0.28)
    r *= 1.0 - 0.10 * lower
    g *= 1.0 - 0.10 * lower
    b *= 1.0 - 0.10 * lower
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
