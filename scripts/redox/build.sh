#!/usr/bin/env bash
set -euo pipefail

if [[ -z "${ORUN_BUILD_REASON:-}" || -z "${ORUN_BUILD_REASON//[[:space:]]/}" ]]; then
  echo "Refusing to build Redox OS image without explicit task authorization (ORUN_BUILD_REASON)." >&2
  exit 64
fi
source "$(dirname -- "${BASH_SOURCE[0]}")/common.sh"

# A full OS image build is destructive/expensive and is never an implicit
# side effect of tests or cache misses. Require an explicit, non-blank reason
# before prepare.sh can mutate or bootstrap the Redox checkout.
[[ -n "${ORUN_BUILD_REASON//[[:space:]]/}" ]] || die "refusing full Redox OS build: set ORUN_BUILD_REASON only when the task explicitly requires a new OS image"

bash "$(dirname -- "${BASH_SOURCE[0]}")/prepare.sh"
need sha256sum
need stat

stamp="$(date -u +%Y%m%dT%H%M%SZ)"
evidence="$ORUN_EVIDENCE_DIR/$stamp"
mkdir -p "$evidence"
log="$evidence/build.log"
image="$REDOX_CHECKOUT/build/$REDOX_ARCH/$REDOX_CONFIG/harddrive.img"
# Redox runs its build container with build/podman mounted as /root.
# Keep this home directory inside the persisted Redox build cache.
mkdir -p "$REDOX_CHECKOUT/build/podman"
started="$(date -u +%Y-%m-%dT%H:%M:%SZ)"
started_epoch="$(date +%s)"
container_reused=false
if podman image exists redox-base; then
  container_reused=true
fi
command_text="make container_touch (when cached redox-base exists), then make all ARCH=$REDOX_ARCH CONFIG_NAME=$REDOX_CONFIG PODMAN_BUILD=1 PREFIX_BINARY=$REDOX_PREFIX_BINARY PREFIX_USE_UPSTREAM_RUST_COMPILER=$REDOX_PREFIX_USE_UPSTREAM_RUST_COMPILER REPO_BINARY=$REDOX_REPO_BINARY USE_SELINUX=$REDOX_USE_SELINUX"
kernel_revision="$(grep -oE "[0-9a-f]{40}" "$ORUN_ROOT/patches/redox/0004-pin-kernel-source.patch" | head -n1)"
workspace_patch_sha="$(sha256sum "$ORUN_ROOT/patches/redox/0003-fstools-cargo-workspace-boundary.patch" | awk '{print $1}')"
[[ "$kernel_revision" =~ ^[0-9a-f]{40}$ ]] || die "kernel source revision is missing from the Redox pin patch"

printf 'Building Redox %s (%s)\n' "$REDOX_REVISION" "$REDOX_CONFIG"
printf 'Explicit build reason: %s\n' "${ORUN_BUILD_REASON:-missing}"
printf 'Command: %s\n' "$command_text"
printf 'Build log: %s\n' "$log"
if (
  cd "$REDOX_CHECKOUT"
  if [[ "$container_reused" == true ]]; then
    mkdir -p build
    printf 'Reusing restored redox-base image; validating it with make container_touch.\n'
    make container_touch "ARCH=$REDOX_ARCH" "CONFIG_NAME=$REDOX_CONFIG" PODMAN_BUILD=1 \\
      "PREFIX_BINARY=$REDOX_PREFIX_BINARY" "PREFIX_USE_UPSTREAM_RUST_COMPILER=$REDOX_PREFIX_USE_UPSTREAM_RUST_COMPILER" \\
      "REPO_BINARY=$REDOX_REPO_BINARY" "USE_SELINUX=$REDOX_USE_SELINUX"
  else
    printf 'No restored redox-base image; upstream will build the container.\n'
  fi
  if [[ "$container_reused" == true ]]; then
    bash "$ORUN_ROOT/scripts/redox/ensure-container-toolchain.sh" "$REDOX_CHECKOUT"
  fi
  make all "ARCH=$REDOX_ARCH" "CONFIG_NAME=$REDOX_CONFIG" PODMAN_BUILD=1 \
    "PREFIX_BINARY=$REDOX_PREFIX_BINARY" "PREFIX_USE_UPSTREAM_RUST_COMPILER=$REDOX_PREFIX_USE_UPSTREAM_RUST_COMPILER" \
    "REPO_BINARY=$REDOX_REPO_BINARY" "USE_SELINUX=$REDOX_USE_SELINUX"
) 2>&1 | tee "$log"; then
  build_status=0
