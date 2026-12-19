#!/usr/bin/env bash
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
# shellcheck disable=SC1091
source "$ROOT/config/redox.env"

repo_path="${REDOX_SOURCE_URL#https://github.com/}"
repo_path="${repo_path%.git}"
tmp="$(mktemp -d)"
trap 'rm -rf "$tmp"' EXIT
mkdir -p "$tmp/podman" "$tmp/mk"

source_url="https://raw.githubusercontent.com/${repo_path}/${REDOX_REVISION}/podman/redox-base-containerfile"
curl --fail --silent --show-error --location --connect-timeout 15 --max-time 60 --retry 2 --retry-delay 1 \
  "$source_url" -o "$tmp/podman/redox-base-containerfile"
make_url="https://raw.githubusercontent.com/${repo_path}/${REDOX_REVISION}/mk/podman.mk"
curl --fail --silent --show-error --location --connect-timeout 15 --max-time 60 --retry 2 --retry-delay 1 \
  "$make_url" -o "$tmp/mk/podman.mk"

# Validate the pinned snapshot metadata before any expensive Redox build starts.
curl --fail --silent --show-error --location --connect-timeout 15 --max-time 60 --retry 2 --retry-delay 1 \
  "https://snapshot.debian.org/archive/debian/20261218T000000Z/dists/trixie/Release" -o /dev/null
curl --fail --silent --show-error --location --connect-timeout 15 --max-time 60 --retry 2 --retry-delay 1 \
  "https://snapshot.debian.org/archive/debian/20261218T000000Z/dists/trixie-updates/Release" -o /dev/null
curl --fail --silent --show-error --location --connect-timeout 15 --max-time 60 --retry 2 --retry-delay 1 \
  "https://snapshot.debian.org/archive/debian-security/20261218T000000Z/dists/trixie-security/Release" -o /dev/null

patch_file="$ROOT/patches/redox/0005-pin-debian-build-container.patch"
patch --dry-run --silent -p1 -d "$tmp" < "$patch_file"
patch --silent -p1 -d "$tmp" < "$patch_file"

grep -Fq 'FROM docker.io/library/debian:trixie@sha256:1c2fd3096624441883bc13fd646c376664b3ee8a990fde0f6246e567349512e9' \
  "$tmp/podman/redox-base-containerfile"
grep -Fq 'snapshot.debian.org/archive/debian/20261218T000000Z' \
  "$tmp/podman/redox-base-containerfile"
grep -Fq 'snapshot.debian.org/archive/debian-security/20261218T000000Z' \
  "$tmp/podman/redox-base-containerfile"

ca_patch="$ROOT/patches/redox/0006-mount-host-ca-bundle.patch"
patch --dry-run --silent -p1 -d "$tmp" < "$ca_patch"
patch --silent -p1 -d "$tmp" < "$ca_patch"
grep -Fq -- '--volume /etc/ssl/certs:/etc/ssl/certs:ro' "$tmp/mk/podman.mk"

echo "Redox container patches apply cleanly to ${REDOX_REVISION}; immutable APT inputs and host CA trust mount are verified."
