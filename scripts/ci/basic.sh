#!/usr/bin/env bash
set -euo pipefail
trap 'status=$?; echo "basic CI failed at line $LINENO: $BASH_COMMAND (exit $status)" >&2' ERR
root="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/../.." && pwd)"
cd "$root"

while IFS= read -r -d '' file; do
  bash -n "$file"
done < <(find scripts -type f -name '*.sh' -print0)

python3 -m py_compile scripts/redox/verify-boot.py tests/redox/verify-sftp-guest.py

source config/redox.env
[[ "$REDOX_REVISION" =~ ^[0-9a-f]{40}$ ]]
[[ "$REDOX_ARCH" == x86_64 ]]
[[ "$REDOX_CONFIG" == desktop ]]

# Regression guards: keep the build pinned, source-based and non-destructive.
grep -q 'PODMAN_BUILD=1' scripts/redox/build.sh
grep -q 'make container_touch' scripts/redox/build.sh
grep -q 'mkdir -p "$REDOX_CHECKOUT/build/podman"' scripts/redox/build.sh
grep -q 'mkdir -p build/podman' .github/workflows/ws10-redox-sftp-guest.yml
grep -q 'mkdir -p build/podman' .github/workflows/ws10-redox-guest-integration.yml
grep -q 'ensure-container-toolchain.sh' .github/workflows/ws10-redox-guest-integration.yml
grep -q 'ensure-container-toolchain.sh' scripts/redox/build.sh
grep -q 'rustinstall.sh' scripts/redox/ensure-container-toolchain.sh
grep -q 'rustup rustc sccache just cbindgen' scripts/redox/ensure-container-toolchain.sh
grep -q 'GNU_CONFIG_GET' patches/redox/0001-pinned-gnu-config-mirror.patch
grep -q 'raw.githubusercontent.com/chipp/gnu-config/00b15927496058d23e6258a28d8996f87cf1f191/config.sub' patches/redox/0001-pinned-gnu-config-mirror.patch
grep -q 'git -C "$REDOX_CHECKOUT" reset --hard "$REDOX_REVISION"' scripts/redox/prepare.sh
grep -q 'git -C "$REDOX_CHECKOUT" clean -fd -e /build/ -e /.config' scripts/redox/prepare.sh
grep -q 'apply --check' scripts/redox/prepare.sh
grep -q 'PREFIX_BINARY=$REDOX_PREFIX_BINARY' scripts/redox/build.sh
grep -q 'REDOX_PREFIX_BINARY=0' config/redox.env
grep -q 'REDOX_PREFIX_USE_UPSTREAM_RUST_COMPILER=1' config/redox.env
grep -q '^REDOX_REPO_BINARY=0$' config/redox.env
grep -q 'REPO_BINARY=$REDOX_REPO_BINARY' scripts/redox/build.sh
grep -q 'gpu=no' scripts/redox/run.sh
grep -q 'cached .config' scripts/redox/prepare.sh
grep -q 'actions/cache/restore@v4' .github/workflows/build-redox.yml
grep -q 'cache-matched-key' .github/workflows/build-redox.yml
grep -q 'actions/cache/save@v4' .github/workflows/build-redox.yml
grep -q 'checkout --detach "$REDOX_REVISION"' scripts/redox/prepare.sh
grep -q 'rootless' scripts/redox/prepare.sh
grep -q 'script -qefc' scripts/redox/run.sh
grep -q 'persistent guest state' .github/workflows/redox-boot-verification.yml
grep -q 'workflow_run:' .github/workflows/redox-boot-verification.yml
grep -q 'workflow_dispatch:' .github/workflows/redox-boot-verification.yml
grep -q 'actions/download-artifact@v4' .github/workflows/redox-boot-verification.yml
grep -q 'persistence_across_qemu_restart' scripts/redox/verify-boot.py
grep -Fq 'COOKBOOK_SOURCE="${COOKBOOK_SOURCE}/crates/orun-sftp-daemon"' patches/redox/0002-orun-sftp-daemon-package.patch
grep -Fq 'COOKBOOK_SOURCE="${COOKBOOK_SOURCE}/crates/orun-sftp-transport-probe"' patches/redox/0002-orun-sftp-daemon-package.patch
! grep -Fq 'PACKAGE_PATH=' patches/redox/0002-orun-sftp-daemon-package.patch
grep -q 'RUSSH_PROBE result=PASS' tests/redox/verify-sftp-guest.py
grep -q 'tokio_timer=starting' crates/orun-sftp-transport-probe/src/main.rs
grep -q 'tokio_timer=completed' crates/orun-sftp-transport-probe/src/main.rs
grep -Fq 'for ext_info_disabled in (True, False):' tests/redox/verify-sftp-guest.py
grep -q '^+cookbook_cargo$' patches/redox/0002-orun-sftp-daemon-package.patch

