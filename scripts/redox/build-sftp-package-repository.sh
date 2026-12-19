#!/usr/bin/env bash
# Build, validate and stage the signed WS-10 SFTP package repository.
# This stage consumes a prepared/pinned Redox Cookbook checkout and produces
# one self-contained artifact directory. It never builds or mutates a disk image.
set -euo pipefail

root="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/../.." && pwd)"
checkout="${1:-$root/.cache/redox}"
output="${2:-$root/.cache/orun-sftp-package-repo}"
[[ -d "$checkout/.git" ]] || { echo "Prepared Redox checkout missing: $checkout" >&2; exit 2; }
checkout="$(cd "$checkout" && pwd)"
if [[ "$output" != /* ]]; then output="$root/$output"; fi
source "$root/config/redox.env"
mkdir -p "$checkout/build/podman"
rm -rf "$checkout/repo"

cd "$checkout"
# Reuse the cached package-build container. This is not the Redox guest image.
if podman image exists redox-base; then
  make container_touch \
    "ARCH=$REDOX_ARCH" \
    "CONFIG_NAME=$REDOX_CONFIG" \
    PODMAN_BUILD=1 \
    "PREFIX_BINARY=$REDOX_PREFIX_BINARY" \
    "PREFIX_USE_UPSTREAM_RUST_COMPILER=$REDOX_PREFIX_USE_UPSTREAM_RUST_COMPILER" \
    "REPO_BINARY=$REDOX_REPO_BINARY" \
    "USE_SELINUX=$REDOX_USE_SELINUX"
  cd "$root"
  bash scripts/redox/ensure-container-toolchain.sh "$checkout"
  cd "$checkout"
else
  echo "No cached redox-base OCI image; Make will bootstrap only the package-build container." >&2
  rm -f build/container.tag
fi

make "r.orun-sftp-daemon,--with-package-deps" \
  "ARCH=$REDOX_ARCH" \
  "CONFIG_NAME=$REDOX_CONFIG" \
  PODMAN_BUILD=1 \
  "PREFIX_BINARY=$REDOX_PREFIX_BINARY" \
  "PREFIX_USE_UPSTREAM_RUST_COMPILER=$REDOX_PREFIX_USE_UPSTREAM_RUST_COMPILER" \
  "REPO_BINARY=$REDOX_REPO_BINARY" \
  "USE_SELINUX=$REDOX_USE_SELINUX"

install -D -m 0644 build/id_ed25519.pub.toml repo/id_ed25519.pub.toml
repo_arch="repo/$REDOX_ARCH-unknown-redox"
test -s "$repo_arch/repo.toml"
python3 - "$repo_arch" <<'PY'
import pathlib, sys, tomllib
root = pathlib.Path(sys.argv[1])
index = tomllib.loads((root / "repo.toml").read_text())
packages = index.get("packages", {})
if not packages:
    raise SystemExit("repository index contains no packages")
missing = [
    str(root / f"{name}{suffix}")
    for name in packages
    for suffix in (".toml", ".pkgar")
    if not (root / f"{name}{suffix}").is_file()
    or (root / f"{name}{suffix}").stat().st_size == 0
]
if missing:
    raise SystemExit("incomplete package repository:\n" + "\n".join(missing))
if "orun-sftp-daemon" not in packages:
    raise SystemExit("SFTP daemon absent from generated package index")
print(f"Validated {len(packages)} packages, including orun-sftp-daemon")
PY
(cd repo && find . -type f ! -name SHA256SUMS -print0 | sort -z | xargs -0 sha256sum > SHA256SUMS)
rm -rf "$output"
mkdir -p "$(dirname "$output")"
cp -a repo "$output"
test -s "$output/id_ed25519.pub.toml"
test -s "$output/SHA256SUMS"
printf 'package_repository=%s\n' "$output"
printf 'package_repository_sha256=%s\n' "$(sha256sum "$output/SHA256SUMS" | awk '{print $1}')"
