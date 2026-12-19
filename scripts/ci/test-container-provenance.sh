#!/usr/bin/env bash
set -euo pipefail

root="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/../.." && pwd)"
tmp="$(mktemp -d)"
trap 'rm -rf "$tmp"' EXIT
checkout="$tmp/redox"
evidence="$tmp/evidence"
mkdir -p "$checkout/podman" "$checkout/recipes/core/demo/source" "$tmp/bin" "$evidence"
git -C "$checkout" init -q
git -C "$checkout" config user.name "Provenance Test"
git -C "$checkout" config user.email "provenance@example.invalid"
printf 'FROM debian:bookworm\n' > "$checkout/podman/redox-base-containerfile"
printf '[package]\nname = "demo"\n' > "$checkout/recipes/core/demo/recipe.toml"
printf '# lock\n' > "$checkout/recipes/core/demo/Cargo.lock"
git -C "$checkout" add .
git -C "$checkout" commit -qm "fixture"

nested="$checkout/recipes/core/demo/source"
git -C "$nested" init -q
git -C "$nested" config user.name "Provenance Test"
git -C "$nested" config user.email "provenance@example.invalid"
git -C "$nested" remote add origin "https://user:secret@example.invalid/demo.git"
printf 'source\n' > "$nested/source.txt"
git -C "$nested" add source.txt
git -C "$nested" commit -qm "nested fixture"

cat > "$tmp/bin/podman" <<'PODMAN'
#!/usr/bin/env bash
set -euo pipefail
case "$1 $2" in
  "image exists")
    [[ "${3:-}" == redox-base ]]
    ;;
  "image inspect")
    printf 'image_id=sha256:fixture\nrootfs_layers=[sha256:layer]\n'
    ;;
  "run --rm")
    cat <<'MANIFEST'
PRETTY_NAME=Debian GNU/Linux 12 (bookworm)

--- APT sources ---
deb http://snapshot.example.invalid/debian bookworm main

--- Installed package manifest ---
demo-package	1.2.3
libfixture	4.5.6

--- Toolchain versions ---
rustc 1.80.0
cargo 1.80.0
MANIFEST
    ;;
  *)
    echo "unexpected podman invocation: $*" >&2
    exit 2
    ;;
esac
PODMAN
chmod +x "$tmp/bin/podman"

PATH="$tmp/bin:$PATH" bash "$root/scripts/redox/capture-container-provenance.sh" "$evidence" "$checkout"
out="$evidence/container-provenance"
test -s "$out/capture-status.txt"
grep -Fq 'container image, package manifest and toolchain manifest captured' "$out/capture-status.txt"
grep -Fq 'image_id=sha256:fixture' "$out/image.txt"
grep -Fq $'demo-package\t1.2.3' "$out/container-manifest.txt"
grep -Fq 'rustc 1.80.0' "$out/container-manifest.txt"
test -s "$out/recipe-and-lockfile-sha256.txt"
grep -Fq '[REDACTED]@example.invalid/demo.git' "$out/nested-checkouts.tsv"
! grep -Fq 'user:secret@' "$out/nested-checkouts.tsv"
printf 'Container provenance collector fixture passed.\n'
