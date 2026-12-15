#!/usr/bin/env bash
set -euo pipefail
source "$(dirname -- "${BASH_SOURCE[0]}")/common.sh"

need make
need qemu-system-x86_64
need script
need sha256sum
validate_checkout
image="$REDOX_CHECKOUT/build/$REDOX_ARCH/$REDOX_CONFIG/harddrive.img"
[[ -s "$image" ]] || die "Redox image missing: run scripts/redox/build.sh"

stamp="$(date -u +%Y%m%dT%H%M%SZ)"
evidence="$ORUN_EVIDENCE_DIR/$stamp"
mkdir -p "$evidence"
log="$evidence/console.log"
command_text="make qemu ARCH=$REDOX_ARCH CONFIG_NAME=$REDOX_CONFIG gpu=no kvm=no USE_SELINUX=$REDOX_USE_SELINUX"

printf 'Launching Redox with QEMU; Ctrl-C exits the guest.\n'
printf 'Serial console is attached to this terminal.\n'
printf 'Console transcript: %s\n' "$log"
printf 'Command: %s\n' "$command_text"

set +e
(
  cd "$REDOX_CHECKOUT"
  script -qefc "$command_text" "$log"
)
run_status=$?
set -e

{
  printf 'redox_source_url=%s\n' "$REDOX_SOURCE_URL"
  printf 'redox_revision=%s\n' "$REDOX_REVISION"
  printf 'redox_arch=%s\n' "$REDOX_ARCH"
  printf 'redox_config=%s\n' "$REDOX_CONFIG"
  printf 'qemu_command=%s\n' "$command_text"
  printf 'qemu_version=%s\n' "$(qemu-system-x86_64 --version | head -n1)"
  printf 'image_path=%s\n' "$image"
  sha256sum "$image" | sed 's/^/image_sha256=/'
  printf 'run_finished_utc=%s\n' "$(date -u +%Y-%m-%dT%H:%M:%SZ)"
  printf 'qemu_exit_status=%s\n' "$run_status"
} > "$evidence/run.env"

printf 'QEMU session ended with status %s. Evidence: %s\n' "$run_status" "$evidence"
exit "$run_status"
