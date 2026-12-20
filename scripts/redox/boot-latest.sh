#!/usr/bin/env bash
# Download and boot the latest successful branded candidate (or upstream image on request).
# Branded and upstream guest disks are isolated and persist independently.
set -euo pipefail

ROOT="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/../.." && pwd)"
# shellcheck disable=SC1091
source "$ROOT/config/redox.env"

REPO="${ORUN_GITHUB_REPOSITORY:-zharia/orun}"
BUILD_BRANCH="${ORUN_QEMU_BUILD_BRANCH:-main}"
CACHE_ROOT="${ORUN_CACHE_DIR:-$ROOT/.cache}"
IMAGE_FLAVOUR="${ORUN_QEMU_BRANDED:-1}"
# Preserve the original upstream cache path so existing guest state is not stranded.
# The branded candidate has its own disposable disk and metadata.
if [[ "$IMAGE_FLAVOUR" == 1 ]]; then
  GUEST_ROOT="$CACHE_ROOT/redox-runtime/branded"
  RUN_METADATA="$CACHE_ROOT/latest-redox-branded.env"
else
  GUEST_ROOT="$CACHE_ROOT/redox-runtime"
  RUN_METADATA="$CACHE_ROOT/latest-redox-build.env"
fi
BUILD_ROOT="$GUEST_ROOT/build/$REDOX_ARCH/$REDOX_CONFIG"
EVIDENCE_ROOT="${ORUN_EVIDENCE_DIR:-$ROOT/.orun/evidence}"
MEMORY_MIB="${ORUN_QEMU_MEMORY_MIB:-2048}"
CPU_COUNT="${ORUN_QEMU_CPUS:-4}"
NETWORK_DEVICE="${ORUN_QEMU_NETWORK_DEVICE:-e1000}"
ACCELERATOR="${ORUN_QEMU_ACCEL:-auto}"
PACKET_CAPTURE="${ORUN_QEMU_PACKET_CAPTURE:-0}"

die() { printf 'error: %s\n' "$*" >&2; exit 1; }
[[ "$IMAGE_FLAVOUR" == 0 || "$IMAGE_FLAVOUR" == 1 ]] || die "ORUN_QEMU_BRANDED must be 0 or 1"
need() { command -v "$1" >/dev/null 2>&1 || die "required command not found: $1"; }

