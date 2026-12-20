#!/usr/bin/env bash
set -euo pipefail
source "$(dirname -- "${BASH_SOURCE[0]}")/common.sh"

[[ -n "${ORUN_PACKAGE_BUILD_REASON:-}" && -n "${ORUN_PACKAGE_BUILD_REASON//[[:space:]]/}" ]] ||
  die "refusing OrbUtils package build without explicit ORUN_PACKAGE_BUILD_REASON"
validate_pin
evidence="$ORUN_EVIDENCE_DIR/orbutils-package"
mkdir -p "$evidence"
log="$evidence/build.log"
# Preserve the complete bootstrap, toolchain and recipe transcript, including
# failures before the final make invocation. The CI artifact always uploads it.
exec > >(tee -a "$log") 2>&1
need podman
need make
need git
need cargo
need rustc
need pkg-config
need fuse-overlayfs
need slirp4netns
pkg-config --exists fuse3 || die "FUSE 3 development files are missing (pkg-config fuse3)"

rootless="$(podman info --format '{{.Host.Security.Rootless}}' 2>/dev/null)" ||
  die "Podman is unavailable; verify the user Podman service and storage configuration"
[[ "$rootless" == "true" ]] || die "Podman must be running rootless; refusing a rootful build"

# Reuse the pinned preparation path, including the immutable OrbUtils source
# revision and fail-closed source patch. This prepares a checkout; it does not
# invoke the full image target or modify the accepted disk image.
ORUN_PACKAGE_ONLY=1 bash "$ORUN_ROOT/scripts/redox/prepare.sh"

mkdir -p "$REDOX_CHECKOUT/build/podman"
container_reused=false
podman image exists redox-base && container_reused=true
make_args=("ARCH=$REDOX_ARCH" "CONFIG_NAME=$REDOX_CONFIG" PODMAN_BUILD=1
  "PREFIX_BINARY=$REDOX_PREFIX_BINARY"
  "PREFIX_USE_UPSTREAM_RUST_COMPILER=$REDOX_PREFIX_USE_UPSTREAM_RUST_COMPILER"
  "REPO_BINARY=$REDOX_REPO_BINARY" "USE_SELINUX=$REDOX_USE_SELINUX")

if [[ "$container_reused" == true ]]; then
  make -C "$REDOX_CHECKOUT" container_touch "${make_args[@]}"
else
  # The documented container tag target bootstraps redox-base without building
  # the OS image. The recipe target then reuses that container.
  make -C "$REDOX_CHECKOUT" build/container.tag "${make_args[@]}"
fi
bash "$ORUN_ROOT/scripts/redox/ensure-container-toolchain.sh" "$REDOX_CHECKOUT"

{
  # Upstream's r.% rule depends on the cross-compiler prefix. On a cold cache,
  # PREFIX_BINARY=0 compiles binutils/GCC/LLVM/relibc before the OrbUtils recipe.
  # Make that cost explicit; warm runs reuse the cached build/prefix tree.
  printf 'Toolchain bootstrap: make prefix (PREFIX_BINARY=%s)\n' "$REDOX_PREFIX_BINARY"
  make -C "$REDOX_CHECKOUT" prefix "${make_args[@]}"
  printf 'Pinned Redox source: %s\n' "$REDOX_REVISION"
  printf 'OrbUtils source: %s\n' "$(grep -E '^rev = ' "$REDOX_CHECKOUT/recipes/gui/orbutils/recipe.toml" | head -n1)"
  printf 'Recipe build: make r.orbutils\n'
  printf 'Image target: not invoked\n'
  make -C "$REDOX_CHECKOUT" "r.orbutils" "ARCH=$REDOX_ARCH" "CONFIG_NAME=$REDOX_CONFIG" PODMAN_BUILD=1 \
    "PREFIX_BINARY=$REDOX_PREFIX_BINARY" "PREFIX_USE_UPSTREAM_RUST_COMPILER=$REDOX_PREFIX_USE_UPSTREAM_RUST_COMPILER" \
    "REPO_BINARY=$REDOX_REPO_BINARY" "USE_SELINUX=$REDOX_USE_SELINUX"
}

