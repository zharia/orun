#!/usr/bin/env bash
set -euo pipefail
source "$(dirname -- "${BASH_SOURCE[0]}")/common.sh"

validate_pin
need git

daemon_recipe="$ORUN_ROOT/patches/redox/0002-orun-sftp-daemon-package.patch"
grep -Fq 'COOKBOOK_SOURCE="${COOKBOOK_SOURCE}/crates/orun-sftp-daemon"' "$daemon_recipe" ||
  die "daemon cookbook recipe must set the active source directory to its standalone Cargo package"
grep -Fq 'dependencies = ["libssh2", "openssl3"]' "$daemon_recipe" ||
  die "SFTP daemon recipe must depend on the packaged Redox libssh2 library"
grep -Fq 'LIBSSH2_SYS_USE_PKG_CONFIG=1' "$daemon_recipe" ||
  die "SFTP daemon must link the packaged libssh2 rather than build a vendored copy"
grep -Fq 'OPENSSL_NO_VENDOR=1' "$daemon_recipe" ||
  die "SFTP daemon must link the packaged Redox OpenSSL library"
grep -Fq 'cookbook_cargo' "$daemon_recipe" ||
  die "SFTP recipe must invoke the Redox Cargo cross-compilation helper"
if grep -Fq 'PACKAGE_PATH=' "$daemon_recipe"; then
  die "SFTP recipes must not use the ineffective PACKAGE_PATH override"
fi

kernel_pin_patch="$ORUN_ROOT/patches/redox/0004-pin-kernel-source.patch"
# This kernel revision includes StdFsCallKind::Frenameat (15) and
# StdFsCallKind::Flinkat (16). Older pins reject Frenameat in the kernel
# before the request reaches redox-scheme or the SFTP scheme handler.
grep -Fq 'rev = "24b4775f12f23b2fe3b86c31085fa1cc8edec52a"' "$kernel_pin_patch" ||
  die "kernel recipe must pin a revision that supports the Redox Frenameat/Flinkat standard-call ABI"

fstools_patch="$ORUN_ROOT/patches/redox/0003-fstools-cargo-workspace-boundary.patch"
grep -Fq "installer/source/Cargo.toml" "$fstools_patch" ||
  die "Redox host-tools patch must isolate the installer Cargo package"
grep -Fq "installer/source/gui/Cargo.toml" "$fstools_patch" ||
  die "Redox host-tools patch must isolate the excluded installer GUI Cargo package"
grep -Fq "redoxfs/source/Cargo.toml" "$fstools_patch" ||
  die "Redox host-tools patch must isolate the RedoxFS Cargo package"
grep -Fq '[workspace]' "$fstools_patch" ||
  die "Redox host-tools patch must append standalone workspace declarations"

tmp_root="$(mktemp -d)"
trap 'rm -rf "$tmp_root"' EXIT
checkout="$tmp_root/redox"

git clone --filter=blob:none --no-checkout "$REDOX_SOURCE_URL" "$checkout"
git -C "$checkout" fetch --no-tags --depth 1 origin "$REDOX_REVISION"
git -C "$checkout" checkout --detach "$REDOX_REVISION"

patch_files=( "$ORUN_ROOT"/patches/redox/*.patch )
(( ${#patch_files[@]} > 0 )) || die "no upstream Redox patches are available"
for patch_file in "${patch_files[@]}"; do
  [[ -s "$patch_file" ]] || die "empty Redox patch: $patch_file"
  git -C "$checkout" apply --check "$patch_file" ||
    die "Redox patch does not apply to pinned revision: $patch_file"
  git -C "$checkout" apply "$patch_file"
  printf 'Applied %s\n' "$(basename "$patch_file")"
done

python3 "$ORUN_ROOT/scripts/redox/patch-libssh2-recipe.py" \
  "$checkout/recipes/libs/libssh2/recipe.toml"

python3 - "$checkout/recipes/core/orun-sftp-daemon/recipe.toml" <<'PY'
import sys
import tomllib
from pathlib import Path

recipe = tomllib.loads(Path(sys.argv[1]).read_text(encoding="utf-8"))
build = set(recipe.get("build", {}).get("dependencies", []))
runtime = set(recipe.get("package", {}).get("dependencies", []))
assert {"libssh2", "openssl3"} <= build, build
assert {"libssh2", "openssl3"} <= runtime, runtime
script = recipe.get("build", {}).get("script", "")
assert "LIBSSH2_SYS_USE_PKG_CONFIG=1" in script
assert "OPENSSL_NO_VENDOR=1" in script

libssh2_recipe = tomllib.loads(
    (Path(sys.argv[1]).parents[2] / "libs" / "libssh2" / "recipe.toml").read_text(encoding="utf-8")
)
assert libssh2_recipe.get("source", {}).get("tar", "").endswith("libssh2-1.10.0.tar.gz")
assert "openssl3" in libssh2_recipe.get("build", {}).get("dependencies", [])
libssh2_script = libssh2_recipe.get("build", {}).get("script", "")
assert "LIBSSH2_SOCKET_RECV_FLAGS" in libssh2_script
assert "MSG_NOSIGNAL disabled for recv" in libssh2_script
PY

printf 'All Redox patches apply to pinned revision %s\n' "$REDOX_REVISION"
