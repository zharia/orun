#!/usr/bin/env bash
# Download the latest successful Ọ̀run Redox build and boot it locally.
# The guest disk remains in .cache/redox-runtime and is not recreated between runs.
set -euo pipefail

ROOT="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/../.." && pwd)"
# shellcheck disable=SC1091
source "$ROOT/config/redox.env"

REPO="${ORUN_GITHUB_REPOSITORY:-zharia/orun}"
CACHE_ROOT="${ORUN_CACHE_DIR:-$ROOT/.cache}"
GUEST_ROOT="$CACHE_ROOT/redox-runtime"
BUILD_ROOT="$GUEST_ROOT/build/$REDOX_ARCH/$REDOX_CONFIG"
EVIDENCE_ROOT="${ORUN_EVIDENCE_DIR:-$ROOT/.orun/evidence}"
RUN_METADATA="$CACHE_ROOT/latest-redox-build.env"
MEMORY_MIB="${ORUN_QEMU_MEMORY_MIB:-2048}"
CPU_COUNT="${ORUN_QEMU_CPUS:-4}"
NETWORK_DEVICE="${ORUN_QEMU_NETWORK_DEVICE:-e1000}"

die() { printf 'error: %s\n' "$*" >&2; exit 1; }
need() { command -v "$1" >/dev/null 2>&1 || die "required command not found: $1"; }

usage() {
  cat <<'USAGE'
Usage: bash scripts/redox/boot-latest.sh [--download-only] [--update-image] [--help]

Finds the latest successful Build Redox workflow on main, downloads its
x86_64 desktop disk image, verifies it against the build evidence, and boots
it in a graphical QEMU window.

Defaults:
  Guest RAM:       2048 MiB
  Guest CPUs:      4
  Network:         QEMU user-mode NAT (outbound access; no host bridge)
  Display:         QEMU standard VGA
  Guest disk:      persistent .cache/redox-runtime/build/x86_64/desktop/harddrive.img
  Image updates:   opt-in with --update-image; previous disks are archived

Environment overrides:
  ORUN_GITHUB_REPOSITORY       GitHub owner/repository (default: zharia/orun)
  ORUN_CACHE_DIR               Cache root (default: repository .cache)
  ORUN_QEMU_MEMORY_MIB         Guest RAM in MiB (default: 2048)
  ORUN_QEMU_CPUS               Guest CPU count (default: 4)
  ORUN_QEMU_NETWORK_DEVICE     e1000 or virtio (default: e1000)
  ORUN_QEMU_FIRMWARE           Explicit OVMF firmware file
USAGE
}

download_only=false
update_image=false
while (($#)); do
  case "$1" in
    --download-only) download_only=true ;;
    --update-image) update_image=true ;;
    --help|-h) usage; exit 0 ;;
    *) die "unknown argument: $1 (use --help)" ;;
  esac
  shift
done

[[ "$(uname -s)" == Linux ]] || die "this launcher targets a Linux host"
[[ "$(uname -m)" == x86_64 ]] || die "this launcher requires an x86_64 host"
[[ "$MEMORY_MIB" =~ ^[0-9]+$ ]] && (( MEMORY_MIB >= 2048 )) || die "guest memory must be at least 2048 MiB"
[[ "$CPU_COUNT" =~ ^[1-9][0-9]*$ ]] || die "guest CPU count must be a positive integer"
[[ "$NETWORK_DEVICE" == e1000 || "$NETWORK_DEVICE" == virtio ]] || die "network device must be e1000 or virtio"

for tool in gh jq git make qemu-system-x86_64 sha256sum unzip find awk base64 curl stat; do need "$tool"; done
gh auth status >/dev/null 2>&1 || die "GitHub CLI is not authenticated; run: gh auth login"

mkdir -p "$CACHE_ROOT" "$EVIDENCE_ROOT"

