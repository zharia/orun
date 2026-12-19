#!/usr/bin/env bash
set -euo pipefail

evidence_dir="\${1:?usage: capture-container-provenance.sh EVIDENCE_DIR REDOX_CHECKOUT}"
redox_checkout="\${2:?usage: capture-container-provenance.sh EVIDENCE_DIR REDOX_CHECKOUT}"
out="$evidence_dir/container-provenance"
mkdir -p "$out"

printf 'captured_at_utc=%s\n' "$(date -u +%Y-%m-%dT%H:%M:%SZ)" > "$out/capture-status.txt"
if ! command -v podman >/dev/null 2>&1 || ! podman image exists redox-base; then
  printf 'status=redox-base image unavailable\n' >> "$out/capture-status.txt"
  exit 0
fi

podman image inspect --format 'image_id={{.Id}}
digest={{.Digest}}
repo_digests={{.RepoDigests}}
created={{.Created}}
os={{.Os}}
architecture={{.Architecture}}
rootfs_layers={{.RootFS.Layers}}' redox-base > "$out/image.txt" 2> "$out/image-inspect.stderr" || true

containerfile="$redox_checkout/podman/redox-base-containerfile"
if [[ -f "$containerfile" ]]; then
  sha256sum "$containerfile" > "$out/containerfile.sha256"
  grep -E '^[[:space:]]*FROM[[:space:]]' "$containerfile" > "$out/base-image-references.txt" || true
  base_ref="$(awk 'toupper($1) == "FROM" { ref=$2 } END { print ref }' "$containerfile")"
  if [[ -n "$base_ref" ]]; then
    if podman image exists "$base_ref"; then
      podman image inspect --format 'image_id={{.Id}}
digest={{.Digest}}
repo_digests={{.RepoDigests}}
created={{.Created}}
os={{.Os}}
architecture={{.Architecture}}
rootfs_layers={{.RootFS.Layers}}' "$base_ref" > "$out/base-image.txt" 2> "$out/base-image-inspect.stderr" || true
    else
      printf 'base_image_not_present_in_local_store=%s\n' "$base_ref" > "$out/base-image.txt"
    fi
  fi
fi

# Run without network and collect only non-secret package/source metadata.
podman run --rm --network=none --entrypoint /bin/sh redox-base -c '
  set +e
  cat /etc/os-release
  printf "\n--- APT sources ---\n"
  find /etc/apt -maxdepth 2 -type f \( -name "*.list" -o -name "*.sources" \) -print -exec cat {} \; 2>/dev/null
  printf "\n--- Installed package manifest ---\n"
  dpkg-query -W -f="\${binary:Package}\t\${Version}\n" 2>/dev/null | sort
  printf "\n--- Toolchain versions ---\n"
  for tool in rustc cargo gcc clang llvm-config cmake make python3 pkg-config nasm qemu-system-x86_64; do
    if command -v "$tool" >/dev/null 2>&1; then
      "$tool" --version 2>&1 | head -n 1
    fi
  done
' > "$out/container-manifest.txt" 2> "$out/container-manifest.stderr" || {
  printf 'status=container manifest capture failed; inspect stderr\n' >> "$out/capture-status.txt"
  exit 0
}

# Redact any accidental credentials embedded in package-source URLs.
sed -E -i 's#(https?://)[^/@[:space:]]+:[^/@[:space:]]+@#\1[REDACTED]@#g' "$out/container-manifest.txt"
printf 'status=manifest captured\n' >> "$out/capture-status.txt"
