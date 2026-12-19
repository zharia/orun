#!/usr/bin/env bash
set -euo pipefail

evidence_dir="${1:?usage: capture-container-provenance.sh EVIDENCE_DIR REDOX_CHECKOUT}"
redox_checkout="${2:?usage: capture-container-provenance.sh EVIDENCE_DIR REDOX_CHECKOUT}"
out="$evidence_dir/container-provenance"
mkdir -p "$out"

# Repository remotes and package-source URLs may contain embedded credentials.
redact_urls() {
  sed -E 's#(https?://)[^/@[:space:]]+@#\1[REDACTED]@#g'
}

# Record the pinned source tree, nested Git checkouts and recipe/lockfile hashes
# before attempting container inspection; this evidence is useful even on failure.
{
  printf 'remote=%s\n' "$(git -C "$redox_checkout" remote get-url origin 2>/dev/null | redact_urls || echo unknown)"
  printf 'revision=%s\n' "$(git -C "$redox_checkout" rev-parse HEAD 2>/dev/null || echo unknown)"
  printf 'dirty_entries=%s\n' "$(git -C "$redox_checkout" status --porcelain 2>/dev/null | wc -l | tr -d ' ')"
} > "$out/source-revision.txt"
git -C "$redox_checkout" submodule status --recursive > "$out/git-submodules.txt" 2>&1 || true
find "$redox_checkout" \( -type d -name .git -prune -print0 \) -o \( -type f -name .git -print0 \) |
  while IFS= read -r -d '' git_marker; do
    repo_dir="$(dirname "$git_marker")"
    remote="$(git -C "$repo_dir" remote get-url origin 2>/dev/null | redact_urls || echo unknown)"
    revision="$(git -C "$repo_dir" rev-parse HEAD 2>/dev/null || echo unknown)"
    dirty="$(git -C "$repo_dir" status --porcelain 2>/dev/null | wc -l | tr -d ' ')"
    printf '%s\t%s\t%s\t%s\n' "$repo_dir" "$remote" "$revision" "$dirty"
  done | sort > "$out/nested-checkouts.tsv"
find "$redox_checkout" -type f \( -name recipe.toml -o -name Cargo.lock \) -print0 |
  sort -z | xargs -0 -r sha256sum > "$out/recipe-and-lockfile-sha256.txt"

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
  dpkg-query -W -f="\${binary:Package}\t\${Version}\n" > /tmp/orun-dpkg-manifest.txt 2>/dev/null || exit 17
  test -s /tmp/orun-dpkg-manifest.txt || exit 18
  sort /tmp/orun-dpkg-manifest.txt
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