printf 'Finding the latest successful Redox image build on main...\n'
runs_json="$(gh api "repos/$REPO/actions/workflows/build-redox.yml/runs?branch=main&status=completed&per_page=30")"
run_json="$(jq -ce '[.workflow_runs[] | select(.conclusion == "success" and .head_branch == "main")] | sort_by(.run_number) | last' <<<"$runs_json")" ||
  die "no successful Build Redox run was found on main"
run_id="$(jq -r '.id' <<<"$run_json")"
run_sha="$(jq -r '.head_sha' <<<"$run_json")"
run_number="$(jq -r '.run_number' <<<"$run_json")"
artifact_name="redox-x86_64-desktop-$run_id"
evidence_name="redox-build-evidence-$run_id"

[[ "$run_sha" =~ ^[0-9a-f]{40}$ ]] || die "GitHub returned an invalid build commit"
printf 'Build #%s | run %s | commit %s\n' "$run_number" "$run_id" "$run_sha"

# Confirm the image was built with the same source/configuration pin.
build_config_json="$(gh api "repos/$REPO/contents/config/redox.env?ref=$run_sha")" ||
  die "cannot read config/redox.env from the image build commit"
jq -r '.content' <<<"$build_config_json" | base64 --decode > "$CACHE_ROOT/build-redox.env"
cmp -s "$ROOT/config/redox.env" "$CACHE_ROOT/build-redox.env" ||
  die "latest image build used a different config/redox.env; refusing an unverified boot"

# Fetch the exact upstream make/qemu definitions for this image.
if [[ ! -d "$GUEST_ROOT/.git" ]]; then
  [[ ! -e "$GUEST_ROOT" ]] || [[ -z "$(find "$GUEST_ROOT" -mindepth 1 -maxdepth 1 -print -quit)" ]] ||
    die "runtime directory exists but is not an empty Redox checkout: $GUEST_ROOT"
  mkdir -p "$GUEST_ROOT"
  git -C "$GUEST_ROOT" init
  git -C "$GUEST_ROOT" remote add origin "$REDOX_SOURCE_URL"
fi
origin="$(git -C "$GUEST_ROOT" remote get-url origin)"
[[ "$origin" == "$REDOX_SOURCE_URL" ]] || die "cached Redox runtime checkout has unexpected origin: $origin"
git -C "$GUEST_ROOT" fetch --no-tags --depth=1 origin "$REDOX_REVISION"
git -C "$GUEST_ROOT" checkout --detach -f FETCH_HEAD
[[ "$(git -C "$GUEST_ROOT" rev-parse HEAD)" == "$REDOX_REVISION" ]] ||
  die "runtime checkout did not resolve to the pinned Redox revision"
mkdir -p "$BUILD_ROOT"

image="$BUILD_ROOT/harddrive.img"
cached_run_id=""
if [[ -f "$RUN_METADATA" ]]; then
  cached_run_id="$(sed -n 's/^build_run_id=//p' "$RUN_METADATA")"
fi

download_image=true
if [[ -s "$image" && -n "$cached_run_id" ]]; then
  if [[ "$cached_run_id" == "$run_id" ]]; then
    printf 'The latest build image is already downloaded.\n'
    download_image=false
  elif [[ "$update_image" != true ]]; then
    printf 'A newer build is available, but preserving the existing persistent guest disk from run %s.\n' "$cached_run_id"
    printf 'Use --update-image to archive that disk and install the latest image.\n'
    download_image=false
  else
    archive="$CACHE_ROOT/redox-images/$cached_run_id"
    mkdir -p "$archive"
    cp -n "$image" "$archive/harddrive.img" || die "could not archive previous guest disk"
    cp -f "$RUN_METADATA" "$archive/build.env"
    printf 'Previous guest disk archived at %s\n' "$archive"
  fi
elif [[ -e "$image" && -z "$cached_run_id" ]]; then
  die "an unmanaged disk image already exists at $image; move it aside before using this launcher"
fi

