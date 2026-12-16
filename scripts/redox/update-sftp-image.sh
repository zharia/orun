#!/usr/bin/env bash
# Incrementally install the Ọ̀run SFTP package into an existing Redox image.
# This intentionally does not run make all or rebuild the kernel/base image.
set -Eeuo pipefail
source "$(dirname -- "${BASH_SOURCE[0]}")/common.sh"

validate_pin
need bash
need cp
need date
need make
need pgrep
need sha256sum
need stat

bash "$(dirname -- "${BASH_SOURCE[0]}")/prepare.sh"
validate_checkout

image="$REDOX_CHECKOUT/build/$REDOX_ARCH/$REDOX_CONFIG/harddrive.img"
if [[ ! -s "$image" ]]; then
  # boot-latest.sh keeps the user's persistent downloaded guest disk here.
  # Link it into the pinned Redox checkout so upstream's mount/push targets
  # operate on that same image without making another multi-gigabyte copy.
  runtime_image="$ORUN_CACHE_DIR/redox-runtime/build/$REDOX_ARCH/$REDOX_CONFIG/harddrive.img"
  if [[ -s "$runtime_image" ]]; then
    mkdir -p "$(dirname "$image")"
    ln -s "$runtime_image" "$image"
    printf 'Using the existing boot-latest guest image: %s\n' "$runtime_image"
  fi
fi
[[ -s "$image" ]] || die "reusable Redox disk image is missing. Run scripts/redox/boot-latest.sh --download-only first, or place harddrive.img at $image"

if pgrep -af '[q]emu-system[^ ]*.*harddrive\.img' >/dev/null; then
  die "a QEMU process appears to be using a Redox harddrive image; shut down the guest before updating it"
fi

stamp="$(date -u +%Y%m%dT%H%M%SZ)"
evidence="$ORUN_EVIDENCE_DIR/$stamp"
mkdir -p "$evidence"
backup="$evidence/harddrive.before.img"
cp --reflink=auto --sparse=always -- "$image" "$backup"
before_sha="$(sha256sum "$backup" | awk '{print $1}')"
printf '%s  %s\n' "$before_sha" "$image" > "$evidence/image-before.sha256"

updated=false
rollback() {
  status=$?
  if [[ "$status" -ne 0 && "$updated" != true && -s "$backup" ]]; then
    printf 'Incremental image update failed; restoring the original disk image.\n' >&2
    cp --reflink=auto --sparse=always -- "$backup" "$image"
  fi
}
trap rollback EXIT

printf 'Updating existing Redox image in place.\n'
printf 'Redox source: %s\n' "$REDOX_REVISION"
printf 'Image: %s (%s bytes)\n' "$image" "$(stat -c %s "$image")"
printf 'Backup: %s\n' "$backup"

(
  cd "$REDOX_CHECKOUT"
  # rp.<recipe> rebuilds only the named cookbook package (and its declared
  # dependencies), then mounts the existing image and pushes that package.
  # PODMAN_BUILD=0 keeps the FUSE mount on the host; no full OS image target
  # (make all) is invoked.
  make "rp.orun-sftp-daemon" \
    "ARCH=$REDOX_ARCH" \
    "CONFIG_NAME=$REDOX_CONFIG" \
    PODMAN_BUILD=0 \
    ALLOW_FSTOOLS=1 \
    "PREFIX_BINARY=$REDOX_PREFIX_BINARY" \
    "PREFIX_USE_UPSTREAM_RUST_COMPILER=$REDOX_PREFIX_USE_UPSTREAM_RUST_COMPILER" \
    "REPO_BINARY=$REDOX_REPO_BINARY" \
    "USE_SELINUX=$REDOX_USE_SELINUX"
)

[[ -s "$image" ]] || die "make push removed or emptied the Redox disk image"
after_sha="$(sha256sum "$image" | awk '{print $1}')"
[[ "$after_sha" != "$before_sha" ]] || die "make push completed without changing the disk image"

printf 'Booting the updated image and checking the SFTP package.\n'
bash "$(dirname -- "${BASH_SOURCE[0]}")/verify-boot.sh"

updated=true
{
  printf 'redox_revision=%s\n' "$REDOX_REVISION"
  printf 'redox_arch=%s\n' "$REDOX_ARCH"
  printf 'redox_config=%s\n' "$REDOX_CONFIG"
  printf 'image_path=%s\n' "$image"
  printf 'image_size_bytes=%s\n' "$(stat -c %s "$image")"
  printf 'image_before_sha256=%s\n' "$before_sha"
  printf 'image_after_sha256=%s\n' "$after_sha"
  printf 'update_method=make rp.orun-sftp-daemon (targeted cookbook rebuild and image push)'
  printf 'kernel_rebuild=not_requested\n'
  printf 'guest_package_presence=passed\n'
  printf 'result=passed\n'
} > "$evidence/run.env"
rm -f "$backup"
trap - EXIT
printf 'Incremental Redox SFTP image update passed; evidence: %s\n' "$evidence"
