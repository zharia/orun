#!/usr/bin/env bash
# Stage the latest CI-built Redox SFTP package repository and serve it to a running guest.
set -Eeuo pipefail
source "$(dirname -- "${BASH_SOURCE[0]}")/common.sh"

PORT="${ORUN_SFTP_REPO_PORT:-8765}"
STATE_DIR="${XDG_STATE_HOME:-$HOME/.local/state}/orun-sftp-repo"
PID_FILE="$STATE_DIR/http.pid"
LOG_FILE="$STATE_DIR/http.log"
REPO_DIR="$ORUN_CACHE_DIR/redox-sftp-repo"
ARTIFACT_PREFIX="orun-sftp-package-repo-"

stop_server() {
  if [[ -s "$PID_FILE" ]]; then
    pid="$(cat "$PID_FILE")"
    if kill -0 "$pid" 2>/dev/null; then
      kill "$pid"
      for _ in $(seq 1 20); do kill -0 "$pid" 2>/dev/null || break; sleep 0.25; done
    fi
    rm -f "$PID_FILE"
  fi
  printf 'Stopped Ọ̀run SFTP package repository server.\n'
}

if [[ "${1:-}" == "--stop" ]]; then stop_server; exit 0; fi
[[ $# -eq 0 ]] || die "usage: $0 [--stop]"
need gh
need python3
need sha256sum
need find

if [[ -s "$PID_FILE" ]] && kill -0 "$(cat "$PID_FILE")" 2>/dev/null; then
  die "repository server is already running (PID $(cat "$PID_FILE")); use --stop first"
fi
mkdir -p "$STATE_DIR" "$ORUN_CACHE_DIR"
rm -rf "$REPO_DIR"
mkdir -p "$REPO_DIR"

workflow="ws10-redox-guest-integration.yml"
repo_full="$(git -C "$ORUN_ROOT" remote get-url origin | sed -E 's#^(git@github.com:|https://github.com/)([^/]+/[^/]+)(\.git)?$#\2#')"
[[ "$repo_full" =~ ^[A-Za-z0-9_.-]+/[A-Za-z0-9_.-]+$ ]] || die "could not determine GitHub repository from origin remote"
run_id="$(gh run list --repo "$repo_full" --workflow "$workflow" --branch workstream/ws-10-redox-sftp --status success --limit 20 --json databaseId --jq '.[0].databaseId')"
[[ -n "$run_id" && "$run_id" != null ]] || die "no successful package repository workflow run found"
artifact_name="${ARTIFACT_PREFIX}${run_id}"
work_dir="$(mktemp -d)"
trap 'rm -rf "$work_dir"' EXIT
gh run download "$run_id" --repo "$repo_full" --name "$artifact_name" --dir "$work_dir"

# Artifact is expected to contain the repository root directly.
if [[ -d "$work_dir/repo" ]]; then cp -a "$work_dir/repo/." "$REPO_DIR/"; else cp -a "$work_dir/." "$REPO_DIR/"; fi
[[ -s "$REPO_DIR/id_ed25519.pub.toml" ]] || die "artifact is missing repository signing public key"
[[ -s "$REPO_DIR/SHA256SUMS" ]] || die "artifact is missing its SHA-256 manifest"
(cd "$REPO_DIR" && sha256sum --check --strict SHA256SUMS)
arch_dir="$REPO_DIR/$REDOX_ARCH-unknown-redox"
[[ -s "$arch_dir/repo.toml" ]] || die "artifact is missing architecture repository index"
python3 - "$arch_dir" <<'PY'
import pathlib, sys, tomllib
root = pathlib.Path(sys.argv[1])
index = tomllib.loads((root / 'repo.toml').read_text())
packages = index.get('packages', {})
if not packages:
    raise SystemExit('repository index contains no packages')
missing = [str(root / f'{name}{suffix}') for name in packages for suffix in ('.toml', '.pkgar') if not (root / f'{name}{suffix}').is_file() or (root / f'{name}{suffix}').stat().st_size == 0]
if missing:
    raise SystemExit('incomplete repository:\n' + '\n'.join(missing))
print(f'Validated {len(packages)} indexed packages')
PY
(
  cd "$REPO_DIR"
  find . -type f -print0 | sort -z | xargs -0 sha256sum > SHA256SUMS
)
nohup python3 -m http.server "$PORT" --bind 0.0.0.0 --directory "$REPO_DIR" </dev/null >"$LOG_FILE" 2>&1 &
echo $! > "$PID_FILE"
sleep 1
kill -0 "$(cat "$PID_FILE")" || die "HTTP server failed to start; inspect $LOG_FILE"
printf '\nPackage repository staged from workflow run %s.\n' "$run_id"
printf 'HTTP endpoint for the Redox guest: http://10.0.2.2:%s\n' "$PORT"
printf '\nRun these commands inside the already-booted Redox guest:\n'
printf 'mkdir -p /etc/pkg.d\n'
printf "printf 'http://10.0.2.2:%s\\n' > /etc/pkg.d/50_orun\n" "$PORT"
printf 'pkg test\n'
printf 'pkg info orun-sftp-daemon\n'
printf 'pkg install orun-sftp-daemon\n'
printf '\nStop the host server with: bash scripts/redox/update-sftp-image.sh --stop\n'
printf 'Server log: %s\n' "$LOG_FILE"
