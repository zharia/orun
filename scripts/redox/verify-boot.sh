#!/usr/bin/env bash
set -euo pipefail
source "$(dirname -- "${BASH_SOURCE[0]}")/common.sh"

need python3
need make
need qemu-system-x86_64
need sha256sum
validate_checkout

image="$REDOX_CHECKOUT/build/$REDOX_ARCH/$REDOX_CONFIG/harddrive.img"
[[ -s "$image" ]] || die "Redox image missing: $image"

stamp="$(date -u +%Y%m%dT%H%M%SZ)"
evidence="$ORUN_EVIDENCE_DIR/$stamp"
mkdir -p "$evidence"

python3 "$ORUN_ROOT/scripts/redox/verify-boot.py" \
  --checkout "$REDOX_CHECKOUT" \
  --image "$image" \
  --evidence "$evidence" \
  --timeout "${ORUN_BOOT_TIMEOUT_SECONDS:-240}"
