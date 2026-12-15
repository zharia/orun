#!/usr/bin/env bash
set -euo pipefail
root="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/../.." && pwd)"
cd "$root"

case "${1:---ci}" in
  --ci)
    bash -n scripts/redox/common.sh scripts/redox/prepare.sh scripts/redox/build.sh \
      scripts/redox/preflight.sh scripts/redox/run.sh
    source config/redox.env
    [[ "$REDOX_REVISION" =~ ^[0-9a-f]{40}$ ]]
    {
      echo '### Redox/QEMU Integration'
      echo 'Automation contract checks passed.'
      echo 'A guest build/boot was **not** executed in hosted CI: it requires a long, host-specific rootless Podman build and interactive QEMU console.'
      echo 'Run `bash scripts/redox/build.sh` and `bash scripts/redox/run.sh` on a supported Linux host; record the resulting evidence bundle.'
    } >> "${GITHUB_STEP_SUMMARY:-/dev/null}"
    echo '::notice::Guest build/boot not executed; this job validates the automation contract only.'
    ;;
  preflight)
    exec bash scripts/redox/preflight.sh
    ;;
  build)
    exec bash scripts/redox/build.sh
    ;;
  run)
    exec bash scripts/redox/run.sh
    ;;
  *)
    echo "usage: $0 [--ci|preflight|build|run]" >&2
    exit 2
    ;;
esac