usage() {
  cat <<'USAGE'
Usage: bash scripts/redox/boot-latest.sh [--download-only] [--update-image] [--help]

Finds the latest successful branded candidate by default, verifies its composition evidence
and disk checksum, and boots it in a graphical QEMU window. Set ORUN_QEMU_BRANDED=0
for the ordinary Build Redox image.

Defaults:
  Guest RAM:       2048 MiB
  Guest CPUs:      4
  Network:         QEMU user-mode NAT (outbound access; no host bridge)
  Display:         QEMU standard VGA
  Guest disk:      branded: .cache/redox-runtime/branded/...; upstream: legacy .cache/redox-runtime/...
  Image updates:   opt-in with --update-image; previous disks are archived

Environment overrides:
  ORUN_GITHUB_REPOSITORY       GitHub owner/repository (default: zharia/orun)
  ORUN_QEMU_BUILD_BRANCH       Build/candidate branch to download (default: main)
  ORUN_QEMU_BRANDED            1=branded candidate (default), 0=upstream image
  ORUN_CACHE_DIR               Cache root (default: repository .cache)
  ORUN_QEMU_MEMORY_MIB         Guest RAM in MiB (default: 2048)
  ORUN_QEMU_CPUS               Guest CPU count (default: 4)
  ORUN_QEMU_NETWORK_DEVICE     e1000 or virtio (default: e1000)
  ORUN_QEMU_ACCEL              auto, kvm, or tcg (default: auto)
  ORUN_QEMU_PACKET_CAPTURE     1 to enable network.pcap capture (default: 0)
  ORUN_QEMU_FIRMWARE           Explicit OVMF_CODE firmware file
  ORUN_QEMU_VARS               Explicit matching OVMF_VARS template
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

[[ -n "$BUILD_BRANCH" ]] || die "ORUN_QEMU_BUILD_BRANCH must not be empty"
[[ "$(uname -s)" == Linux ]] || die "this launcher targets a Linux host"
[[ "$(uname -m)" == x86_64 ]] || die "this launcher requires an x86_64 host"
[[ "$MEMORY_MIB" =~ ^[0-9]+$ ]] && (( MEMORY_MIB >= 2048 )) || die "guest memory must be at least 2048 MiB"
[[ "$CPU_COUNT" =~ ^[1-9][0-9]*$ ]] || die "guest CPU count must be a positive integer"
[[ "$NETWORK_DEVICE" == e1000 || "$NETWORK_DEVICE" == virtio ]] || die "network device must be e1000 or virtio"
[[ "$ACCELERATOR" == auto || "$ACCELERATOR" == kvm || "$ACCELERATOR" == tcg ]] || die "ORUN_QEMU_ACCEL must be auto, kvm, or tcg"
[[ "$PACKET_CAPTURE" == 0 || "$PACKET_CAPTURE" == 1 ]] || die "ORUN_QEMU_PACKET_CAPTURE must be 0 or 1"

for tool in gh jq sha256sum unzip find awk base64 curl stat sed grep date install realpath cp mv rm; do need "$tool"; done
if [[ "$download_only" != true ]]; then need qemu-system-x86_64; fi
gh auth status >/dev/null 2>&1 || die "GitHub CLI is not authenticated; run: gh auth login"

mkdir -p "$CACHE_ROOT" "$EVIDENCE_ROOT"

if [[ "$IMAGE_FLAVOUR" == 1 ]]; then
  printf 'Image flavour: BRANDED disposable candidate\\n'
  printf 'Finding the latest successful branding-candidate run on %s...\\n' "$BUILD_BRANCH"
  candidate_runs="$(gh api "repos/$REPO/actions/workflows/compose-branding-candidate.yml/runs?branch=$BUILD_BRANCH&status=completed&per_page=30")"
  candidate_run="$(jq -ce --arg branch "$BUILD_BRANCH" '[.workflow_runs[] | select(.conclusion == "success" and .head_branch == $branch)] | sort_by(.run_number) | last' <<<"$candidate_runs")" || die "no successful branded candidate found on $BUILD_BRANCH"
  run_id="$(jq -r '.id' <<<"$candidate_run")"
  run_sha="$(jq -r '.head_sha' <<<"$candidate_run")"
  run_number="$(jq -r '.run_number' <<<"$candidate_run")"
  artifact_name="orun-branded-disposable-candidate-$run_id"
  evidence_name=""
else
  printf 'Image flavour: UPSTREAM Redox build\\n'
  printf 'Finding the latest successful Redox image build on %s...\\n' "$BUILD_BRANCH"
  runs_json="$(gh api "repos/$REPO/actions/workflows/build-redox.yml/runs?branch=$BUILD_BRANCH&status=completed&per_page=30")"
  run_json="$(jq -ce --arg branch "$BUILD_BRANCH" '[.workflow_runs[] | select(.conclusion == "success" and .head_branch == $branch)] | sort_by(.run_number) | last' <<<"$runs_json")" ||
    die "no successful Build Redox run was found on $BUILD_BRANCH"
  run_id="$(jq -r '.id' <<<"$run_json")"
  run_sha="$(jq -r '.head_sha' <<<"$run_json")"
  run_number="$(jq -r '.run_number' <<<"$run_json")"
  artifact_name="redox-x86_64-desktop-$run_id"
  evidence_name="redox-build-evidence-$run_id"
fi

[[ "$run_sha" =~ ^[0-9a-f]{40}$ ]] || die "GitHub returned an invalid build commit"
printf 'Build #%s | run %s | commit %s\n' "$run_number" "$run_id" "$run_sha"

# Confirm the ordinary image was built with the same source/configuration pin.
if [[ "$IMAGE_FLAVOUR" == 0 ]]; then
build_config_json="$(gh api "repos/$REPO/contents/config/redox.env?ref=$run_sha")" ||
  die "cannot read config/redox.env from the image build commit"
jq -r '.content' <<<"$build_config_json" | base64 --decode > "$CACHE_ROOT/build-redox.env"
cmp -s "$ROOT/config/redox.env" "$CACHE_ROOT/build-redox.env" ||
  die "latest image build used a different config/redox.env; refusing an unverified boot"
fi

# Fetch the exact upstream make/qemu definitions for this image.
# Published disk images are bootable artifacts; runtime use must not clone
# Redox sources or invoke the upstream build system.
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
  if [[ "$IMAGE_FLAVOUR" == 1 ]]; then
    composition="$(find "$tmp_image" -type f -name composition.json -print -quit)"
    [[ -n "$composition" && -s "$composition" ]] || die "branded candidate is missing composition.json evidence"
    jq -e '.schema_version == 1 and .result == "composed-not-yet-guest-accepted" and .accepted_base_image.modified == false and .accepted_base_image.sha256_before == "701dfc4e53060287d5362902577bb581e6349c2ba3c5d9dad54e40ee741da374" and .accepted_base_image.sha256_after == "701dfc4e53060287d5362902577bb581e6349c2ba3c5d9dad54e40ee741da374" and .package_database == "not-updated; direct file replacement is for disposable acceptance only"' "$composition" >/dev/null || die "branded candidate provenance/evidence is invalid"
    expected_sha="$(jq -r '.candidate_image.sha256' "$composition")"
    actual_sha="$(sha256sum "$downloaded_image" | awk '{print $1}')"
    [[ "$expected_sha" =~ ^[0-9a-f]{64}$ && "$actual_sha" == "$expected_sha" ]] || die "branded candidate SHA-256 does not match composition evidence"
    printf 'Branded candidate SHA-256 verified: %s\\n' "$actual_sha"
  fi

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
image_flavour=$([[ "$IMAGE_FLAVOUR" == 1 ]] && printf branded || printf upstream)
build_run_id=$run_id
build_branch=$BUILD_BRANCH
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
# The downloaded artifact is SHA-256 verified before installation above.
# harddrive.img is subsequently the user's writable guest disk; its contents
# are expected to change as Redox writes files and updates filesystem metadata.
# Never compare its live checksum with the immutable download checksum here.
actual_sha="$(sha256sum "$image" | awk '{print $1}')"
printf 'Persistent guest disk: %s (%s bytes)\n' "$image" "$(stat -c %s "$image")"
printf 'Current disk SHA-256 (informational; changes during guest use): %s\n' "$actual_sha"

if [[ "$download_only" == true ]]; then
  printf 'Download complete. Run this script again without --download-only to boot.\n'
  exit 0
fi

firmware="${ORUN_QEMU_FIRMWARE:-}"
firmware_vars="${ORUN_QEMU_VARS:-}"
if [[ -z "$firmware" ]]; then
  for candidate in \
    /usr/share/edk2/x64/OVMF_CODE.4m.fd \
    /usr/share/edk2/x64/OVMF_CODE.fd \
    /usr/share/OVMF/OVMF_CODE.fd \
    /usr/share/ovmf/OVMF_CODE.fd \
    /usr/share/qemu/edk2-x86_64-code.fd; do
    if [[ -s "$candidate" ]]; then firmware="$candidate"; break; fi
  done
fi
[[ -n "$firmware" && -s "$firmware" ]] || die "OVMF code firmware not found. Install edk2-ovmf; inspect with: pacman -Ql edk2-ovmf | grep -E 'OVMF_CODE.*fd$'"
firmware="$(realpath "$firmware")"

if [[ -z "$firmware_vars" ]]; then
  firmware_dir="$(dirname "$firmware")"
  firmware_base="$(basename "$firmware")"
  case "$firmware_base" in
    OVMF_CODE.4m.fd) candidates=("$firmware_dir/OVMF_VARS.4m.fd" "$firmware_dir/OVMF_VARS.fd") ;;
    OVMF_CODE.fd) candidates=("$firmware_dir/OVMF_VARS.fd" "$firmware_dir/OVMF_VARS.4m.fd") ;;
    *code*) candidates=("$firmware_dir/${firmware_base/code/vars}" "$firmware_dir/OVMF_VARS.fd" "$firmware_dir/OVMF_VARS.4m.fd") ;;
    *) candidates=("$firmware_dir/OVMF_VARS.4m.fd" "$firmware_dir/OVMF_VARS.fd") ;;
  esac
  for candidate in "${candidates[@]}"; do
    if [[ -s "$candidate" ]]; then firmware_vars="$candidate"; break; fi
  done