else
  build_status=$?
fi

# Capture the exact build-container image, parent reference, package manifest,
# apt source configuration and toolchain versions into the uploaded evidence.
# A successful image is not publishable without a complete provenance record.
# Failed builds still attempt best-effort capture so their diagnostics survive.
if [[ "$build_status" -eq 0 ]]; then
  if ! bash "$ORUN_ROOT/scripts/redox/capture-container-provenance.sh" "$evidence" "$REDOX_CHECKOUT"; then
    die "refusing to publish a successful Redox image without complete container provenance"
  fi
else
  bash "$ORUN_ROOT/scripts/redox/capture-container-provenance.sh" "$evidence" "$REDOX_CHECKOUT" || true
fi

finished="$(date -u +%Y-%m-%dT%H:%M:%SZ)"
duration="$(( $(date +%s) - started_epoch ))"
{
  printf 'redox_source_url=%s\n' "$REDOX_SOURCE_URL"
  printf 'redox_revision=%s\n' "$REDOX_REVISION"
  printf 'kernel_source_revision=%s\n' "$kernel_revision"
  printf 'fstools_workspace_patch_sha256=%s\n' "$workspace_patch_sha"
  printf 'redox_arch=%s\n' "$REDOX_ARCH"
  printf 'redox_config=%s\n' "$REDOX_CONFIG"
  printf 'build_command=%s\n' "$command_text"
  printf 'build_authorization_reason=%s\n' "${ORUN_BUILD_REASON:-missing}"
  printf 'build_started_utc=%s\n' "$started"
  printf 'build_finished_utc=%s\n' "$finished"
  printf 'build_duration_seconds=%s\n' "$duration"
  printf 'build_exit_status=%s\n' "$build_status"
  printf 'container_image_reused=%s\n' "$container_reused"
  printf 'host_kernel=%s\n' "$(uname -a)"
  if [[ -r /etc/os-release ]]; then
    . /etc/os-release
    printf 'host_os=%s\n' "${PRETTY_NAME:-unknown}"
  else
    printf 'host_os=unknown\n'
  fi
  printf 'github_runner_image_os=%s\n' "${ImageOS:-unknown}"
  printf 'github_runner_image_version=%s\n' "${ImageVersion:-unknown}"
  printf 'github_runner_arch=%s\n' "${RUNNER_ARCH:-unknown}"
  printf 'host_arch=%s\n' "$(uname -m)"
  printf 'make_version=%s\n' "$(make --version | head -n1)"
  printf 'podman_version=%s\n' "$(podman --version)"
  printf 'host_cargo_version=%s\n' "$(cargo --version)"
  printf 'host_rustc_version=%s\n' "$(rustc --version)"
  printf 'fuse3_version=%s\n' "$(pkg-config --modversion fuse3)"
  printf 'container_image_id=%s\n' "$(podman image inspect --format '{{.Id}}' redox-base 2>/dev/null || printf unavailable)"
  printf 'containerfile_sha256=%s\n' "$(sha256sum "$REDOX_CHECKOUT/podman/redox-base-containerfile" | awk '{print $1}')"
  printf 'image_path=%s\n' "$image"
  if [[ -s "$image" ]]; then
    printf 'image_size_bytes=%s\n' "$(stat -c %s "$image")"
    sha256sum "$image" > "$evidence/image.sha256"
  fi
} > "$evidence/run.env"

if [[ "$build_status" -ne 0 ]]; then
  printf 'Redox build failed (exit %s); evidence: %s\n' "$build_status" "$evidence" >&2
  exit "$build_status"
fi
[[ -s "$image" ]] || die "build completed without expected image: $image"
# Mark the host-tool workspace patch as applied only after the complete image
# build succeeds. prepare.sh uses this hash to invalidate stale cached fstools.
printf '%s\n' "$workspace_patch_sha" > "$REDOX_CHECKOUT/build/.orun-fstools-workspace-patch"
printf 'Image checksum: '
cat "$evidence/image.sha256"
printf 'Build evidence: %s\n' "$evidence"
