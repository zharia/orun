#!/usr/bin/env bash
set -euo pipefail
source "$(dirname -- "${BASH_SOURCE[0]}")/common.sh"

validate_pin
need git

daemon_recipe="$ORUN_ROOT/patches/redox/0002-orun-sftp-daemon-package.patch"
grep -Fq 'PACKAGE_PATH=crates/orun-sftp-daemon' "$daemon_recipe" ||
  die "daemon cookbook recipe must set PACKAGE_PATH for cookbook_cargo"
if grep -Fq 'COOKBOOK_CARGO_PATH=' "$daemon_recipe"; then
  die "daemon cookbook recipe uses an unsupported Cargo path variable"
fi

fstools_patch="$ORUN_ROOT/patches/redox/0003-fstools-cargo-workspace-boundary.patch"
grep -Fq "printf '[workspace]" "$fstools_patch" ||
  die "Redox host-tools patch must create an isolated Cargo workspace boundary"
grep -Fq '> $@.partial/Cargo.toml' "$fstools_patch" ||
  die "Redox host-tools patch must write the temporary Cargo workspace boundary"
grep -Fq 'rm -f $@.partial/Cargo.toml' "$fstools_patch" ||
  die "Redox host-tools patch must remove its temporary Cargo workspace boundary"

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
