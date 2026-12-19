#!/usr/bin/env bash
set -euo pipefail
source "$(dirname -- "${BASH_SOURCE[0]}")/common.sh"

validate_pin
need git
need podman
need make
need cargo
need rustc
need pkg-config
need fuse-overlayfs
need slirp4netns
pkg-config --exists fuse3 || die "FUSE 3 development files are missing (pkg-config fuse3)"

rootless="$(podman info --format '{{.Host.Security.Rootless}}' 2>/dev/null)" ||
  die "Podman is unavailable; verify the user Podman service and storage configuration"
[[ "$rootless" == "true" ]] || die "Podman must be running rootless; refusing a rootful build"

if [[ ! -e /dev/fuse ]]; then
  die "/dev/fuse is unavailable; Redox image assembly currently requires host FUSE"
fi
if ! command -v fusermount3 >/dev/null 2>&1 && ! command -v fusermount >/dev/null 2>&1; then
  die "fusermount3 or fusermount is required for host-side image assembly"
fi

patch_files=( "$ORUN_ROOT"/patches/redox/*.patch )
(( ${#patch_files[@]} > 0 )) || die "no upstream Redox patches are available"
for patch_file in "${patch_files[@]}"; do
  [[ -s "$patch_file" ]] || die "required upstream compatibility patch is missing: $patch_file"
done

mkdir -p "$(dirname "$REDOX_CHECKOUT")"
if [[ -e "$REDOX_CHECKOUT" ]]; then
  [[ -d "$REDOX_CHECKOUT/.git" ]] || die "$REDOX_CHECKOUT exists but is not a Git checkout"
  origin="$(git -C "$REDOX_CHECKOUT" remote get-url origin)"
  [[ "$origin" == "$REDOX_SOURCE_URL" ]] || die "existing checkout has unexpected origin: $origin"

  # Keep the generated build tree (toolchain, package outputs and disk image),
  # but restore the source checkout to the pinned upstream commit. A previous
  # invocation deliberately leaves our Redox patches applied, so rejecting all
  # local changes here makes the cache unusable on the next run.
  if [[ -f "$REDOX_CHECKOUT/.config" ]]; then
    expected_config="$(printf 'PODMAN_BUILD?=1\nARCH?=%s\nCONFIG_NAME?=%s\nREPO_BINARY?=%s\nUSE_SELINUX?=%s\n' "$REDOX_ARCH" "$REDOX_CONFIG" "$REDOX_REPO_BINARY" "$REDOX_USE_SELINUX")"
    [[ "$(cat "$REDOX_CHECKOUT/.config")" == "$expected_config" ]] ||
      die "cached .config differs from the requested Redox configuration; refusing to overwrite it"
  fi

  git -C "$REDOX_CHECKOUT" fetch --no-tags origin "$REDOX_REVISION"
  cached_revision="$(git -C "$REDOX_CHECKOUT" rev-parse HEAD)"
  if [[ "$cached_revision" != "$REDOX_REVISION" ]]; then
    printf 'Cached Redox source revision differs (%s != %s); discarding revision-specific build outputs.\n' "$cached_revision" "$REDOX_REVISION"
    rm -rf "$REDOX_CHECKOUT/build"
  fi
  git -C "$REDOX_CHECKOUT" reset --hard "$REDOX_REVISION"
  # Do not use -x: ignored caches are intentionally retained. Exclude build/
  # and .config explicitly because they are generated outside the source tree.
  git -C "$REDOX_CHECKOUT" clean -fd -e /build/ -e /.config
  status="$(git -C "$REDOX_CHECKOUT" status --porcelain)"
  unexpected="$(printf '%s\n' "$status" | grep -vE '^\?\? \.config$' || true)"
  [[ -z "$unexpected" ]] ||
    die "Redox source tree remains dirty after cache normalisation: $unexpected"
else
  git clone --filter=blob:none "$REDOX_SOURCE_URL" "$REDOX_CHECKOUT"
  git -C "$REDOX_CHECKOUT" checkout --detach "$REDOX_REVISION"
fi
for patch_file in "${patch_files[@]}"; do
  git -C "$REDOX_CHECKOUT" apply --check "$patch_file" ||
    die "Redox patch no longer applies cleanly to the selected revision: $patch_file"
  git -C "$REDOX_CHECKOUT" apply "$patch_file"
done

# The pinned Debian snapshot is fetched during Podman image construction.
# A host trust-store change alters the effective TLS trust boundary, so bind
# the host CA bundle read-only and invalidate any base image built without
# the current mount patch.
ca_patch="$ORUN_ROOT/patches/redox/0006-mount-host-ca-bundle.patch"
ca_patch_sha="$(sha256sum "$ca_patch" | awk '{print $1}')"
ca_bundle=/etc/ssl/certs/ca-certificates.crt
[[ -s "$ca_bundle" ]] || die "host CA bundle is missing: $ca_bundle"
ca_bundle_sha="$(sha256sum "$ca_bundle" | awk '{print $1}')"
ca_input_sha="$(printf '%s\\n%s\\n' "$ca_patch_sha" "$ca_bundle_sha" | sha256sum | awk '{print $1}')"
ca_marker="$REDOX_CHECKOUT/build/.orun-host-ca-patch"
if [[ ! -f "$ca_marker" || "$(cat "$ca_marker")" != "$ca_input_sha" ]]; then
  printf 'Invalidating cached Redox base image for host CA mount patch %s.\n' "$ca_patch_sha"
  rm -f "$REDOX_CHECKOUT/build/container.tag"
  podman image rm --force redox-base >/dev/null 2>&1 || true
  mkdir -p "$REDOX_CHECKOUT/build"
  printf '%s\n' "$ca_patch_sha" > "$ca_marker"
fi

# The fstools.mk compatibility patch changes how host-side installer Cargo
# workspaces are prepared. The cached build/fstools directory is a Make target,
# not a dependency of the makefile itself, so invalidate that target explicitly
# when this patch changes while retaining its Cargo target cache and toolchain.
workspace_patch="$ORUN_ROOT/patches/redox/0003-fstools-cargo-workspace-boundary.patch"
workspace_patch_sha="$(sha256sum "$workspace_patch" | awk '{print $1}')"
workspace_marker="$REDOX_CHECKOUT/build/.orun-fstools-workspace-patch"
if [[ ! -f "$workspace_marker" || "$(cat "$workspace_marker")" != "$workspace_patch_sha" ]]; then
  printf 'Invalidating cached Redox host fstools target for workspace patch %s.\n' "$workspace_patch_sha"
  rm -rf "$REDOX_CHECKOUT/build/fstools"
  rm -f "$workspace_marker"
fi

python3 "$ORUN_ROOT/scripts/redox/patch-libssh2-recipe.py" \
  "$REDOX_CHECKOUT/recipes/libs/libssh2/recipe.toml"

actual="$(git -C "$REDOX_CHECKOUT" rev-parse HEAD)"
[[ "$actual" == "$REDOX_REVISION" ]] || die "checkout did not resolve to pinned commit"
if [[ -f "$REDOX_CHECKOUT/.gitmodules" ]]; then
  git -C "$REDOX_CHECKOUT" submodule update --init --recursive
fi

config="$REDOX_CHECKOUT/.config"
if [[ ! -e "$config" ]]; then
  cat > "$config" <<CONFIG
PODMAN_BUILD?=1
ARCH?=$REDOX_ARCH
CONFIG_NAME?=$REDOX_CONFIG
REPO_BINARY?=$REDOX_REPO_BINARY
USE_SELINUX?=$REDOX_USE_SELINUX
CONFIG
else
  printf 'Preserving existing Redox .config; make command-line settings remain authoritative.\n'
fi

printf 'Prepared Redox source at %s\n' "$actual"
printf 'Checkout: %s\n' "$REDOX_CHECKOUT"
printf 'Image target: build/%s/%s/harddrive.img\n' "$REDOX_ARCH" "$REDOX_CONFIG"
