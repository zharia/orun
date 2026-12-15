#!/usr/bin/env bash
set -euo pipefail
root="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/../.." && pwd)"
cd "$root"

while IFS= read -r -d '' file; do
  bash -n "$file"
done < <(find scripts -type f -name '*.sh' -print0)

source config/redox.env
[[ "$REDOX_REVISION" =~ ^[0-9a-f]{40}$ ]]
[[ "$REDOX_ARCH" == x86_64 ]]
[[ "$REDOX_CONFIG" == desktop ]]

# Regression guards: the pinned preparation path must not drift back to a
# moving upstream branch or destructive clean/pull operations.
grep -q 'PODMAN_BUILD=1' scripts/redox/build.sh
grep -q 'PREFIX_BINARY=$REDOX_PREFIX_BINARY' scripts/redox/build.sh
grep -q 'REDOX_PREFIX_BINARY=0' config/redox.env
grep -q 'REDOX_PREFIX_USE_UPSTREAM_RUST_COMPILER=1' config/redox.env
grep -q '^REDOX_REPO_BINARY=0
grep -q 'gpu=no' scripts/redox/run.sh
grep -q 'checkout --detach "$REDOX_REVISION"' scripts/redox/prepare.sh
grep -q 'Rootless' scripts/redox/prepare.sh
grep -q 'script -qefc' scripts/redox/run.sh

# The expensive image build is an explicit, manual workflow, not a per-commit
# job. Keep the workflow coupled to the repository's pinned build entrypoint.
grep -q '^  workflow_dispatch:' .github/workflows/build-redox.yml
grep -q 'bash scripts/redox/build.sh' .github/workflows/build-redox.yml
grep -q 'Source revision' .github/workflows/build-redox.yml
grep -q 'upload-artifact@v4' .github/workflows/build-redox.yml
grep -q 'redox-x86_64-desktop-' .github/workflows/build-redox.yml

if grep -REn 'make (pull|clean|distclean)|podman_bootstrap\.sh|git pull' scripts/redox; then
  echo "Unsafe or non-pinned upstream operation found in Redox automation." >&2
  exit 1
fi

printf 'Basic script, source-pin and non-destructive automation checks passed.\n'
 config/redox.env
grep -q 'REPO_BINARY=$REDOX_REPO_BINARY' scripts/redox/build.sh
grep -q 'gpu=no' scripts/redox/run.sh
grep -q 'checkout --detach "$REDOX_REVISION"' scripts/redox/prepare.sh
grep -q 'Rootless' scripts/redox/prepare.sh
grep -q 'script -qefc' scripts/redox/run.sh

# The expensive image build is an explicit, manual workflow, not a per-commit
# job. Keep the workflow coupled to the repository's pinned build entrypoint.
grep -q '^  workflow_dispatch:' .github/workflows/build-redox.yml
grep -q 'bash scripts/redox/build.sh' .github/workflows/build-redox.yml
grep -q 'Source revision' .github/workflows/build-redox.yml
grep -q 'upload-artifact@v4' .github/workflows/build-redox.yml
grep -q 'redox-x86_64-desktop-' .github/workflows/build-redox.yml

if grep -REn 'make (pull|clean|distclean)|podman_bootstrap\.sh|git pull' scripts/redox; then
  echo "Unsafe or non-pinned upstream operation found in Redox automation." >&2
  exit 1
fi

printf 'Basic script, source-pin and non-destructive automation checks passed.\n'