fi
[[ -n "$firmware_vars" && -s "$firmware_vars" ]] || die "OVMF variable-store template not found. Set ORUN_QEMU_VARS to the matching OVMF_VARS file."
firmware_vars="$(realpath "$firmware_vars")"

# Each guest gets a writable private copy; never modify the system template.
vars_disk="$BUILD_ROOT/OVMF_VARS.fd"
if [[ ! -s "$vars_disk" ]]; then
  install -m 0644 "$firmware_vars" "$vars_disk"
fi

# Reproduce the pinned upstream x86_64 QEMU defaults directly. Booting the
# published image is deliberately independent of the Redox source tree/Makefile.
extra_disk="$BUILD_ROOT/extra.img"
if [[ ! -e "$extra_disk" ]]; then
  need truncate
  truncate -s 1G "$extra_disk"
fi
[[ -s "$extra_disk" ]] || die "secondary Redox disk is empty: $extra_disk"

# Select acceleration deliberately. A silent fallback to single-threaded TCG
# is a common cause of apparently inexplicable guest slowness.
kvm_available=false
if [[ -c /dev/kvm && -r /dev/kvm && -w /dev/kvm ]]; then
  kvm_available=true
fi
case "$ACCELERATOR" in
  auto)
    if [[ "$kvm_available" == true ]]; then
      accel_args=(-accel kvm -cpu host)
      acceleration_name="KVM (hardware virtualisation)"
    else
      accel_args=(-accel tcg,thread=multi -cpu max)
      acceleration_name="TCG (multi-threaded software emulation)"
    fi
    ;;
  kvm)
    [[ "$kvm_available" == true ]] || die "KVM was requested but /dev/kvm is absent or not readable/writable by this user"
    accel_args=(-accel kvm -cpu host)
    acceleration_name="KVM (hardware virtualisation)"
    ;;
  tcg)
    accel_args=(-accel tcg,thread=multi -cpu max)
    acceleration_name="TCG (multi-threaded software emulation)"
    ;;
