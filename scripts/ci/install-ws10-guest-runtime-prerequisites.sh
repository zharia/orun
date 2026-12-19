#!/usr/bin/env bash
# Minimal dependencies for booting and exercising an existing Redox guest image.
set -euo pipefail
missing=()
require_command() {
  local command_name="$1" package_name="$2"
  command -v "$command_name" >/dev/null 2>&1 || missing+=("$package_name")
}
require_command qemu-system-x86_64 qemu-system-x86
require_command sshd openssh-server
require_command ssh-keygen openssh-client
require_command tcpdump tcpdump
require_command curl curl
require_command jq jq
python3 -c 'import pexpect' 2>/dev/null || missing+=(python3-pexpect)
if [[ ! -f /usr/share/OVMF/OVMF.fd && ! -f /usr/share/ovmf/OVMF.fd && ! -f /usr/share/OVMF/OVMF_CODE.fd && ! -f /usr/share/ovmf/OVMF_CODE.fd && ! -f /usr/share/qemu/edk2-x86_64-code.fd ]]; then
  missing+=(ovmf)
fi
if (("${#missing[@]}" > 0)); then
  mapfile -t missing < <(printf '%s\n' "${missing[@]}" | sort -u)
  sudo apt-get -o Acquire::Retries=3 -o Acquire::http::Timeout=30 -o Acquire::https::Timeout=30 update
  sudo env DEBIAN_FRONTEND=noninteractive apt-get install --yes --no-install-recommends "${missing[@]}"
fi
for command_name in qemu-system-x86_64 sshd ssh-keygen tcpdump curl jq; do
  command -v "$command_name" >/dev/null 2>&1 || { echo "Missing guest runtime prerequisite: $command_name" >&2; exit 1; }
done
python3 -c 'import pexpect'
