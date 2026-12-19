#!/usr/bin/env bash
# Start the isolated host-side OpenSSH fixture used by WS-10 transport acceptance.
set -euo pipefail
for command_name in sshd ssh-keygen chpasswd timeout; do
  command -v "$command_name" >/dev/null 2>&1 || { echo "Missing WS-10 host fixture prerequisite: $command_name" >&2; exit 2; }
done
id runner >/dev/null 2>&1 || { echo "The GitHub Actions runner account is required for the chroot fixture." >&2; exit 2; }
sudo mkdir -p /var/lib/orun-sftp-root/home/runner /var/lib/orun-sftp-root/outside /run/sshd
sudo chown root:root /var/lib/orun-sftp-root /var/lib/orun-sftp-root/home /var/lib/orun-sftp-root/outside
sudo chmod 755 /var/lib/orun-sftp-root /var/lib/orun-sftp-root/home /var/lib/orun-sftp-root/outside
sudo chown runner:runner /var/lib/orun-sftp-root/home/runner
sudo chmod 755 /var/lib/orun-sftp-root/home/runner
printf 'ORUN_FROM_HOST\n' | sudo tee /var/lib/orun-sftp-root/home/runner/from-host.txt >/dev/null
sudo chown runner:runner /var/lib/orun-sftp-root/home/runner/from-host.txt
sudo chmod 644 /var/lib/orun-sftp-root/home/runner/from-host.txt
printf 'OUTSIDE_REMOTE_ROOT\n' | sudo tee /var/lib/orun-sftp-root/outside/secret.txt >/dev/null
sudo chmod 644 /var/lib/orun-sftp-root/outside/secret.txt
sudo ln -sfn /outside/secret.txt /var/lib/orun-sftp-root/home/runner/outside-link
sudo ln -sfn /home/runner/does-not-exist /var/lib/orun-sftp-root/home/runner/dangling-link
sudo ssh-keygen -q -t ed25519 -N "" -f /tmp/orun-ws10-host-key
sudo ssh-keygen -q -t ed25519 -N "" -f /tmp/orun-ws10-wrong-host-key
echo "runner:ws10-integration-password" | sudo chpasswd
cat > /tmp/orun-ws10-sshd_config <<'EOF'
Port 2222
LogLevel DEBUG3
HostKey /tmp/orun-ws10-host-key
PidFile /run/sshd-orun-ws10.pid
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
sudo /usr/sbin/sshd -t -f /tmp/orun-ws10-sshd_config
sudo /usr/sbin/sshd -f /tmp/orun-ws10-sshd_config -E /tmp/orun-ws10-sshd.log
ready=false
for attempt in $(seq 1 30); do
  if timeout 1 bash -c '</dev/tcp/127.0.0.1/2222' 2>/dev/null; then ready=true; break; fi
  sleep 1
done
[[ "$ready" == true ]] || { sudo tail -100 /tmp/orun-ws10-sshd.log >&2 || true; echo "WS-10 OpenSSH fixture failed to listen on port 2222." >&2; exit 1; }
{
  echo "ORUN_SFTP_TEST_HOST_KEY=$(sudo cat /tmp/orun-ws10-host-key.pub)"
  echo "ORUN_SFTP_TEST_WRONG_HOST_KEY=$(sudo cat /tmp/orun-ws10-wrong-host-key.pub)"
  echo "ORUN_SFTP_TEST_PASSWORD=ws10-integration-password"
} >> "${GITHUB_ENV:?GITHUB_ENV must be provided by the workflow}"
echo "WS-10 chrooted OpenSSH fixture ready on 127.0.0.1:2222"
