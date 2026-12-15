#!/usr/bin/env bash
set -euo pipefail

ORUN_ROOT="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/../.." && pwd)"
# This is a reviewed, repository-owned key=value file (not user input).
# shellcheck disable=SC1091
source "$ORUN_ROOT/config/redox.env"

: "${ORUN_CACHE_DIR:=$ORUN_ROOT/.cache}"
: "${REDOX_CHECKOUT:=$ORUN_CACHE_DIR/redox}"
: "${ORUN_EVIDENCE_DIR:=$ORUN_ROOT/.orun/evidence}"

die() { printf 'error: %s\n' "$*" >&2; exit 1; }
need() { command -v "$1" >/dev/null 2>&1 || die "required command not found: $1"; }

validate_pin() {
  [[ "${REDOX_REVISION:-}" =~ ^[0-9a-f]{40}$ ]] || die "REDOX_REVISION must be a full 40-character commit SHA"
}

validate_checkout() {
  [[ -d "$REDOX_CHECKOUT/.git" ]] || die "Redox checkout missing; run scripts/redox/prepare.sh"
  local actual origin
  actual="$(git -C "$REDOX_CHECKOUT" rev-parse HEAD)"
  origin="$(git -C "$REDOX_CHECKOUT" remote get-url origin)"
  [[ "$actual" == "$REDOX_REVISION" ]] || die "Redox checkout is not at pinned revision (expected $REDOX_REVISION, got $actual)"
  [[ "$origin" == "$REDOX_SOURCE_URL" ]] || die "Redox checkout origin mismatch: $origin"
}
