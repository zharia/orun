#!/usr/bin/env bash
set -euo pipefail

ROOT="$(cd "$(dirname "\${BASH_SOURCE[0]}")/../.." && pwd)"
# shellcheck disable=SC1091
source "$ROOT/config/redox.env"

repo_path="\${REDOX_SOURCE_URL#https://github.com/}"
repo_path="\${repo_path%.git}"
tmp="$(mktemp -d)"
trap 'rm -rf "$tmp"' EXIT
mkdir -p "$tmp/podman"

source_url="https://raw.githubusercontent.com/\${repo_path}/\${REDOX_REVISION}/podman/redox-base-containerfile"
curl --fail --silent --show-error --location --retry 2 --retry-delay 1 \
  "$source_url" -o "$tmp/podman/redox-base-containerfile"

patch_file="$ROOT/patches/redox/0005-pin-debian-build-container.patch"
patch --dry-run --silent -p1 -d "$tmp" < "$patch_file"
patch --silent -p1 -d "$tmp" < "$patch_file"

grep -Fq 'FROM docker.io/library/debian:trixie@sha256:1c2fd3096624441883bc13fd646c376664b3ee8a990fde0f6246e567349512e9' \
  "$tmp/podman/redox-base-containerfile"
grep -Fq 'snapshot.debian.org/archive/debian/20261218T000000Z' \
  "$tmp/podman/redox-base-containerfile"
grep -Fq 'snapshot.debian.org/archive/debian-security/20261218T000000Z' \
  "$tmp/podman/redox-base-containerfile"

echo "Redox base-container patch applies cleanly to \${REDOX_REVISION}; digest and APT snapshots are pinned."