download_artifact() {
  local artifact_id="$1" artifact_name_local="$2" destination="$3" size_bytes="$4"
  local archive="$CACHE_ROOT/$artifact_name_local.zip"
  local token
  token="$(gh auth token --hostname github.com)" || die "could not obtain GitHub CLI authentication token"
  [[ -n "$token" ]] || die "GitHub CLI returned an empty authentication token"
  printf 'Downloading %s (%s bytes)...\n' "$artifact_name_local" "$size_bytes"
  # GitHub redirects the artifact request to short-lived object storage.
  # curl strips Authorization on cross-host redirects and displays byte progress.
  export GH_DOWNLOAD_TOKEN="$token"
  if ! curl --fail --location --show-error --progress-bar \
      --retry 3 --retry-delay 2 --connect-timeout 20 --max-time 0 \
      --header "Authorization: Bearer $GH_DOWNLOAD_TOKEN" \
      --header "Accept: application/vnd.github+json" \
      "https://api.github.com/repos/$REPO/actions/artifacts/$artifact_id/zip" \
      --output "$archive"; then
    rm -f "$archive"
    unset GH_DOWNLOAD_TOKEN
    die "artifact download failed: $artifact_name_local"
  fi
  unset GH_DOWNLOAD_TOKEN
  printf 'Extracting %s...\n' "$artifact_name_local"
  unzip -oq "$archive" -d "$destination" || die "could not extract artifact: $artifact_name_local"
  rm -f "$archive"
}

if [[ "$download_image" == true ]]; then
  artifact_json="$(gh api "repos/$REPO/actions/runs/$run_id/artifacts")"
  artifact_id="$(jq -er --arg name "$artifact_name" '.artifacts[] | select(.name == $name and .expired == false) | .id' <<<"$artifact_json")" ||
    die "latest successful build has no unexpired image artifact: $artifact_name"
  artifact_size="$(jq -er --arg name "$artifact_name" '.artifacts[] | select(.name == $name and .expired == false) | .size_in_bytes' <<<"$artifact_json")"
  tmp_image="$CACHE_ROOT/redox-image-download"
  tmp_evidence="$CACHE_ROOT/redox-evidence-download"
  rm -rf "$tmp_image" "$tmp_evidence"
  mkdir -p "$tmp_image" "$tmp_evidence"
  download_artifact "$artifact_id" "$artifact_name" "$tmp_image" "$artifact_size"
  downloaded_image="$(find "$tmp_image" -type f -name harddrive.img -print -quit)"
  [[ -n "$downloaded_image" && -s "$downloaded_image" ]] || die "downloaded artifact does not contain harddrive.img"

  printf 'Downloading build checksum evidence...\n'
  evidence_id="$(jq -r --arg name "$evidence_name" '[.artifacts[] | select(.name == $name and .expired == false) | .id][0] // empty' <<<"$artifact_json")"
  if [[ -n "$evidence_id" ]]; then
    evidence_size="$(jq -r --arg name "$evidence_name" '[.artifacts[] | select(.name == $name and .expired == false) | .size_in_bytes][0] // 0' <<<"$artifact_json")"
    download_artifact "$evidence_id" "$evidence_name" "$tmp_evidence" "$evidence_size"
    checksum_file="$(find "$tmp_evidence" -type f -name image.sha256 -print -quit)"
    if [[ -n "$checksum_file" ]]; then
      expected_sha="$(awk 'NR==1 {print $1}' "$checksum_file")"
      downloaded_sha="$(sha256sum "$downloaded_image" | awk '{print $1}')"
      [[ "$expected_sha" =~ ^[0-9a-f]{64}$ ]] || die "build evidence contains an invalid SHA-256"
      [[ "$downloaded_sha" == "$expected_sha" ]] || die "downloaded disk image SHA-256 does not match build evidence"
      printf 'Image SHA-256 verified: %s\n' "$downloaded_sha"
    else
      printf 'warning: no image.sha256 in build evidence; relying on GitHub artifact transport integrity.\n' >&2
    fi
  else
    printf 'warning: build-evidence artifact unavailable; relying on GitHub artifact transport integrity.\n' >&2
  fi

  install -m 0644 "$downloaded_image" "$image.new"
  mv -f "$image.new" "$image"
  cat > "$RUN_METADATA" <<META