esac

qemu_args=(
  -name "Orun $([[ "$IMAGE_FLAVOUR" == 1 ]] && printf branded || printf upstream) $REDOX_ARCH"
  -smp "$CPU_COUNT"
  -m "$MEMORY_MIB"
  -machine q35
  -device qemu-xhci
  -device ich9-intel-hda
  -device hda-output
  -chardev stdio,id=debug,signal=off,mux=on
  -serial chardev:debug
  -mon chardev=debug
  -netdev user,id=net0
  -vga std
  -drive "file=$image,format=raw,if=none,id=drv0"
  -device nvme,drive=drv0,serial=NVME_SERIAL
  -drive "file=$extra_disk,format=raw,if=none,id=drv1"
  -device nvme,drive=drv1,serial=NVME_EXTRA
  -drive "if=pflash,format=raw,readonly=on,file=$firmware"
  -drive "if=pflash,format=raw,file=$vars_disk"
  "${accel_args[@]}"
)
if [[ "$PACKET_CAPTURE" == 1 ]]; then
  qemu_args+=(-object "filter-dump,id=f1,netdev=net0,file=$BUILD_ROOT/network.pcap")
fi
if [[ "$NETWORK_DEVICE" == virtio ]]; then
  qemu_args+=(-device virtio-net,netdev=net0)
else
  qemu_args+=(-device e1000,netdev=net0,id=nic0)
fi

printf '\nLaunching Redox in QEMU...\n'
printf 'Acceleration: %s\n' "$acceleration_name"
printf 'RAM: %s MiB | CPUs: %s | Network: %s (user-mode NAT)\n' "$MEMORY_MIB" "$CPU_COUNT" "$NETWORK_DEVICE"
printf 'Display: standard VGA | OVMF code: %s\n' "$firmware"
printf 'Packet capture: %s\n' "$PACKET_CAPTURE"
printf 'OVMF variables: %s\n' "$vars_disk"
printf 'Persistent disks: %s and %s\n' "$image" "$extra_disk"
printf 'Close the QEMU window or press Ctrl-C in this terminal to stop the VM.\n'
printf 'No host directories are shared with the guest.\n\n'

exec qemu-system-x86_64 "${qemu_args[@]}"
