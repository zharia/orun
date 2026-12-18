#!/usr/bin/env bash
set -euo pipefail
root="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/../.." && pwd)"
cd "$root"

case "${1:---ci}" in
  --ci)
    bash -n scripts/redox/common.sh scripts/redox/prepare.sh scripts/redox/build.sh \
      scripts/redox/preflight.sh scripts/redox/run.sh scripts/redox/verify-boot.sh scripts/redox/boot-latest.sh
    python3 -m py_compile scripts/redox/verify-boot.py
    # The local artifact launcher must remain independent of the Redox source/build tree.
    ! grep -Eq '(^|[[:space:]])(git|make)([[:space:]]|$)' scripts/redox/boot-latest.sh
    grep -q 'exec qemu-system-x86_64' scripts/redox/boot-latest.sh
    grep -Fq 'if [[ "$download_only" == true ]]' scripts/redox/boot-latest.sh
    source config/redox.env
    [[ "$REDOX_REVISION" =~ ^[0-9a-f]{40}$ ]]
    grep -q 'Check out Ọ̀run verification harness' .github/workflows/redox-boot-verification.yml
    grep -q 'No successful, unexpired Redox image matches the current source configuration and pinned kernel revision' .github/workflows/redox-boot-verification.yml
grep -q 'Resolve and validate a kernel-compatible image build' .github/workflows/redox-boot-verification.yml
grep -q 'Skipping incompatible build' .github/workflows/redox-boot-verification.yml
grep -q 'No successful, unexpired Redox image matches the current source configuration and pinned kernel revision' .github/workflows/redox-boot-verification.yml
    grep -q 'actions/download-artifact@v4' .github/workflows/redox-boot-verification.yml
    {
      echo '### Redox/QEMU Integration'
      echo 'Shell syntax, Python compilation, artifact-only launcher contract, pinned-source and boot-workflow provenance checks passed.'
      echo 'A guest boot was **not** executed by this contract job; the separate Redox Boot Verification workflow performs the QEMU console and restart-persistence test.'
    } >> "${GITHUB_STEP_SUMMARY:-/dev/null}"
    echo '::notice::Guest boot is exercised by the separate Redox Boot Verification workflow, not this contract job.'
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
