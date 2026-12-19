#!/usr/bin/env bash
set -euo pipefail

missing=()
require_command() {
  local command_name="$1" package_name="$2"
  command -v "$command_name" >/dev/null 2>&1 || missing+=("$package_name")
}

require_command cargo cargo
require_command rustc rustc
require_command pkg-config pkg-config
require_command podman podman
require_command make make
require_command git git
require_command qemu-system-x86_64 qemu-system-x86
require_command sshd openssh-server
require_command jq jq
require_command curl curl
require_command tcpdump tcpdump
require_command fusermount3 fuse3
require_command fuse-overlayfs fuse-overlayfs
require_command slirp4netns slirp4netns

pkg-config --exists fuse3 2>/dev/null || missing+=(libfuse3-dev)
python3 -c 'import pexpect' 2>/dev/null || missing+=(python3-pexpect)
if [[ ! -d /usr/share/OVMF && ! -d /usr/share/ovmf ]]; then
  missing+=(ovmf)
fi

if (("${#missing[@]}" > 0)); then
  mapfile -t missing < <(printf '%s\\n' "${missing[@]}" | sort -u)
  printf 'Installing missing guest prerequisites: %s\\n' "${missing[*]}"
  timeout 8m sudo apt-get -o Acquire::Retries=3 -o Acquire::http::Timeout=30 -o Acquire::https::Timeout=30 update
  timeout 20m sudo env DEBIAN_FRONTEND=noninteractive apt-get install --yes --no-install-recommends "${missing[@]}"
else
  echo 'All guest prerequisites are already available; no APT operation required.'
fi

for command_name in cargo rustc pkg-config podman make git qemu-system-x86_64 sshd jq curl tcpdump fusermount3 fuse-overlayfs slirp4netns; do
  command -v "$command_name" >/dev/null 2>&1 || {
    echo "Required guest prerequisite remains unavailable: $command_name" >&2
    exit 1
  }
done
pkg-config --exists fuse3
python3 -c 'import pexpect'
[[ -d /usr/share/OVMF || -d /usr/share/ovmf ]]
