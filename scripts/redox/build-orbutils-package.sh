#!/usr/bin/env bash
set -euo pipefail
source "$(dirname -- "${BASH_SOURCE[0]}")/common.sh"

[[ -n "${ORUN_PACKAGE_BUILD_REASON:-}" && -n "${ORUN_PACKAGE_BUILD_REASON//[[:space:]]/}" ]] ||
  die "refusing OrbUtils package build without explicit ORUN_PACKAGE_BUILD_REASON"
validate_pin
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
evidence="$ORUN_EVIDENCE_DIR/orbutils-package"
mkdir -p "$evidence"
log="$evidence/build.log"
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
  printf 'Pinned Redox source: %s\n' "$REDOX_REVISION"
  printf 'OrbUtils source: %s\n' "$(grep -E '^rev = ' "$REDOX_CHECKOUT/recipes/gui/orbutils/recipe.toml" | head -n1)"
  printf 'Build target: make r.orbutils\n'
  printf 'Image target: not invoked\n'
  make -C "$REDOX_CHECKOUT" "r.orbutils" "ARCH=$REDOX_ARCH" "CONFIG_NAME=$REDOX_CONFIG" PODMAN_BUILD=1 \
    "PREFIX_BINARY=$REDOX_PREFIX_BINARY" "PREFIX_USE_UPSTREAM_RUST_COMPILER=$REDOX_PREFIX_USE_UPSTREAM_RUST_COMPILER" \
    "REPO_BINARY=$REDOX_REPO_BINARY" "USE_SELINUX=$REDOX_USE_SELINUX"
} 2>&1 | tee "$log"

recipe_dir="$REDOX_CHECKOUT/recipes/gui/orbutils"
if ! find "$recipe_dir" -type f \( -name '*.pkgar' -o -name '*.tar.gz' \) -print -quit | grep -q .; then
  die "OrbUtils recipe command returned success but produced no package archive"
fi
find "$recipe_dir" -type f \( -name '*.pkgar' -o -name '*.tar.gz' \) -print0 |
  sort -z | xargs -0 sha256sum > "$evidence/package-archives.sha256"
printf 'OrbUtils package build completed; evidence: %s\n' "$evidence"
