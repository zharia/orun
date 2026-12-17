#!/usr/bin/env bash
set -euo pipefail
source "$(dirname -- "${BASH_SOURCE[0]}")/common.sh"

validate_pin
need git

daemon_recipe="$ORUN_ROOT/patches/redox/0002-orun-sftp-daemon-package.patch"
grep -Fq 'PACKAGE_PATH=crates/orun-sftp-daemon' "$daemon_recipe" ||
  die "daemon cookbook recipe must point Cargo at the standalone daemon manifest"
grep -Fq 'PACKAGE_PATH=crates/orun-sftp-transport-probe' "$daemon_recipe" ||
  die "transport probe cookbook recipe must point Cargo at the standalone probe manifest"

kernel_pin_patch="$ORUN_ROOT/patches/redox/0004-pin-kernel-source.patch"
grep -Fq 'rev = "260f55f076d2fe62c03ec30c1378ca7546336c73"' "$kernel_pin_patch" ||
  die "kernel recipe must pin the exact source revision recorded in the base image build evidence"

fstools_patch="$ORUN_ROOT/patches/redox/0003-fstools-cargo-workspace-boundary.patch"
grep -Fq "installer/source/Cargo.toml" "$fstools_patch" ||
  die "Redox host-tools patch must isolate the installer Cargo package"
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

printf 'All Redox patches apply to pinned revision %s\n' "$REDOX_REVISION"
