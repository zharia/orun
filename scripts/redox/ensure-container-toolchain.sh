#!/usr/bin/env bash
set -euo pipefail

# Keep upstream rustinstall outputs in the cached /root bind mount.

checkout="${1:-.cache/redox}"
home="$checkout/build/podman"
[[ -d "$checkout/.git" ]] || { echo "Redox checkout is absent: $checkout" >&2; exit 1; }
mkdir -p "$home"

tools=(rustup rustc sccache just cbindgen)
complete=true
for tool in "${tools[@]}"; do
  if [[ ! -x "$home/.cargo/bin/$tool" ]]; then
    complete=false
    break
  fi
done

if [[ "$complete" == true ]]; then
  echo "Redox container toolchain cache is complete; reusing it."
else
  echo "Bootstrapping missing Redox container tools into persistent $home."
  podman run --rm \
    --workdir /mnt/redox \
    --volume "$checkout:/mnt/redox" \
    --volume "$home:/root" \
    --env PATH=/root/.cargo/bin:/usr/local/sbin:/usr/local/bin:/usr/sbin:/usr/bin:/sbin:/bin \
    redox-base bash -e podman/rustinstall.sh
fi

for tool in "${tools[@]}"; do
  [[ -x "$home/.cargo/bin/$tool" ]] || {
    echo "Redox container toolchain is incomplete: missing $tool" >&2
    exit 1
  }
done
"$home/.cargo/bin/rustc" --version
"$home/.cargo/bin/sccache" --version
