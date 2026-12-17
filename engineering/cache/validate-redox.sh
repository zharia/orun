#!/usr/bin/env bash
# Validate a restored Redox source/build cache without modifying it.
set -euo pipefail
root="${1:-.cache/redox}"
source config/redox.env
fail() { echo "cache validation: $*" >&2; exit 1; }
[[ -d "$root/.git" ]] || fail "Redox source checkout is absent: $root"
origin="$(git -C "$root" remote get-url origin)"
[[ "$origin" == "$REDOX_SOURCE_URL" ]] || fail "origin mismatch: $origin"
revision="$(git -C "$root" rev-parse HEAD)"
[[ "$revision" == "$REDOX_REVISION" ]] || fail "revision mismatch: $revision (expected $REDOX_REVISION)"
expected="$(printf '%s\n' 'PODMAN_BUILD?=1' "ARCH?=$REDOX_ARCH" "CONFIG_NAME?=$REDOX_CONFIG" "REPO_BINARY?=$REDOX_REPO_BINARY" "USE_SELINUX?=$REDOX_USE_SELINUX")"
[[ -f "$root/.config" ]] || fail "Redox .config is absent"
[[ "$(cat "$root/.config")" == "$expected" ]] || fail "Redox build configuration mismatch"
if command -v podman >/dev/null 2>&1 && podman image exists redox-base; then
  image_id="$(podman image inspect redox-base --format '{{.Id}}')"
  [[ -n "$image_id" ]] || fail "Podman redox-base image has no immutable ID"
  printf 'container_image_id=%s\n' "$image_id"
else
  echo "container_image=absent (package build must explicitly bootstrap it)"
fi
printf 'cache_status=valid\nredox_revision=%s\n' "$revision"