build_run_id=$run_id
build_run_number=$run_number
build_commit=$run_sha
redox_source_revision=$REDOX_REVISION
image_path=$image
image_sha256=$(sha256sum "$image" | awk '{print $1}')
downloaded_utc=$(date -u +%Y-%m-%dT%H:%M:%SZ)
META
  rm -rf "$tmp_image" "$tmp_evidence"
fi
[[ -s "$image" ]] || die "Redox image is missing or empty: $image"
actual_sha="$(sha256sum "$image" | awk '{print $1}')"
if [[ -f "$RUN_METADATA" ]] && grep -Fxq "build_run_id=$run_id" "$RUN_METADATA"; then
  recorded_sha="$(sed -n 's/^image_sha256=//p' "$RUN_METADATA")"
  [[ "$recorded_sha" == "$actual_sha" ]] || die "cached image checksum differs from its download record; delete $image and rerun"
fi
printf 'Disk image: %s (%s bytes)\n' "$image" "$(stat -c %s "$image")"
printf 'SHA-256: %s\n' "$actual_sha"

if [[ "$download_only" == true ]]; then
  printf 'Download complete. Run this script again without --download-only to boot.\n'
  exit 0
fi

firmware="${ORUN_QEMU_FIRMWARE:-}"
if [[ -z "$firmware" ]]; then
  for candidate in \
    /usr/share/edk2/x64/OVMF_CODE.4m.fd \
    /usr/share/edk2/x64/OVMF_CODE.fd \
    /usr/share/OVMF/OVMF_CODE.fd \
    /usr/share/ovmf/OVMF.fd \
    /usr/share/qemu/edk2-x86_64-code.fd; do
    if [[ -s "$candidate" ]]; then firmware="$candidate"; break; fi
  done
fi
[[ -n "$firmware" && -s "$firmware" ]] || die "OVMF firmware not found; install edk2-ovmf or set ORUN_QEMU_FIRMWARE"
firmware="$(realpath "$firmware")"

# The upstream Redox make target supplies the correct machine, firmware,
# disk controller and serial-console wiring for this pinned Redox revision.
# Create the same minimal config used by the CI QEMU verifier if absent.
if [[ ! -e "$GUEST_ROOT/.config" ]]; then
  cat > "$GUEST_ROOT/.config" <<CONFIG
PODMAN_BUILD?=0
ARCH?=$REDOX_ARCH
CONFIG_NAME?=$REDOX_CONFIG
REPO_BINARY?=$REDOX_REPO_BINARY
USE_SELINUX?=$REDOX_USE_SELINUX
CONFIG
fi

export REDOX_REVISION
export QEMU_MEM="$MEMORY_MIB"
export QEMU_SMP="$CPU_COUNT"

printf '\nLaunching Redox in QEMU...\n'
printf 'RAM: %s MiB | CPUs: %s | Network: %s (user-mode NAT)\n' "$MEMORY_MIB" "$CPU_COUNT" "$NETWORK_DEVICE"
printf 'Display: standard VGA | Firmware: %s\n' "$firmware"
printf 'Disk changes are persistent in %s\n' "$image"
printf 'Close the QEMU window or press Ctrl-C in this terminal to stop the VM.\n'
printf 'No host directories are shared with the guest.\n\n'

cd "$GUEST_ROOT"
exec make qemu \
  "ARCH=$REDOX_ARCH" \
  "CONFIG_NAME=$REDOX_CONFIG" \
  PODMAN_BUILD=0 \
  SKIP_CHECK_TOOLS=1 \
  "QEMU_MEM=$MEMORY_MIB" \
  "QEMU_SMP=$CPU_COUNT" \
  "FIRMWARE=$firmware" \
  "gpu=vga" \
  "kvm=$(if [[ -r /dev/kvm && -w /dev/kvm ]]; then printf yes; else printf no; fi)" \
  "net=$NETWORK_DEVICE" \
  serial=yes
