#!/usr/bin/env bash
set -euo pipefail

repo_root="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
manifest="${repo_root}/scripts/redox/sftp-cache-paths.txt"
: "${GITHUB_OUTPUT:?GITHUB_OUTPUT must be set by GitHub Actions}"
test -s "$manifest"

{
  printf 'paths<<ORUN_SFTP_CACHE_PATHS\n'
  cat "$manifest"
  printf 'ORUN_SFTP_CACHE_PATHS\n'
} >> "$GITHUB_OUTPUT"
