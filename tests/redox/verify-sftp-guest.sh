#!/usr/bin/env bash
set -euo pipefail
source "$(dirname -- "${BASH_SOURCE[0]}")/../../config/redox.env"
export REDOX_REVISION REDOX_SOURCE_URL

: "${BUILD_RUN_ID:?BUILD_RUN_ID must identify a successful Build Redox run}"
: "${GITHUB_TOKEN:?GITHUB_TOKEN is required to download the image artifact}"

tmp_root="${RUNNER_TEMP:-/tmp}/orun-ws10-sftp-guest"
rm -rf "$tmp_root"
mkdir -p "$tmp_root"
checkout="$tmp_root/redox"
image_dir="$tmp_root/image"
evidence="$tmp_root/evidence"
mkdir -p "$image_dir" "$evidence" .orun/evidence
copy_evidence() {
  if [[ -d "$evidence" ]]; then
    cp -a "$evidence/." .orun/evidence/ 2>/dev/null || true
  fi
  if [[ -f /tmp/orun-ws10-guest-sshd.log ]]; then
    sudo cp /tmp/orun-ws10-guest-sshd.log .orun/evidence/sshd.log 2>/dev/null || true
  fi
}
trap copy_evidence EXIT

git clone --filter=blob:none --no-checkout "$REDOX_SOURCE_URL" "$checkout"
git -C "$checkout" fetch --no-tags --depth 1 origin "$REDOX_REVISION"
git -C "$checkout" checkout --detach "$REDOX_REVISION"
for patch_file in "$PWD"/patches/redox/*.patch; do
  git -C "$checkout" apply --check "$patch_file"
  git -C "$checkout" apply "$patch_file"
done

gh run download "$BUILD_RUN_ID" \
  --repo "${GITHUB_REPOSITORY}" \
  --name "redox-x86_64-desktop-$BUILD_RUN_ID" \
  --dir "$image_dir"
image="$image_dir/harddrive.img"
if [[ ! -s "$image" ]]; then
  image="$(find "$image_dir" -type f -name harddrive.img -print -quit)"
fi
[[ -n "$image" && -s "$image" ]] || { echo "Downloaded Redox image is missing" >&2; exit 1; }

sudo apt-get update
sudo apt-get install -y openssh-server qemu-system-x86 ovmf python3-pexpect
sudo mkdir -p /var/lib/orun-sftp-root/home/runner /var/lib/orun-sftp-root/outside /run/sshd
sudo chown root:root /var/lib/orun-sftp-root /var/lib/orun-sftp-root/home /var/lib/orun-sftp-root/outside
sudo chmod 755 /var/lib/orun-sftp-root /var/lib/orun-sftp-root/home /var/lib/orun-sftp-root/outside
sudo chown runner:runner /var/lib/orun-sftp-root/home/runner
sudo chmod 755 /var/lib/orun-sftp-root/home/runner
printf 'ORUN_FROM_HOST\n' | sudo tee /var/lib/orun-sftp-root/home/runner/from-host.txt >/dev/null
sudo touch /var/lib/orun-sftp-root/outside/secret.txt
sudo ln -s /outside/secret.txt /var/lib/orun-sftp-root/home/runner/outside-link
sudo ssh-keygen -q -t ed25519 -N "" -f /tmp/orun-ws10-guest-host-key
echo "runner:ws10-integration-password" | sudo chpasswd
cat > /tmp/orun-ws10-guest-sshd.conf <<'EOF'
Port 2222
ListenAddress 0.0.0.0
HostKey /tmp/orun-ws10-guest-host-key
PidFile /run/sshd-orun-ws10-guest.pid
PasswordAuthentication yes
PubkeyAuthentication no
KbdInteractiveAuthentication no
UsePAM no
PermitRootLogin no
AllowUsers runner
StrictModes yes
Subsystem sftp internal-sftp
Match User runner
    ChrootDirectory /var/lib/orun-sftp-root
    ForceCommand internal-sftp
    AllowTcpForwarding no
    X11Forwarding no
    PermitTunnel no
    AllowAgentForwarding no
EOF
sudo /usr/sbin/sshd -t -f /tmp/orun-ws10-guest-sshd.conf
sudo /usr/sbin/sshd -f /tmp/orun-ws10-guest-sshd.conf -E /tmp/orun-ws10-guest-sshd.log
for attempt in {1..30}; do
  if timeout 1 bash -c ':</dev/tcp/127.0.0.1/2222' 2>/dev/null; then
    break
  fi
  sleep 1
done
timeout 1 bash -c ':</dev/tcp/127.0.0.1/2222'

export ORUN_SFTP_TEST_HOST_KEY="$(sudo cat /tmp/orun-ws10-guest-host-key.pub)"
export ORUN_SFTP_TEST_PASSWORD="ws10-integration-password"
export BUILD_RUN_ID
python3 tests/redox/verify-sftp-guest.py \
  --checkout "$checkout" \
  --image "$image" \
  --evidence "$evidence"

test "$(cat /var/lib/orun-sftp-root/home/runner/rename-absolute-target.txt)" = "ORUN_RENAME_ABSOLUTE"
test "$(cat /var/lib/orun-sftp-root/home/runner/rename-relative-target.txt)" = "ORUN_RENAME_RELATIVE"
test ! -e /var/lib/orun-sftp-root/home/runner/rename-absolute-source.txt
test ! -e /var/lib/orun-sftp-root/home/runner/rename-relative-source.txt
test ! -e /var/lib/orun-sftp-root/home/runner/delete-me.txt
mkdir -p .orun/evidence
cp -a "$evidence/." .orun/evidence/
