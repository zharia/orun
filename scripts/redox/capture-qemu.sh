#!/usr/bin/env bash
set -euo pipefail
source "$(dirname -- "${BASH_SOURCE[0]}")/common.sh"

need make
need qemu-system-x86_64
need timeout
need sha256sum
validate_checkout

image="$REDOX_CHECKOUT/build/$REDOX_ARCH/$REDOX_CONFIG/harddrive.img"
[[ -s "$image" ]] || die "Redox image missing: $image"

stamp="$(date -u +%Y%m%dT%H%M%SZ)"
evidence="$ORUN_EVIDENCE_DIR/qemu-capture-$stamp"
mkdir -p "$evidence"
serial_log="$evidence/serial.log"
stdout_log="$evidence/qemu.stdout.log"
started="$(date -u +%Y-%m-%dT%H:%M:%SZ)"
started_epoch="$(date +%s)"
command_text="timeout --signal=INT --kill-after=15s 120s make qemu ARCH=$REDOX_ARCH CONFIG_NAME=$REDOX_CONFIG gpu=no kvm=no net=no audio=no usb=no qemu_serial_logfile=$serial_log"

printf 'Capturing Redox QEMU serial output for up to 120 seconds.\n'
printf 'This is a boot diagnostic, not a userspace acceptance test.\n'
printf 'Command: %s\n' "$command_text"

set +e
(
  cd "$REDOX_CHECKOUT"
  timeout --signal=INT --kill-after=15s 120s make qemu \
    "ARCH=$REDOX_ARCH" "CONFIG_NAME=$REDOX_CONFIG" \
    gpu=no kvm=no net=no audio=no usb=no \
    "qemu_serial_logfile=$serial_log"
) 2>&1 | tee "$stdout_log"
run_status=${PIPESTATUS[0]}
set -e

finished="$(date -u +%Y-%m-%dT%H:%M:%SZ)"
duration="$(( $(date +%s) - started_epoch ))"
{
  printf 'redox_source_url=%s\n' "$REDOX_SOURCE_URL"
  printf 'redox_revision=%s\n' "$REDOX_REVISION"
  printf 'redox_arch=%s\n' "$REDOX_ARCH"
  printf 'redox_config=%s\n' "$REDOX_CONFIG"
  printf 'qemu_command=%s\n' "$command_text"
  printf 'qemu_version=%s\n' "$(qemu-system-x86_64 --version | head -n1)"
  printf 'image_size_bytes=%s\n' "$(stat -c %s "$image")"
  sha256sum "$image" | sed 's/^/image_sha256=/'
  printf 'capture_started_utc=%s\n' "$started"
  printf 'capture_finished_utc=%s\n' "$finished"
  printf 'capture_duration_seconds=%s\n' "$duration"
  printf 'qemu_exit_status=%s\n' "$run_status"
  if [[ "$run_status" == 124 || "$run_status" == 130 || "$run_status" == 0 ]]; then
    printf 'capture_result=window_completed_or_guest_exited\n'
  else
    printf 'capture_result=qemu_or_make_failed\n'
  fi
  printf 'acceptance_status=not_evaluated\n'
} > "$evidence/run.env"

printf 'QEMU capture ended with status %s. Evidence: %s\n' "$run_status" "$evidence"
if [[ "$run_status" != 124 && "$run_status" != 130 && "$run_status" != 0 ]]; then
  exit "$run_status"
fi
