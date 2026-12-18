#!/usr/bin/env python3
"""Apply the Redox-only libssh2 receive-flags compatibility adjustment."""
from pathlib import Path
import sys
def main() -> int:
    if len(sys.argv) != 2:
        raise SystemExit("usage: patch-libssh2-recipe.py PATH/TO/recipe.toml")
    recipe_path = Path(sys.argv[1])
    if not recipe_path.is_file():
        raise SystemExit(f"libssh2 recipe not found: {recipe_path}")
    source = recipe_path.read_text(encoding="utf-8")
    if "libssh2-1.10.0.tar.gz" not in source:
        raise SystemExit("unexpected libssh2 source version in Redox recipe")
    build_start = source.find("[build]")
    if build_start < 0:
        raise SystemExit("libssh2 recipe has no [build] section")
    script_start = source.find('script = """', build_start)
    if script_start < 0:
        raise SystemExit("libssh2 recipe has no build script")
    body_start = source.find("\n", script_start) + 1
    body_end = source.find('\n"""', body_start)
    if body_end < 0:
        raise SystemExit("libssh2 build script has no closing triple quote")
    body = source[body_start:body_end]
    marker = "Redox libssh2: MSG_NOSIGNAL disabled for recv; retained for send"
    if marker in body:
        print("Redox libssh2 receive-flags recipe adjustment already present")
        return 0
    if "cookbook_configure" not in body:
        raise SystemExit("libssh2 build script lacks cookbook_configure")
    adjustment = """awk '
  !done && index($0, "#define LIBSSH2_SOCKET_RECV_FLAGS(session)") == 1 {
    print
    if (getline <= 0) exit 1
    print "    0"
    done = 1
    next
  }
  { print }
  END { if (!done) exit 1 }
' "$COOKBOOK_SOURCE/src/libssh2_priv.h" > "$COOKBOOK_SOURCE/src/libssh2_priv.h.tmp"
mv "$COOKBOOK_SOURCE/src/libssh2_priv.h.tmp" "$COOKBOOK_SOURCE/src/libssh2_priv.h"
test "$(grep -A1 -m1 '^#define LIBSSH2_SOCKET_RECV_FLAGS(session)' "$COOKBOOK_SOURCE/src/libssh2_priv.h" | tail -n1)" = "    0"
echo "Redox libssh2: MSG_NOSIGNAL disabled for recv; retained for send"
"""
    body = body.replace("cookbook_configure", adjustment + "cookbook_configure", 1)
    recipe_path.write_text(
        source[:body_start] + body + source[body_end:],
        encoding="utf-8",
    )
    print("Applied Redox libssh2 receive-flags compatibility adjustment")
    return 0
if __name__ == "__main__":
    raise SystemExit(main())
