#!/usr/bin/env bash
set -euo pipefail
source "$(dirname -- "${BASH_SOURCE[0]}")/common.sh"

validate_pin
need git
need make
need podman
need qemu-system-x86_64
need sha256sum

rootless="$(podman info --format '{{.Host.Security.Rootless}}' 2>/dev/null)" ||
  die "Podman is unavailable"
[[ "$rootless" == "true" ]] || die "Podman is not rootless"
[[ -e /dev/fuse ]] || die "/dev/fuse is unavailable"
command -v fusermount3 >/dev/null 2>&1 || command -v fusermount >/dev/null 2>&1 ||
  die "fusermount3/fusermount is unavailable"

validate_checkout
image="$REDOX_CHECKOUT/build/$REDOX_ARCH/$REDOX_CONFIG/harddrive.img"
[[ -s "$image" ]] || die "Redox image missing: run scripts/redox/build.sh"

printf 'Preflight passed.\n'
printf 'Pinned source: %s\n' "$REDOX_REVISION"
printf 'Image: %s\n' "$image"
sha256sum "$image"
printf 'QEMU: %s\n' "$(qemu-system-x86_64 --version | head -n1)"