# The expensive image build is manual; keep its entrypoint and artifacts coupled.
grep -q 'workflow_dispatch:' .github/workflows/build-redox.yml
grep -q 'bash scripts/redox/build.sh' .github/workflows/build-redox.yml
grep -q 'Source revision' .github/workflows/build-redox.yml
grep -q 'actions/cache/restore@v4' .github/workflows/build-redox.yml
grep -q 'actions/cache/save@v4' .github/workflows/build-redox.yml
grep -q 'redox-base.oci.tar' .github/workflows/build-redox.yml
grep -q 'restore-keys:' .github/workflows/build-redox.yml
grep -Fq "hashFiles('config/redox.env')" .github/workflows/build-redox.yml
grep -Fq "hashFiles('config/redox.env')" .github/workflows/ws10-redox-sftp-guest.yml
if grep -Fq "hashFiles('config/redox.env', 'scripts/redox/**'" .github/workflows/build-redox.yml .github/workflows/ws10-redox-sftp-guest.yml; then
  echo "Redox build dependency caches must not be invalidated by workflow, recipe or application source edits." >&2
  exit 1
fi
if grep -Fq "Cargo.lock', 'crates/orun-sftp-*/**" .github/workflows/build-redox.yml .github/workflows/ws10-redox-sftp-guest.yml; then
  echo "Application source changes must not invalidate the full Redox build cache." >&2
  exit 1
fi
grep -q 'Record Redox build fingerprint for resumable cache' .github/workflows/build-redox.yml
grep -q 'Save reusable Redox build cache' .github/workflows/ws10-redox-sftp-guest.yml
grep -q 'github.run_id' .github/workflows/ws10-redox-sftp-guest.yml
grep -q 'podman save --format oci-archive' .github/workflows/ws10-redox-sftp-guest.yml
grep -q 'upload-artifact@v4' .github/workflows/build-redox.yml
grep -q 'redox-x86_64-desktop-' .github/workflows/build-redox.yml

# SFTP is delivered as a signed Redox package repository; guest installation
# must not mutate the base disk image from the host.
grep -q 'make "r.orun-sftp-daemon,--with-package-deps"' .github/workflows/ws10-redox-guest-integration.yml
grep -q 'make container_touch' .github/workflows/ws10-redox-guest-integration.yml
grep -q 'orun-sftp-package-repo-' .github/workflows/ws10-redox-guest-integration.yml
grep -q 'pkg test' tests/redox/verify-sftp-guest.py
grep -q 'pkg install orun-sftp-daemon' tests/redox/verify-sftp-guest.py
grep -q 'pkg install orun-sftp-daemon orun-sftp-transport-probe' tests/redox/verify-sftp-guest.py
grep -q 'ORUN_RUSSH_PROBE_HOST_KEY": host_key' tests/redox/verify-sftp-guest.py
grep -q -- '--repo-url' tests/redox/verify-sftp-guest.py
grep -q 'SHA256SUMS' scripts/redox/update-sftp-image.sh
if grep -Eq 'prepare\.sh|make .*rp\.orun-sftp-daemon|fuse-overlayfs|slirp4netns' scripts/redox/update-sftp-image.sh; then
  echo "Host package staging must not build Redox packages or mutate the guest disk." >&2
  exit 1
fi
grep -q '^  workflow_dispatch:' .github/workflows/ws10-redox-guest-integration.yml
grep -q 'actions/download-artifact@v4' .github/workflows/ws10-redox-guest-integration.yml
grep -q 'verify-sftp-guest.py' .github/workflows/ws10-redox-guest-integration.yml
grep -q 'ssh_wrong_host_key_rejection=passed' tests/redox/verify-sftp-guest.py
grep -q 'dangling_symlink=passed' tests/redox/verify-sftp-guest.py
grep -q 'Permission denied' tests/redox/verify-sftp-guest.py
grep -Fq "printf 'ORUN_FROM_HOST" .github/workflows/ws10-redox-adapter.yml
grep -q 'openssh_sftp_file_and_directory_round_trip' crates/orun-sftp-russh/tests/openssh.rs
grep -q 'flags |= OpenFlags::APPEND' crates/orun-sftp-russh/src/lib.rs
grep -Fq 'github.run_attempt' .github/workflows/ws10-redox-sftp-guest.yml
grep -Fq 'github.run_attempt' .github/workflows/build-redox.yml
if grep -q 'ListenAddress 127.0.0.1' .github/workflows/ws10-redox-guest-integration.yml; then
  echo "QEMU guest cannot reach a loopback-only host SFTP listener." >&2
  exit 1
fi

if grep -REn 'make (pull|clean|distclean)|podman_bootstrap\.sh|git pull' scripts/redox; then
  echo "Unsafe or non-pinned upstream operation found in Redox automation." >&2
  exit 1
fi

bash scripts/ci/integration.sh --ci

printf 'Basic script, source-pin and non-destructive automation checks passed.\n'