# Cookbook emits the recipe-local stage.pkgar under target/$TARGET and may
# also publish the built archive into the selected filesystem config's pkg/.
# Search build outputs, not the recipe source tree.
recipe_target="$REDOX_CHECKOUT/recipes/gui/orbutils/target"
config_packages="$REDOX_CHECKOUT/build/$REDOX_ARCH/$REDOX_CONFIG/pkg"
archive_list="$evidence/package-archives.list"
: > "$archive_list"
for output_dir in "$recipe_target" "$config_packages"; do
  if [[ -d "$output_dir" ]]; then
    # Store paths relative to the pinned Cookbook checkout so the manifest is
    # verifiable after artifact extraction on any host, not just this runner.
    relative_output_dir="${output_dir#"$REDOX_CHECKOUT"/}"
    while IFS= read -r -d '' relative_archive; do
      relative_archive="${relative_archive#./}"
      printf '%s/%s\n' "$relative_output_dir" "$relative_archive" >> "$archive_list"
    done < <(cd "$output_dir" && find . -type f \( -name '*.pkgar' -o -name '*.tar.gz' \) -print0)
  fi
done
sort -u -o "$archive_list" "$archive_list"
[[ -s "$archive_list" ]] || die "OrbUtils recipe command returned success but produced no package archive in target/ or build/$REDOX_ARCH/$REDOX_CONFIG/pkg/"
while IFS= read -r archive; do
  (cd "$REDOX_CHECKOUT" && sha256sum "$archive")
done < "$archive_list" > "$evidence/package-archives.sha256"
# Artifact transport may normalise POSIX modes. Preserve a build-generated
# inventory that binds every staged file's bytes, size and intended mode.
stage="$recipe_target/x86_64-unknown-redox/stage"
[[ -d "$stage" ]] || die "OrbUtils stage directory is missing: $stage"
python3 - "$stage" "$evidence/package-stage-manifest.json" <<'PY'
import hashlib
import json
import stat
from pathlib import Path
import sys

root = Path(sys.argv[1])
output = Path(sys.argv[2])
expected = {
    "usr/bin/background": 0o755,
    "usr/bin/launcher": 0o755,
    "usr/bin/orblogin": 0o755,
    "usr/bin/viewer": 0o755,
    "usr/share/ui/apps/60_viewer": 0o644,
}
found = set()
for item in root.rglob("*"):
    if item.is_symlink():
        raise SystemExit(f"OrbUtils stage contains symlink: {item.relative_to(root)}")
    if item.is_file():
        found.add(item.relative_to(root).as_posix())
    elif not item.is_dir():
        raise SystemExit(f"OrbUtils stage contains special file: {item.relative_to(root)}")
if found != set(expected):
    raise SystemExit(f"OrbUtils stage inventory mismatch: missing={sorted(set(expected)-found)}, unexpected={sorted(found-set(expected))}")
records = []
for relative, mode in sorted(expected.items()):
    path = root / relative
    actual_mode = stat.S_IMODE(path.stat().st_mode)
    if actual_mode != mode:
        raise SystemExit(f"OrbUtils stage mode mismatch for {relative}: expected {mode:04o}, got {actual_mode:04o}")
    digest = hashlib.sha256(path.read_bytes()).hexdigest()
    records.append({
        "path": relative,
        "sha256": digest,
        "size": path.stat().st_size,
        "mode": format(mode, "04o"),
    })
output.write_text(json.dumps({"schema_version": 1, "files": records}, indent=2, sort_keys=True) + "\n", encoding="utf-8")
PY
printf 'OrbUtils package build completed; evidence: %s\n' "$evidence"