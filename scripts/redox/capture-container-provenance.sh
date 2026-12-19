#!/usr/bin/env bash
set -euo pipefail

evidence_dir="${1:?usage: capture-container-provenance.sh EVIDENCE_DIR REDOX_CHECKOUT}"
redox_checkout="${2:?usage: capture-container-provenance.sh EVIDENCE_DIR REDOX_CHECKOUT}"
out="$evidence_dir/container-provenance"
mkdir -p "$out"

# The collector is best-effort and must always leave an explicit status file.
# Root-owned files created inside Podman can make Git reject nested checkouts as
# dubious; safe.directory is scoped to each exact checkout and used read-only.
status_file="$out/capture-status.txt"
printf 'captured_at_utc=%s\nstatus=started\n' "$(date -u +%Y-%m-%dT%H:%M:%SZ)" > "$status_file"
record_status() {
  printf 'status=%s\n' "$*" >> "$status_file"
}
redact_urls() {
  sed -E 's#(https?://)[^/@[:space:]]+@#\1[REDACTED]@#g'
}
git_read() {
  local repo="$1"
  shift
  git -c "safe.directory=$repo" -C "$repo" "$@"
}

{
  printf 'remote=%s\n' "$(git_read "$redox_checkout" remote get-url origin 2>/dev/null | redact_urls || echo unknown)"
  printf 'revision=%s\n' "$(git_read "$redox_checkout" rev-parse HEAD 2>/dev/null || echo unknown)"
  if git_read "$redox_checkout" status --porcelain > "$out/root-dirty-status.tmp" 2>/dev/null; then
    printf 'dirty_entries=%s\n' "$(wc -l < "$out/root-dirty-status.tmp" | tr -d ' ')"
  else
    printf 'dirty_entries=unknown\n'
  fi
} > "$out/source-revision.txt"
rm -f "$out/root-dirty-status.tmp"

git_read "$redox_checkout" submodule status --recursive > "$out/git-submodules.txt" 2>&1 || {
  : > "$out/git-submodules.txt"
  record_status "submodule status unavailable"
}

: > "$out/nested-checkouts.tsv"
while IFS= read -r -d '' git_marker; do
  repo_dir="$(dirname "$git_marker")"
  remote="$(git_read "$repo_dir" remote get-url origin 2>/dev/null | redact_urls || echo unknown)"
  revision="$(git_read "$repo_dir" rev-parse HEAD 2>/dev/null || echo unknown)"
  if git_read "$repo_dir" status --porcelain > "$out/nested-dirty-status.tmp" 2>/dev/null; then
    dirty="$(wc -l < "$out/nested-dirty-status.tmp" | tr -d ' ')"
  else
    dirty=unknown
  fi
  printf '%s\t%s\t%s\t%s\n' "$repo_dir" "$remote" "$revision" "$dirty" >> "$out/nested-checkouts.tsv"
done < <(find "$redox_checkout" \( -type d -name .git -prune -print0 \) -o \( -type f -name .git -print0 \))
rm -f "$out/nested-dirty-status.tmp"
sort -o "$out/nested-checkouts.tsv" "$out/nested-checkouts.tsv"

if ! find "$redox_checkout" -type f \( -name recipe.toml -o -name Cargo.lock \) -print0 |
  sort -z | xargs -0 -r sha256sum > "$out/recipe-and-lockfile-sha256.txt"; then
  record_status "recipe and lockfile hash capture failed"
  : > "$out/recipe-and-lockfile-sha256.txt"
fi

if ! command -v podman >/dev/null 2>&1 || ! podman image exists redox-base; then
  record_status "redox-base image unavailable; source-only provenance captured"
  exit 0
fi

if ! podman image inspect --format 'image_id={{.Id}}
digest={{.Digest}}
repo_digests={{.RepoDigests}}
created={{.Created}}
os={{.Os}}
architecture={{.Architecture}}
rootfs_layers={{.RootFS.Layers}}' redox-base > "$out/image.txt" 2> "$out/image-inspect.stderr"; then
  record_status "redox-base image inspection failed"
fi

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
rootfs_layers={{.RootFS.Layers}}' "$base_ref" > "$out/base-image.txt" 2> "$out/base-image-inspect.stderr" || record_status "parent image inspection failed"
    else
      printf 'base_image_not_present_in_local_store=%s\n' "$base_ref" > "$out/base-image.txt"
    fi
  fi
fi

# Run without network and collect only non-secret package/source metadata.
if podman run --rm --network=none --entrypoint /bin/sh redox-base -c '
  set -eu
  cat /etc/os-release
  printf "\n--- APT sources ---\n"
  find /etc/apt -maxdepth 2 -type f \( -name "*.list" -o -name "*.sources" \) -print -exec cat {} \; 2>/dev/null
  printf "\n--- Installed package manifest ---\n"
  dpkg-query -W -f="\${binary:Package}\t\${Version}\n" > /tmp/orun-dpkg-manifest.txt
  test -s /tmp/orun-dpkg-manifest.txt
  sort /tmp/orun-dpkg-manifest.txt
  printf "\n--- Toolchain versions ---\n"
  for tool in rustc cargo gcc clang llvm-config cmake make python3 pkg-config nasm qemu-system-x86_64; do
    if command -v "$tool" >/dev/null 2>&1; then
      "$tool" --version 2>&1 | head -n 1 || true
    fi
  done
' > "$out/container-manifest.txt" 2> "$out/container-manifest.stderr"; then
  sed -E -i 's#(https?://)[^/@[:space:]]+:[^/@[:space:]]+@#\1[REDACTED]@#g' "$out/container-manifest.txt"
  record_status "container image, package manifest and toolchain manifest captured"
else
  record_status "container manifest capture failed; inspect container-manifest.stderr"
  : > "$out/container-manifest.txt"
fi
