#!/usr/bin/env bash
# Run the ignored live libssh2/OpenSSH integration tests against a prepared server.
set -euo pipefail
required=(ORUN_SFTP_TEST_HOST ORUN_SFTP_TEST_PORT ORUN_SFTP_TEST_USERNAME ORUN_SFTP_TEST_PASSWORD ORUN_SFTP_TEST_HOST_KEY ORUN_SFTP_TEST_WRONG_HOST_KEY)
for name in "${required[@]}"; do
  [[ -n "${!name:-}" ]] || { echo "missing required environment variable: $name" >&2; exit 2; }
done
export ORUN_SFTP_DEBUG=1
cargo test --locked --manifest-path crates/orun-sftp-libssh2/Cargo.toml --test openssh -- --ignored --nocapture
