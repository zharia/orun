#!/usr/bin/env python3
"""Pin OrbUtils in the Redox Cookbook recipe and apply the Orun guest theme.

The pin is deliberately independent of the accepted image: it affects future,
explicit package/image builds only. The source patch runs inside the Cookbook
package build after the immutable source has been fetched.
"""
from __future__ import annotations

from pathlib import Path
import sys

ORBUTILS_REVISION = "8ac499e054924b3445effe2c26ef4245b91e99cb"
MARKER = "ORUN_BRANDING_PATCH_V1"


def patch_recipe(path: Path) -> None:
    source = path.read_text(encoding="utf-8")
    if 'git = "https://gitlab.redox-os.org/redox-os/orbutils.git"' not in source:
        raise ValueError("OrbUtils recipe source URL differs from the audited upstream recipe")
    if f'rev = "{ORBUTILS_REVISION}"' not in source:
        source = source.replace(
            'git = "https://gitlab.redox-os.org/redox-os/orbutils.git"',
            'git = "https://gitlab.redox-os.org/redox-os/orbutils.git"\n'
            f'rev = "{ORBUTILS_REVISION}"',
            1,
        )
    build_start = source.find("[build]")
    script_start = source.find('script = """', build_start)
    body_start = source.find("\n", script_start) + 1
    body_end = source.find('\n"""', body_start)
    if min(build_start, script_start, body_start) < 0 or body_end < 0:
        raise ValueError("OrbUtils recipe build script structure is not recognised")
    body = source[body_start:body_end]
    if MARKER not in body:
        patch = r'''# ORUN_BRANDING_PATCH_V1: source-pinned guest palette and PNG wallpaper fallback.
python3 - "$COOKBOOK_SOURCE" <<'PY'
from pathlib import Path
import sys
root = Path(sys.argv[1])
def replace(rel, old, new):
    path = root / rel
    text = path.read_text(encoding="utf-8")
    if rel == "orbutils/src/background/main.rs" and 'for name in &["/usr/share/ui/background.png"' in text:
        return
    if old not in text:
        if new in text:
            return
        raise SystemExit(f"Orun branding patch context mismatch: {rel}")
    path.write_text(text.replace(old, new), encoding="utf-8")

replace("launcher/src/theme.rs",
    "Color::rgba(0x1B, 0x1B, 0x1B, 224)",
    "Color::rgba(0x02, 0x0A, 0x13, 232)")
replace("launcher/src/theme.rs",
    "Color::rgba(0x36, 0x36, 0x36, 224)",
    "Color::rgba(0x08, 0x43, 0x86, 240)")
replace("launcher/src/theme.rs",
    "Color::rgb(0xE7, 0xE7, 0xE7)",
    "Color::rgb(0xFF, 0xFF, 0xFF)")
replace("orbutils/src/orblogin/main.rs",
    "Color::rgb(39, 72, 105)", "Color::rgb(8, 67, 134)")
replace("orbutils/src/orblogin/main.rs",
    "Color::rgb(59, 102, 135)", "Color::rgb(100, 166, 247)")
replace("orbutils/src/orblogin/main.rs",
    "Color::rgb(29, 29, 29)", "Color::rgb(2, 10, 19)")
replace("orbutils/src/background/main.rs",
    '    "/usr/share/ui/background.jpg".to_string()',
    '    for name in &["/usr/share/ui/background.png", "/usr/share/ui/background.jpg"] {\\n'
    '        if std::path::Path::new(name).is_file() {\\n'
    '            return (*name).to_string();\\n'
    '        }\\n'
    '    }\\n'
    '    "/usr/share/ui/background.jpg".to_string()')
print("Applied Orun OrbUtils palette and system wallpaper fallback")
PY
'''
        if "DYNAMIC_INIT" not in body:
            raise ValueError("OrbUtils build script lacks DYNAMIC_INIT")
        body = body.replace("DYNAMIC_INIT\n", "DYNAMIC_INIT\n" + patch, 1)
    path.write_text(source[:body_start] + body + source[body_end:], encoding="utf-8")


def main() -> int:
    if len(sys.argv) != 2:
        print("usage: patch-orbutils-recipe.py PATH/TO/recipes/gui/orbutils/recipe.toml", file=sys.stderr)
        return 2
    try:
        patch_recipe(Path(sys.argv[1]))
    except (OSError, ValueError) as exc:
        print(f"orbutils recipe patch: error: {exc}", file=sys.stderr)
        return 1
    print(f"OrbUtils recipe pinned to {ORBUTILS_REVISION}; Orun source patch enabled")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
