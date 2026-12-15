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

mkdir -p "$(dirname "$REDOX_CHECKOUT")"
if [[ -e "$REDOX_CHECKOUT" ]]; then
  [[ -d "$REDOX_CHECKOUT/.git" ]] || die "$REDOX_CHECKOUT exists but is not a Git checkout"
  status="$(git -C "$REDOX_CHECKOUT" status --porcelain)"
  unexpected="$(printf '%s\\n' "$status" | grep -vE '^\\?\\? \.config
  origin="$(git -C "$REDOX_CHECKOUT" remote get-url origin)"
  [[ "$origin" == "$REDOX_SOURCE_URL" ]] || die "existing checkout has unexpected origin: $origin"
  git -C "$REDOX_CHECKOUT" fetch --no-tags origin "$REDOX_REVISION"
  git -C "$REDOX_CHECKOUT" checkout --detach "$REDOX_REVISION"
else
  git clone --filter=blob:none "$REDOX_SOURCE_URL" "$REDOX_CHECKOUT"
  git -C "$REDOX_CHECKOUT" checkout --detach "$REDOX_REVISION"
fi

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
 || true)"
  [[ -z "$unexpected" ]] ||
    die "existing Redox checkout has local changes beyond the generated .config; refusing to switch revisions"
  if [[ "$status" == *"?? .config"* ]]; then
    expected_config="$(printf 'PODMAN_BUILD?=1\\nARCH?=%s\\nCONFIG_NAME?=%s\\nREPO_BINARY?=%s\\nUSE_SELINUX?=%s\\n' "$REDOX_ARCH" "$REDOX_CONFIG" "$REDOX_REPO_BINARY" "$REDOX_USE_SELINUX")"
    [[ "$(cat "$REDOX_CHECKOUT/.config")" == "$(printf '%s' "$expected_config")" ]] ||
      die "cached untracked .config differs from the generated configuration; refusing to overwrite it"
  fi
  origin="$(git -C "$REDOX_CHECKOUT" remote get-url origin)"
  [[ "$origin" == "$REDOX_SOURCE_URL" ]] || die "existing checkout has unexpected origin: $origin"
  git -C "$REDOX_CHECKOUT" fetch --no-tags origin "$REDOX_REVISION"
  git -C "$REDOX_CHECKOUT" checkout --detach "$REDOX_REVISION"
else
  git clone --filter=blob:none "$REDOX_SOURCE_URL" "$REDOX_CHECKOUT"
  git -C "$REDOX_CHECKOUT" checkout --detach "$REDOX_REVISION"
fi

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
