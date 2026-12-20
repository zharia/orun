#!/usr/bin/env bash
set -euo pipefail
trap 'status=$?; echo "basic CI failed at line $LINENO: $BASH_COMMAND (exit $status)" >&2' ERR
root="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/../.." && pwd)"
cd "$root"

while IFS= read -r -d '' file; do
  bash -n "$file"
done < <(find scripts -type f -name '*.sh' -print0)

python3 -m py_compile scripts/redox/verify-boot.py scripts/redox/patch-orbutils-recipe.py tests/redox/verify-sftp-guest.py
python3 - <<'PY'
import ast
from pathlib import Path
import re

source = Path("scripts/redox/verify-boot.py").read_text(encoding="utf-8")
tree = ast.parse(source)
assignment = next(
    node for node in ast.walk(tree)
    if isinstance(node, ast.Assign)
    and any(isinstance(target, ast.Name) and target.id == "PROMPT" for target in node.targets)
)
pattern = ast.literal_eval(assignment.value.args[0])
prompt = re.compile(pattern)
assert prompt.search("user: /# "), "plain Redox root-style shell prompt is not recognised"
assert prompt.search("\x1b[1;32muser: /home/user# \x1b[0m"), "ANSI-coloured Redox root-style prompt is not recognised"
assert prompt.search("user:~$ "), "plain Redox user shell prompt is not recognised"
assert prompt.search("\x1b]0;user: /home/user\x07\x1b[1;38;5;85muser\x1b[39m:\x1b[38;5;75m~\x1b[39m$ \x1b[0m"), "actual ANSI Redox user prompt is not recognised"
assert not prompt.search(">>>"), "obsolete prompt must not be accepted"
PY
grep -q 'qemu-system-x86_64' scripts/redox/verify-boot.py
grep -q 'write_run_env(run_env, values)' scripts/redox/verify-boot.py
grep -q 'Arrow keys and enter select mode' scripts/redox/verify-boot.py
grep -q 'redox-build-evidence-' .github/workflows/redox-boot-verification.yml
grep -q 'kernel_source_revision=' .github/workflows/redox-boot-verification.yml
grep -q 'build_exit_status=' .github/workflows/redox-boot-verification.yml
grep -q 'image.sha256' .github/workflows/redox-boot-verification.yml
grep -q 'Resolve and validate a kernel-compatible image build' .github/workflows/redox-boot-verification.yml
grep -q 'No successful, unexpired Redox image matches the current source configuration and pinned kernel revision' .github/workflows/redox-boot-verification.yml
grep -q 'actual_kernel.*expected_kernel' .github/workflows/redox-boot-verification.yml
grep -q 'Skipping incompatible build' .github/workflows/redox-boot-verification.yml
grep -q 'artifact_name=redox-x86_64-desktop-' .github/workflows/redox-boot-verification.yml
grep -Fq 'child.send("\r")' scripts/redox/verify-boot.py
grep -q 'filesystem_failures' tests/redox/verify-sftp-guest.py
grep -q 'remote_rename_relative' tests/redox/verify-sftp-guest.py
grep -q 'remote_rename_absolute' tests/redox/verify-sftp-guest.py
grep -q 'rename-absolute-target.txt' tests/redox/verify-sftp-guest.py
grep -q 'rename-relative-target.txt' tests/redox/verify-sftp-guest.py
grep -q 'remote_stat_directory' tests/redox/verify-sftp-guest.py
grep -q 'remote_lstat_symlink' tests/redox/verify-sftp-guest.py
grep -Fq 'test -L /scheme/sftp/archive/outside-link' tests/redox/verify-sftp-guest.py
grep -Fq 'fn frename(' crates/orun-sftp-redox/src/lib.rs
grep -Fq 'frename_moves_an_open_remote_file' crates/orun-sftp-redox/src/lib.rs
grep -Fq 'MKDIR request path=' crates/orun-sftp-redox/src/lib.rs
grep -Fq 'MKDIR failed path=' crates/orun-sftp-libssh2/src/lib.rs
grep -q 'rename-absolute-target.txt' tests/redox/verify-sftp-guest.sh
grep -q 'rename-relative-target.txt' tests/redox/verify-sftp-guest.sh
! grep -q 'if absolute_rename is None' tests/redox/verify-sftp-guest.py
grep -q 'local_rename' tests/redox/verify-sftp-guest.py
grep -q 'sftp-guest-checks.json' tests/redox/verify-sftp-guest.py
grep -q 'package_source_revision' tests/redox/verify-sftp-guest.py
grep -q 'Arrow keys and enter select mode' tests/redox/verify-sftp-guest.py
grep -Fq 'child.send("\r")' tests/redox/verify-sftp-guest.py
! grep -q 'Boot the image and verify the SFTP daemon package' .github/workflows/build-redox.yml
grep -Fq 'REDOX_CACHE_FINGERPRINT:' .github/workflows/build-redox.yml
grep -Fq "patches/redox/*.patch', 'scripts/redox/build.sh'" .github/workflows/build-redox.yml
grep -Fq 'key: redox-build-' .github/workflows/build-redox.yml
grep -Fq 'LEGACY_REDOX_CACHE_FINGERPRINT:' .github/workflows/build-redox.yml
test "$(grep -Fc '!.cache/redox/build/podman/.cache/sccache' .github/workflows/build-redox.yml)" -eq 2
grep -Fq "hashFiles('config/redox.env')" .github/workflows/build-redox.yml
grep -q 'kernel_source_revision=' scripts/redox/build.sh
grep -Fq 'capture-container-provenance.sh' scripts/redox/build.sh
python3 - <<'PY'
from pathlib import Path
build = Path('scripts/redox/build.sh').read_text()
assert 'if [[ "$build_status" -eq 0 ]]; then' in build
capture = build.index('bash "$ORUN_ROOT/scripts/redox/capture-container-provenance.sh" "$evidence" "$REDOX_CHECKOUT"')
assert 'die "refusing to publish a successful Redox image without complete container provenance"' in build[capture:capture + 400]
assert 'ORUN_BUILD_REASON' in build[:build.index('bash "$(dirname -- "${BASH_SOURCE[0]}")/prepare.sh"')]
PY
grep -Fq 'capture-container-provenance.sh' scripts/redox/build.sh
grep -Fq '1c2fd3096624441883bc13fd646c376664b3ee8a990fde0f6246e567349512e9' patches/redox/0005-pin-debian-build-container.patch
grep -Fq 'snapshot.debian.org/archive/debian/20261218T000000Z' patches/redox/0005-pin-debian-build-container.patch
bash -n scripts/redox/capture-container-provenance.sh scripts/ci/test-container-provenance.sh
bash scripts/ci/test-container-provenance.sh
grep -Fq 'redact_urls()' scripts/redox/capture-container-provenance.sh
grep -Fq 'REDACTED' scripts/redox/capture-container-provenance.sh
grep -Fq 'dpkg-query -W' scripts/redox/capture-container-provenance.sh
grep -Fq '/tmp/orun-dpkg-manifest.txt' scripts/redox/capture-container-provenance.sh
# A successful provenance record must contain an actual package inventory.
# Keep the artifact collector's privacy and package inventory contract explicit.
bash -n scripts/ci/test-redox-container-patch.sh
bash -n scripts/redox/capture-container-provenance.sh
grep -Fq 'safe.directory=$repo' scripts/redox/capture-container-provenance.sh
grep -Fq 'capture-status.txt' scripts/redox/capture-container-provenance.sh
grep -Fq 'recipe-and-lockfile-sha256.txt' scripts/redox/capture-container-provenance.sh
grep -Fq 'container-manifest.txt' scripts/redox/capture-container-provenance.sh
grep -Fq 'container manifest capture failed' scripts/redox/capture-container-provenance.sh
bash scripts/ci/test-redox-container-patch.sh
grep -q 'unzip -p "\$evidence_zip" .*/run.env' .github/workflows/ws10-redox-sftp-guest.yml
grep -q 'Skipping legacy/incompatible Redox image' .github/workflows/ws10-redox-sftp-guest.yml
grep -q 'workflow_run:' .github/workflows/ws10-redox-sftp-guest.yml
grep -Fq 'workflows: ["Build Redox"]' .github/workflows/ws10-redox-sftp-guest.yml
grep -q 'github.event.workflow_run.id' .github/workflows/ws10-redox-sftp-guest.yml
grep -q '^# ADR-0002: Machine identity' docs/decisions/0002-machine-identity-and-host-separation.md
grep -q '^# ADR-0006: Native Redox scheme adapter' docs/decisions/0006-redox-sftp-scheme-adapter.md
! test -e docs/decisions/0002-redox-sftp-scheme-adapter.md
! test -e docs/specifications/runtime/REDOX_SFTP_CLIENT_SCHEME.md
grep -Fq 'storage/REDOX_SFTP_CLIENT_SCHEME.md' docs/specifications/README.md
grep -q 'Initial review prioritisation' docs/specifications/security/THREAT_MODEL.md
grep -q 'M0 review record' docs/specifications/security/THREAT_MODEL.md
grep -q 'actions: read' .github/workflows/pages.yml
test -s tests/website/visual-smoke.mjs
grep -Fq 'playwright@1.66.1' .github/workflows/pages.yml
grep -Fq 'node tests/website/visual-smoke.mjs' .github/workflows/pages.yml
grep -Fq 'website-browser-qa-' .github/workflows/pages.yml
! grep -Fq "      - 'config/redox.env'" .github/workflows/redox-boot-verification.yml

source config/redox.env
[[ "$REDOX_REVISION" =~ ^[0-9a-f]{40}$ ]]
[[ "$REDOX_ARCH" == x86_64 ]]
[[ "$REDOX_CONFIG" == desktop ]]

# Regression guards: keep the build pinned, source-based and non-destructive.
grep -q 'PODMAN_BUILD=1' scripts/redox/build.sh
grep -q 'make container_touch' scripts/redox/build.sh
grep -q 'mkdir -p "$REDOX_CHECKOUT/build/podman"' scripts/redox/build.sh
grep -q 'mkdir -p "$checkout/build/podman"' scripts/redox/build-sftp-package-repository.sh
grep -q 'mkdir -p build/podman' .github/workflows/ws10-redox-guest-integration.yml
grep -q 'ensure-container-toolchain.sh' .github/workflows/ws10-redox-guest-integration.yml
grep -q 'ensure-container-toolchain.sh' scripts/redox/build.sh
grep -q 'rustinstall.sh' scripts/redox/ensure-container-toolchain.sh
grep -q 'rustup rustc sccache just cbindgen' scripts/redox/ensure-container-toolchain.sh
grep -q 'GNU_CONFIG_GET' patches/redox/0001-pinned-gnu-config-mirror.patch
grep -q 'raw.githubusercontent.com/chipp/gnu-config/00b15927496058d23e6258a28d8996f87cf1f191/config.sub' patches/redox/0001-pinned-gnu-config-mirror.patch
grep -q 'git -C "$REDOX_CHECKOUT" reset --hard "$REDOX_REVISION"' scripts/redox/prepare.sh
grep -q 'git -C "$REDOX_CHECKOUT" clean -fd -e /build/ -e /.config' scripts/redox/prepare.sh
grep -q 'apply --check' scripts/redox/prepare.sh
grep -q 'PREFIX_BINARY=$REDOX_PREFIX_BINARY' scripts/redox/build.sh
grep -q 'REDOX_PREFIX_BINARY=0' config/redox.env
grep -q 'REDOX_PREFIX_USE_UPSTREAM_RUST_COMPILER=1' config/redox.env
grep -q '^REDOX_REPO_BINARY=0$' config/redox.env
grep -q 'REPO_BINARY=$REDOX_REPO_BINARY' scripts/redox/build.sh
grep -q 'gpu=no' scripts/redox/run.sh
grep -q 'cached .config' scripts/redox/prepare.sh
grep -q 'actions/cache/restore@v4' .github/workflows/build-redox.yml
grep -q 'cache-matched-key' .github/workflows/build-redox.yml
grep -q 'actions/cache/save@v4' .github/workflows/build-redox.yml
grep -q 'checkout --detach "$REDOX_REVISION"' scripts/redox/prepare.sh
grep -q 'rootless' scripts/redox/prepare.sh
grep -q 'script -qefc' scripts/redox/run.sh
grep -q 'persistent guest state' .github/workflows/redox-boot-verification.yml
grep -q 'workflow_run:' .github/workflows/redox-boot-verification.yml
grep -Fq 'github.event_name == '\''push'\'' ' .github/workflows/redox-boot-verification.yml || grep -Fq "github.event_name == 'push'" .github/workflows/redox-boot-verification.yml
grep -q 'workflow_dispatch:' .github/workflows/redox-boot-verification.yml
grep -q 'actions/download-artifact@v4' .github/workflows/redox-boot-verification.yml
grep -q 'persistence_across_qemu_restart' scripts/redox/verify-boot.py
grep -Fq 'COOKBOOK_SOURCE="${COOKBOOK_SOURCE}/crates/orun-sftp-daemon"' patches/redox/0002-orun-sftp-daemon-package.patch
! grep -Fq 'PACKAGE_PATH=' patches/redox/0002-orun-sftp-daemon-package.patch
grep -q '^+cookbook_cargo$' patches/redox/0002-orun-sftp-daemon-package.patch

# The expensive image build is manual; keep its entrypoint and artifacts coupled.
grep -q 'workflow_dispatch:' .github/workflows/build-redox.yml
grep -q 'bash scripts/redox/build.sh' .github/workflows/build-redox.yml
grep -q 'Source revision' .github/workflows/build-redox.yml
grep -q 'actions/cache/restore@v4' .github/workflows/build-redox.yml
grep -q 'actions/cache/save@v4' .github/workflows/build-redox.yml
! grep -Fq '.cache/redox-base.oci.tar' .github/workflows/build-redox.yml
grep -Fq '!.cache/redox/build/x86_64/desktop/harddrive.img' .github/workflows/build-redox.yml
test "$(grep -Fc '!.cache/redox/build/x86_64/desktop/harddrive.img' .github/workflows/build-redox.yml)" -eq 2
grep -q 'Report resumable cache footprint' .github/workflows/build-redox.yml
grep -q 'restore-keys:' .github/workflows/build-redox.yml
# Redox image cache keys and the resumable-cache marker share the exact
# OS build-input fingerprint. The guest package cache also tracks lockfiles.
grep -Fq "hashFiles('config/redox.env', 'patches/redox/*.patch', 'scripts/redox/build.sh'" .github/workflows/build-redox.yml
grep -Fq 'REDOX_CACHE_FINGERPRINT:' .github/workflows/build-redox.yml
grep -Fq 'key: redox-build-' .github/workflows/build-redox.yml
grep -Fq "'Cargo.lock', 'crates/**/Cargo.lock'" .github/workflows/ws10-redox-sftp-guest.yml
grep -Fq "'Cargo.lock', 'crates/**/Cargo.lock'" .github/workflows/ws10-redox-sftp-guest.yml
grep -Fq 'Enforce committed Cargo lockfiles' .github/workflows/ws10-redox-sftp-guest.yml

grep -q 'Record Redox build fingerprint for resumable cache' .github/workflows/build-redox.yml
grep -Fq 'actions/cache/save@v4' .github/workflows/ws10-redox-sftp-guest.yml
grep -Fq 'steps.cache-fingerprint.outcome == '\''success'\''' .github/workflows/ws10-redox-sftp-guest.yml
grep -Fq 'clean_metadata_output' tests/redox/verify-sftp-guest.py
python3 - <<'PY'
import re
source = open('tests/redox/verify-sftp-guest.py', encoding='utf-8').read()
assert r'\x1B(?:\[' in source and r'\bblake3\s*=' in source
noisy = '\x1b]0;root: /home/root\x07\x1b[1;38;5;85mroot\x1b[39m# blake3 = "e93060bbdccba167db70b11816f725671f3672048ccc5e56aa056e3fa5966478"\r\x1b[2A'
clean = re.sub(r"\x1B(?:\[[0-?]*[ -/]*[@-~]|\][^\x07]*(?:\x07|\x1B\\\\))", "", noisy)
match = re.search(r'\bblake3\s*=\s*"([0-9a-f]{64})"', clean)
assert match and match.group(1).startswith('e93060bb'), "ANSI-wrapped TOML BLAKE3 must be parsed"
PY
! grep -Fq 'steps.package-build.outcome == '\''success'\''' .github/workflows/ws10-redox-sftp-guest.yml
grep -Fq 'scripts/ci/install-redox-guest-prerequisites.sh' .github/workflows/ws10-redox-sftp-guest.yml
bash -n scripts/ci/install-redox-guest-prerequisites.sh
grep -Fq 'command -v' scripts/ci/install-redox-guest-prerequisites.sh
grep -Fq 'All guest prerequisites are already available' scripts/ci/install-redox-guest-prerequisites.sh
grep -Fq 'timeout 8m sudo apt-get' scripts/ci/install-redox-guest-prerequisites.sh
python3 - <<'PY'
from pathlib import Path
import os
import subprocess
import tempfile

producer = Path('.github/workflows/build-redox.yml').read_text()
consumer = Path('.github/workflows/ws10-redox-sftp-guest.yml').read_text()
legacy = Path('.github/workflows/ws10-redox-guest-integration.yml').read_text()
broad_manifest = [
    '            .cache/redox',
    '            !.cache/redox/recipes/**/source',
    '            !.cache/redox/recipes/**/source.tar.gz',
    '            !.cache/redox/build/podman/.cache/sccache',
    '            !.cache/redox/build/x86_64/desktop/harddrive.img',
]
safe_broad_manifest = [
    '            .cache/redox',
    '            !.cache/redox/recipes/**/source',
    '            !.cache/redox/recipes/**/source.tar.gz',
    '            !.cache/redox/build/id_ed25519.toml',
    '            !.cache/redox/build/id_ed25519.pub.toml',
    '            !.cache/redox/build/podman/.cache/sccache',
    '            !.cache/redox/build/x86_64/desktop/harddrive.img',
]
for label, workflow, expected_count, manifest in [
    ('producer', producer, 2, safe_broad_manifest),
    ('consumer legacy fallback', consumer, 1, broad_manifest),
    ('legacy consumer', legacy, 1, safe_broad_manifest),
]:
    lines = workflow.splitlines()
    starts = [i for i, line in enumerate(lines) if line.strip() == '.cache/redox']
    assert len(starts) >= expected_count, f'{label} broad cache manifest missing'
    for start in starts:
        block = lines[start:start + len(manifest)]
        assert block == manifest, f'{label} broad cache manifest differs: {block!r}'

compact = Path('scripts/redox/sftp-cache-paths.txt').read_text().splitlines()
required = [
    '.cache/redox/.git',
    '.cache/redox/.config',
    '.cache/redox/.orun-cache-fingerprint',
    '.cache/redox/.orun-cache-source-revision',
    '.cache/redox/build/podman',
    '!.cache/redox/build/podman/.cache/sccache',
    '.cache/redox/build/build',
    '.cache/redox/build/fstools',
    '.cache/redox/build/fstools.tag',
    '.cache/redox/target',
    '.cache/redox/build/.orun-fstools-workspace-patch',
    '.cache/redox/prefix/x86_64-unknown-redox',
    '.cache/redox/recipes/core/orun-sftp-daemon/target',
    '.cache/redox/recipes/libs/libssh2/target',
    '.cache/redox/recipes/libs/openssl3/target',
    '.cache/redox/recipes/libs/zlib/target',
    '.cache/redox/recipes/archives/zstd/target',
]
assert compact == required, f'compact SFTP cache manifest differs: {compact!r}'
with tempfile.TemporaryDirectory() as temporary_directory:
    output = Path(temporary_directory) / 'github-output'
    environment = os.environ.copy()
    environment['GITHUB_OUTPUT'] = str(output)
    subprocess.run(['bash', 'scripts/redox/emit-sftp-cache-paths.sh'], env=environment, check=True)
    expected_output = 'paths<<ORUN_SFTP_CACHE_PATHS\n' + '\n'.join(compact) + '\nORUN_SFTP_CACHE_PATHS\n'
    assert output.read_text() == expected_output, 'cache path emitter output differs from the manifest'
assert 'scripts/redox/emit-sftp-cache-paths.sh' in consumer
assert 'path: ${{ steps.sftp-cache-paths.outputs.paths }}' in consumer
assert consumer.count('path: ${{ steps.sftp-cache-paths.outputs.paths }}') == 2
assert 'key: ws10-redox-sftp-v2-${{ runner.os }}-${{ hashFiles(' in consumer
assert 'podman save --format oci-archive' in consumer
assert 'podman load --input' in consumer
assert 'redox-base.oci.tar' in consumer
assert 'github.sha' not in consumer.split('key: ws10-redox-sftp-v2-', 1)[1].splitlines()[0]
assert 'steps.sftp-cache.outputs.cache-matched-key == \'\'' in consumer
assert 'rm -f build/container.tag' in Path('scripts/redox/build-sftp-package-repository.sh').read_text(), 'legacy cache must not leave a stale container stamp without its OCI image'
assert 'actions: write' in consumer
assert 'Discard legacy cached package-signing key' in consumer
assert 'rm -f .cache/redox/build/id_ed25519.toml .cache/redox/build/id_ed25519.pub.toml' in consumer
assert 'Purge legacy broad caches containing package-signing keys' in consumer
assert 'bash scripts/redox/purge-legacy-redox-caches.sh' in consumer
purger = Path('scripts/redox/purge-legacy-redox-caches.sh').read_text()
assert 'startswith("ws10-redox-build-")' in purger and 'startswith("redox-build-Linux-")' in purger
assert 'gh api --paginate' in purger and 'gh api --method DELETE' in purger
assert 'redox-build-v2-' not in purger and 'ws10-redox-sftp-' not in purger
migration = Path('.github/workflows/purge-legacy-redox-caches.yml').read_text()
assert 'actions: write' in migration
assert 'workflow_run:' in migration and 'WS-10 Redox guest SFTP integration (main acceptance)' in migration
assert 'scripts/redox/emit-sftp-cache-paths.sh' in migration
assert 'Discard legacy cached package-signing key' in migration
assert 'Save compact SFTP cache migrated from legacy guest cache' in migration
assert 'Purge legacy broad caches' in migration
assert "if: steps.legacy-cache.outputs.cache-matched-key != ''" in migration
assert 'Queue current guest acceptance from migrated cache' in migration
assert "if: github.event_name == 'workflow_run' && steps.validate-migration.outcome == 'success'" in migration
assert 'gh workflow run ws10-redox-sftp-guest.yml --ref main' in migration
assert 'cancel-in-progress: true' in consumer
assert 'actions/cache/save@v4' in consumer
save_step = consumer.split('Save compact SFTP toolchain and dependency cache', 1)[1].split('uses: actions/cache/save@v4', 1)[0]
assert 'steps.cache-fingerprint.outcome == \'success\'' in save_step
assert 'steps.package-build.outcome' not in save_step, 'partial build outputs must remain resumable after a failed package/guest step'
assert consumer.index('Record Redox build fingerprint for resumable cache') < consumer.index('Save compact SFTP toolchain and dependency cache')
assert 'scripts/ci/install-redox-guest-prerequisites.sh' in consumer
assert 'redox-build-v2-${{ runner.os }}-' in producer
assert 'redox-build-v2-${{ runner.os }}-' in legacy
PY
grep -Fq 'redox-build-${{ runner.os }}-' .github/workflows/ws10-redox-sftp-guest.yml
grep -q 'github.run_id' .github/workflows/ws10-redox-sftp-guest.yml
grep -Fq 'podman save --format oci-archive' .github/workflows/ws10-redox-sftp-guest.yml
grep -q 'upload-artifact@v4' .github/workflows/build-redox.yml
grep -q 'redox-x86_64-desktop-' .github/workflows/build-redox.yml

# SFTP is delivered as a signed Redox package repository; guest installation
# must not mutate the base disk image from the host.
grep -q 'make "r.orun-sftp-daemon,--with-package-deps"' .github/workflows/ws10-redox-guest-integration.yml
grep -q 'make container_touch' .github/workflows/ws10-redox-guest-integration.yml
grep -q 'orun-sftp-package-repo-' .github/workflows/ws10-redox-guest-integration.yml
grep -q 'pkg test' tests/redox/verify-sftp-guest.py
grep -Fq 'pkg --curl --yes update orun-sftp-daemon' tests/redox/verify-sftp-guest.py
grep -q 'ion: pipeline execution error:' tests/redox/verify-sftp-guest.py
grep -q '__ORUN_EXIT_STATUS__' tests/redox/verify-sftp-guest.py
grep -Fq 'r"(\d+)"' tests/redox/verify-sftp-guest.py
grep -q 'status not in accepted_statuses' tests/redox/verify-sftp-guest.py
grep -q 'expected_status: int | tuple\[int, \.\.\.\] = 0' tests/redox/verify-sftp-guest.py
grep -q 'packages.toml' tests/redox/verify-sftp-guest.py
grep -q 'expected_status=1' tests/redox/verify-sftp-guest.py
grep -q 'expected_status=(1, 56)' tests/redox/verify-sftp-guest.py
grep -q 'status_match = re.search' tests/redox/verify-sftp-guest.py
! grep -A8 'matched = child.expect' tests/redox/verify-sftp-guest.py | grep -q 'PROMPT'
grep -q 'renameat_resolves_relative_names_against_open_directory_handles' crates/orun-sftp-redox/src/lib.rs
grep -q 'const RENAME_NOREPLACE: u32 = 0x01' crates/orun-sftp-redox/src/lib.rs
grep -q 'flags & !RENAME_NOREPLACE' crates/orun-sftp-redox/src/lib.rs
grep -q 'frenameat_rejects_unsupported_renameat2_flags' crates/orun-sftp-redox/src/lib.rs
grep -q 'fn frenameat(' crates/orun-sftp-redox/src/lib.rs
grep -q 'StdFsCallKind::Frenameat (15)' scripts/redox/check-patches.sh
grep -Fq 'installer/source/gui/Cargo.toml' patches/redox/0003-fstools-cargo-workspace-boundary.patch
grep -Fq 'build/.orun-fstools-workspace-patch' scripts/redox/prepare.sh
grep -Fq 'rm -rf "$REDOX_CHECKOUT/build/fstools"' scripts/redox/prepare.sh
grep -Fq 'fstools_workspace_patch_sha256=' scripts/redox/build.sh
grep -Fq 'build/.orun-fstools-workspace-patch' scripts/redox/build.sh
grep -Fq 'Cookbook dependency fingerprints will rebuild packages' .github/workflows/build-redox.yml
grep -q '24b4775f12f23b2fe3b86c31085fa1cc8edec52a' patches/redox/0004-pin-kernel-source.patch
grep -q 'kernel_source_revision=' scripts/redox/build.sh
grep -q 'Base image kernel ABI mismatch' .github/workflows/ws10-redox-sftp-guest.yml
grep -q 'timeout-minutes: 300' .github/workflows/build-redox.yml
grep -Fq 'http://snapshot.debian.org/archive/debian/20261218T000000Z' patches/redox/0005-pin-debian-build-container.patch
grep -Fq 'ca-certificates' patches/redox/0005-pin-debian-build-container.patch
grep -Fq 'Signed-By: /usr/share/keyrings/debian-archive-keyring.pgp' patches/redox/0005-pin-debian-build-container.patch
! grep -Eqi 'trusted=yes|AllowUnauthenticated|AllowInsecureRepositories' patches/redox/0005-pin-debian-build-container.patch
grep -Fq 'Full OS builds are opt-in' .github/workflows/build-redox.yml
grep -q 'frenameat_noreplace_preserves_an_existing_destination' crates/orun-sftp-redox/src/lib.rs
grep -q 'frenameat_replaces_existing_destination_without_noreplace_flag' crates/orun-sftp-redox/src/lib.rs
grep -q 'self.sftp.lstat(Path::new(&entry))' crates/orun-sftp-libssh2/src/lib.rs
grep -q 'RENAME request old_dir=' crates/orun-sftp-redox/src/lib.rs
grep -q 'posix-rename@openssh.com' crates/orun-sftp-libssh2/src/lib.rs
grep -q 'fn posix_rename' crates/orun-sftp-libssh2/src/lib.rs
grep -q 'fn read_sftp_packet' crates/orun-sftp-libssh2/src/lib.rs
grep -q 'channel_write_retries_partial_would_block_without_duplicating_bytes' crates/orun-sftp-libssh2/src/lib.rs
grep -q 'channel_read_retries_partial_would_block_without_losing_bytes' crates/orun-sftp-libssh2/src/lib.rs
grep -q 'truncate-test.txt' tests/redox/verify-sftp-guest.py
grep -q '^  workflow_dispatch:' .github/workflows/ws10-redox-sftp-guest.yml
! grep -q '^  push:' .github/workflows/build-redox.yml
grep -Fq 'ORUN_BUILD_REASON: ${{ inputs.build_reason }}' .github/workflows/build-redox.yml
grep -Fq 'build_authorization_reason=%s' scripts/redox/build.sh
tmp_build_guard="$(mktemp)"
if env -u ORUN_BUILD_REASON bash scripts/redox/build.sh >"$tmp_build_guard" 2>&1; then
  rm -f "$tmp_build_guard"
  echo "Redox image builder unexpectedly accepted missing authorisation" >&2
  exit 1
fi
grep -Fq 'Refusing to build Redox OS image without explicit task authorization' "$tmp_build_guard"
if ORUN_BUILD_REASON='   ' bash scripts/redox/build.sh >"$tmp_build_guard" 2>&1; then
  rm -f "$tmp_build_guard"
  echo "Redox image builder unexpectedly accepted a whitespace-only authorisation reason" >&2
  exit 1
fi
grep -Fq 'Refusing to build Redox OS image without explicit task authorization' "$tmp_build_guard"
rm -f "$tmp_build_guard"
grep -Fq 'ORUN_BUILD_REASON' scripts/redox/build.sh
python3 - <<'PY'
from pathlib import Path
workflow = Path('.github/workflows/build-redox.yml').read_text()
events = workflow.split('on:', 1)[1].split('permissions:', 1)[0]
assert events.count('workflow_dispatch:') == 1, 'Build Redox must have one manual trigger'
for forbidden in ('push:', 'pull_request:', 'schedule:', 'workflow_run:'):
    assert forbidden not in events, f'Build Redox must not have automatic trigger {forbidden}'
PY
python3 - <<'PY'
from pathlib import Path
workflow = Path('.github/workflows/redox-boot-verification.yml').read_text()
assert "github.event_name == 'push'" in workflow, 'explicit cached-image boot trigger is not enabled'
lines = workflow.splitlines()
index = lines.index('  push:')
assert lines[index:index + 3] == ['  push:', '    paths:', "      - 'tests/redox/boot-verification-trigger'"], 'boot verification may only be push-triggered by its explicit sentinel'
assert lines[index + 3] == '  workflow_run:'
PY
python3 - <<'PY'
from pathlib import Path

workflow = Path('.github/workflows/ws10-redox-sftp-guest.yml').read_text()
assert "github.event_name == 'push'" in workflow, 'explicit WS-10 cached-image rerun is not enabled'
lines = workflow.splitlines()
index = lines.index('  push:')
assert lines[index:index + 3] == ['  push:', '    paths:', "      - 'tests/redox/ws10-guest-acceptance-trigger'"], 'WS-10 guest acceptance may only be push-triggered by its explicit sentinel'
assert 'timeout-minutes: 300' in workflow
prerequisites = Path('scripts/ci/install-redox-guest-prerequisites.sh').read_text()
assert 'timeout 8m sudo apt-get' in prerequisites and 'timeout 20m sudo env DEBIAN_FRONTEND=noninteractive apt-get install' in prerequisites
assert 'require_command cargo cargo' in prerequisites and 'missing[@]' in prerequisites
assert 'cache-matched-key' in workflow and 'sftp_cache_hit=' in workflow
assert 'scripts/redox/emit-sftp-cache-paths.sh' in workflow
assert 'Save compact SFTP toolchain and dependency cache' in workflow
assert 'rm -f build/container.tag' in Path('scripts/redox/build-sftp-package-repository.sh').read_text()
producer = Path('.github/workflows/build-redox.yml').read_text()
legacy = Path('.github/workflows/ws10-redox-guest-integration.yml').read_text()
safe_broad_manifest = [
    '.cache/redox',
    '!.cache/redox/recipes/**/source',
    '!.cache/redox/recipes/**/source.tar.gz',
    '!.cache/redox/build/id_ed25519.toml',
    '!.cache/redox/build/id_ed25519.pub.toml',
    '!.cache/redox/build/podman/.cache/sccache',
    '!.cache/redox/build/x86_64/desktop/harddrive.img',
]
broad_manifest = [
    '.cache/redox',
    '!.cache/redox/recipes/**/source',
    '!.cache/redox/recipes/**/source.tar.gz',
    '!.cache/redox/build/podman/.cache/sccache',
    '!.cache/redox/build/x86_64/desktop/harddrive.img',
]
def cache_manifest(source, step_name):
    section = source.split(step_name, 1)[1].split('key:', 1)[0]
    return [line.strip() for line in section.split('path: |', 1)[1].splitlines() if line.strip()]
producer_manifest = cache_manifest(producer, 'Restore Redox source and build cache')
assert producer_manifest == [line.strip() for line in safe_broad_manifest], 'Build Redox cache must exclude package signing keys'
assert cache_manifest(workflow, 'Restore legacy broad Redox cache for migration') == [line.strip() for line in broad_manifest], 'one-time legacy guest fallback must match the previous guest cache manifest'
assert producer_manifest == cache_manifest(legacy, 'Restore compatible Redox build cache'), 'legacy guest workflow must use the signing-key-excluding producer manifest'
compact_manifest = Path('scripts/redox/sftp-cache-paths.txt').read_text().splitlines()
assert compact_manifest and '.cache/redox/.git' in compact_manifest and '.cache/redox/.config' in compact_manifest
assert '!.cache/redox/build/podman/.cache/sccache' in compact_manifest
assert '.cache/redox/prefix/x86_64-unknown-redox' in compact_manifest
assert '.cache/redox/recipes/libs/libssh2/target' in compact_manifest
assert '.cache/redox/recipes/core/orun-sftp-daemon/target' in compact_manifest
assert '.cache/redox/build/id_ed25519.toml' not in compact_manifest
assert '.cache/redox/build/id_ed25519.pub.toml' not in compact_manifest
assert '.cache/redox/build/x86_64/desktop/harddrive.img' not in compact_manifest
PY
! grep -q '^  push:' .github/workflows/ws10-redox-guest-integration.yml
grep -A5 '^  workflow_dispatch:' .github/workflows/build-redox.yml | grep -Fq 'build_reason:'
grep -A5 'build_reason:' .github/workflows/build-redox.yml | grep -Fq 'required: true'
test "$(grep -Fc 'retention-days: 30' .github/workflows/build-redox.yml)" -eq 2
test "$(grep -Fxc '            !.cache/redox/recipes/**/source' .github/workflows/build-redox.yml)" -eq 2
test "$(grep -Fxc '            !.cache/redox/recipes/**/source.tar.gz' .github/workflows/build-redox.yml)" -eq 2
grep -Fq 'Keep the cache payload measurable' .github/workflows/build-redox.yml
grep -Fq 'du -sh .cache/redox .cache/redox/*' .github/workflows/build-redox.yml
! grep -Fq 'upload_image' .github/workflows/build-redox.yml
grep -Fq 'actions/download-artifact@v4' .github/workflows/redox-boot-verification.yml
grep -Fq 'actions/download-artifact@v4' .github/workflows/ws10-redox-sftp-guest.yml
grep -Fq 'redox-x86_64-desktop-' .github/workflows/ws10-redox-sftp-guest.yml
grep -Fq 'REDOX_IMAGE_REUSE_POLICY.md' docs/specifications/README.md
python3 - <<'PY'
from pathlib import Path
import re
for path in Path('.github/workflows').iterdir():
    if path.suffix not in {'.yml', '.yaml'}:
        continue
    if path.name == 'build-redox.yml':
        continue
    text = path.read_text()
    assert 'bash scripts/redox/build.sh' not in text, f'{path} must not invoke the full Redox image builder'
    assert not re.search(r'(?m)^\s*make\s+all(?:\s|$)', text), f'{path} must not invoke make all'
PY
! grep -Eq 'scripts/redox/build\.sh|make all' .github/workflows/ws10-redox-sftp-guest.yml
! grep -Eq 'scripts/redox/build\.sh|make all' .github/workflows/ws10-redox-guest-integration.yml
grep -Fq 'group: ws10-redox-guest-sftp-legacy' .github/workflows/ws10-redox-guest-integration.yml
grep -Fq 'cancel-in-progress: false' .github/workflows/ws10-redox-guest-integration.yml
# No source-code path is allowed to trigger the expensive guest boot. The
# dated sentinel is the sole deliberate push trigger for this consolidated run.
grep -q -- '--repo-url' tests/redox/verify-sftp-guest.py
grep -q 'SHA256SUMS' scripts/redox/update-sftp-image.sh
if grep -Eq 'prepare\.sh|make .*rp\.orun-sftp-daemon|fuse-overlayfs|slirp4netns' scripts/redox/update-sftp-image.sh; then
  echo "Host package staging must not build Redox packages or mutate the guest disk." >&2
  exit 1
fi
grep -q '^  workflow_dispatch:' .github/workflows/ws10-redox-guest-integration.yml
grep -q 'actions/download-artifact@v4' .github/workflows/ws10-redox-guest-integration.yml
grep -q 'verify-sftp-guest.py' .github/workflows/ws10-redox-guest-integration.yml
python3 - <<'PY'
from pathlib import Path
verifier = Path('tests/redox/verify-sftp-guest.py').read_text()
assert 'pkg --curl --yes update orun-sftp-daemon' in verifier
assert 'pkg --curl --yes install orun-sftp-daemon' not in verifier
assert 'pkg --yes remove orun-sftp-daemon' not in verifier
assert 'mv /etc/pkg.d/50_redox /tmp/orun-disabled-50_redox' in verifier
assert 'On Redox, pkg operates on /' in verifier
assert 'installed_hash' in verifier and 'remote_hash' in verifier
assert 'aborting changes' in verifier and 'update_output' in verifier
assert 'install_root' not in verifier
assert 'guest_package_repository_install=passed' in verifier
assert 'base image unexpectedly contains the SFTP daemon' not in verifier
PY
grep -q 'ssh_wrong_host_key_rejection=passed' tests/redox/verify-sftp-guest.py
grep -q 'dangling_symlink=passed' tests/redox/verify-sftp-guest.py
grep -q 'Permission denied' tests/redox/verify-sftp-guest.py
grep -Fq "printf 'ORUN_FROM_HOST" .github/workflows/ws10-redox-adapter.yml
grep -q 'openssh_sftp_file_and_directory_round_trip' crates/orun-sftp-libssh2/tests/openssh.rs
grep -q 'flags |= OpenFlags::APPEND' crates/orun-sftp-libssh2/src/lib.rs
grep -Fq 'dependencies = ["libssh2", "openssl3"]' patches/redox/0002-orun-sftp-daemon-package.patch
# The Redox package must compile the exact current SFTP daemon, transport,
# core and scheme adapter sources—not a stale historical source revision.
# Documentation-only commits do not require moving this immutable source pin.
sftp_source_revision="$(grep -Eo '[0-9a-f]{40}' patches/redox/0002-orun-sftp-daemon-package.patch | head -n1)"
[[ "$sftp_source_revision" =~ ^[0-9a-f]{40}$ ]]
git fetch --no-tags origin "$sftp_source_revision"
git diff --quiet "$sftp_source_revision" HEAD -- \
  crates/orun-sftp-daemon/Cargo.toml crates/orun-sftp-daemon/Cargo.lock crates/orun-sftp-daemon/src \
  crates/orun-sftp-core/Cargo.toml crates/orun-sftp-core/src \
  crates/orun-sftp-libssh2/Cargo.toml crates/orun-sftp-libssh2/src \
  crates/orun-sftp-redox/Cargo.toml crates/orun-sftp-redox/src \
  config/orun-sftp.example.toml || {
    echo "Redox SFTP package source pin is stale; update 0002-orun-sftp-daemon-package.patch." >&2
    exit 1
  }
grep -q 'LIBSSH2_SYS_USE_PKG_CONFIG=1' patches/redox/0002-orun-sftp-daemon-package.patch
grep -q 'libssh2_guest_transport' tests/redox/verify-sftp-guest.py
grep -Fq 'Verify patched libssh2 source flags' .github/workflows/ws10-redox-sftp-guest.yml
grep -Fq 'GITHUB_SHA' .github/workflows/ws10-redox-sftp-guest.yml
grep -Fq 'Pinned' .github/workflows/ws10-redox-sftp-guest.yml
grep -Fq 'status=unavailable' .github/workflows/ws10-redox-sftp-guest.yml
python3 - <<'PY'
from pathlib import Path
workflow = Path('.github/workflows/ws10-redox-sftp-guest.yml').read_text()
block = workflow.split('      - name: Preserve guest integration diagnostics', 1)[1].split('      - name: Upload guest integration evidence', 1)[0]
assert 'exit 1' not in block, 'best-effort diagnostics must not mask the original guest/package failure'
assert 'Verify patched libssh2 source flags' in workflow
PY
grep -Fq 'key: ws10-redox-build-' .github/workflows/ws10-redox-sftp-guest.yml
grep -Fq '${{ github.sha }}' .github/workflows/ws10-redox-sftp-guest.yml
! grep -Fq 'github.run_attempt' .github/workflows/ws10-redox-sftp-guest.yml
grep -Fq 'github.run_attempt' .github/workflows/build-redox.yml
if grep -q 'ListenAddress 127.0.0.1' .github/workflows/ws10-redox-guest-integration.yml; then
  echo "QEMU guest cannot reach a loopback-only host SFTP listener." >&2
  exit 1
fi

if grep -REn 'make (pull|clean|distclean)|podman_bootstrap\.sh|git pull' scripts/redox; then
  echo "Unsafe or non-pinned upstream operation found in Redox automation." >&2
  exit 1
fi

bash scripts/ci/integration.sh --ci

printf 'Basic script, source-pin and non-destructive automation checks passed.\n'

# WS-10 guest cache must survive ordinary source/documentation commits and
# preserve the host package-build container without ever building the OS image.
grep -Fq 'ws10-redox-sftp-v2-' .github/workflows/ws10-redox-sftp-guest.yml
grep -Fq 'hashFiles(' .github/workflows/ws10-redox-sftp-guest.yml
! grep -Fq 'key: ws10-redox-sftp-v2-${{ runner.os }}-${{ github.sha }}' .github/workflows/ws10-redox-sftp-guest.yml
grep -Fq 'podman save --format oci-archive' .github/workflows/ws10-redox-sftp-guest.yml
grep -Fq 'podman load --input' .github/workflows/ws10-redox-sftp-guest.yml
grep -Fq 'redox-base.oci.tar' .github/workflows/ws10-redox-sftp-guest.yml
grep -Fq 'sha256sum "$(basename "$image_archive")" > "$(basename "$image_archive").sha256"' .github/workflows/ws10-redox-sftp-guest.yml
! grep -Fq 'bash scripts/redox/build.sh' .github/workflows/ws10-redox-sftp-guest.yml

# WS-10 package publication is an independently executable stage.
bash -n scripts/redox/build-sftp-package-repository.sh
bash -n scripts/redox/start-ws10-host-sftp-fixture.sh
grep -Fq 'scripts/redox/start-ws10-host-sftp-fixture.sh' .github/workflows/ws10-redox-sftp-guest.yml
grep -Fq 'host-sftp:' .github/workflows/ws10-redox-sftp-guest.yml
grep -Fq "github.event.workflow_run.conclusion == 'success'" .github/workflows/ws10-redox-sftp-guest.yml
grep -Fq 'dtolnay/rust-toolchain@stable' .github/workflows/ws10-redox-sftp-guest.yml
! grep -Fq 'Exercise host OpenSSH transport contract' <(sed -n '/  guest-sftp:/,$p' .github/workflows/ws10-redox-sftp-guest.yml)
grep -Fq 'scripts/redox/build-sftp-package-repository.sh .cache/redox .cache/orun-sftp-package-repo' .github/workflows/ws10-redox-sftp-guest.yml
grep -Fq 'make "r.orun-sftp-daemon,--with-package-deps"' scripts/redox/build-sftp-package-repository.sh
grep -Fq 'Validated ' scripts/redox/build-sftp-package-repository.sh
grep -Fq 'SHA256SUMS' scripts/redox/build-sftp-package-repository.sh
! grep -Eq 'scripts/redox/build\.sh|make all|harddrive\.img' scripts/redox/build-sftp-package-repository.sh

# M8 disposable candidate composition is manual-only, operates on an immutable
# baseline copy, and is followed by QEMU guest acceptance.
python3 -m py_compile scripts/redox/compose-branding-candidate.py
python3 tests/engineering/test_branding_candidate.py
grep -Fq 'workflow_dispatch:' .github/workflows/compose-branding-candidate.yml
! grep -Eq '^  (push|pull_request|workflow_run):' .github/workflows/compose-branding-candidate.yml
! grep -Eq 'scripts/redox/build\\.sh|make all|make image' .github/workflows/compose-branding-candidate.yml scripts/redox/compose-branding-candidate.py
grep -Fq 'ACCEPTED_IMAGE_SHA256 = "701dfc4e53060287d5362902577bb581e6349c2ba3c5d9dad54e40ee741da374"' scripts/redox/compose-branding-candidate.py
grep -Fq 'package_database' scripts/redox/compose-branding-candidate.py
grep -Fq 'REDOXFS_REVISION = "581378a4d6f4e2750478c1d010a65cdaca24cf03"' scripts/redox/compose-branding-candidate.py

# M8 branding validation is host-only and must never invoke the Redox image builder.
python3 scripts/redox/branding.py validate
python3 scripts/redox/branding.py fingerprint --layer all
python3 tests/engineering/test_branding.py
python3 tests/engineering/test_branding_cache.py
python3 tests/engineering/test_branding_build.py
python3 tests/engineering/test_orbutils_recipe_patch.py
! grep -Eq 'scripts/redox/build\.sh|make all|podman|qemu' scripts/redox/branding.py


# OrbUtils package archives are Cookbook build outputs, not recipe source files.
grep -Fq 'recipes/gui/orbutils/target' scripts/redox/build-orbutils-package.sh
grep -Fq 'build/$REDOX_ARCH/$REDOX_CONFIG/pkg' scripts/redox/build-orbutils-package.sh
grep -Fq 'package-archives.list' scripts/redox/build-orbutils-package.sh
! grep -Fq 'find "$recipe_dir"' scripts/redox/build-orbutils-package.sh
bash -n scripts/redox/build-orbutils-package.sh
grep -Fq 'Toolchain bootstrap: make prefix' scripts/redox/build-orbutils-package.sh
grep -Fq 'exec > >(tee -a "$log") 2>&1' scripts/redox/build-orbutils-package.sh
grep -Fq 'timeout-minutes: 360' .github/workflows/build-orbutils-package.yml
grep -Fq 'Recipe build: make r.orbutils' scripts/redox/build-orbutils-package.sh
grep -Fq 'PREFIX_BINARY=0' config/redox.env
grep -Fq 'Bootstrap pinned toolchain and compile branded OrbUtils' .github/workflows/build-orbutils-package.yml

# WS-10 package publication and guest acceptance are separate jobs. The
# consumer must verify the repository artifact and provision its own SSH fixture.
bash -n scripts/ci/install-ws10-guest-runtime-prerequisites.sh
python3 -m py_compile scripts/ci/aggregate-ws10-evidence.py
python3 tests/engineering/test_ws10_evidence_aggregation.py
grep -Fq 'package-repository:' .github/workflows/ws10-redox-sftp-guest.yml
grep -Fq 'guest-sftp:' .github/workflows/ws10-redox-sftp-guest.yml
grep -Fq 'needs: package-repository' .github/workflows/ws10-redox-sftp-guest.yml
grep -Fq 'actions/upload-artifact@v4' .github/workflows/ws10-redox-sftp-guest.yml
grep -Fq 'actions/download-artifact@v4' .github/workflows/ws10-redox-sftp-guest.yml
grep -Fq 'orun-sftp-package-repo-${{ github.run_id }}' .github/workflows/ws10-redox-sftp-guest.yml
grep -Fq 'sha256sum --check SHA256SUMS' .github/workflows/ws10-redox-sftp-guest.yml
grep -Fq 'scripts/redox/start-ws10-host-sftp-fixture.sh' <(sed -n '/  guest-sftp:/,$p' .github/workflows/ws10-redox-sftp-guest.yml)
grep -Fq 'install-ws10-guest-runtime-prerequisites.sh' .github/workflows/ws10-redox-sftp-guest.yml
grep -Fq 'Verify the downloaded base image' .github/workflows/ws10-redox-sftp-guest.yml
! grep -Fq 'Verify the downloaded base image' <(sed -n '/  package-repository:/,/  guest-sftp:/p' .github/workflows/ws10-redox-sftp-guest.yml)
grep -Fq 'if [[ -e "$path" ]]; then' .github/workflows/ws10-redox-sftp-guest.yml
! grep -Fq '[[ -e "$path" ]] && du -sh "$path"' .github/workflows/ws10-redox-sftp-guest.yml

# WS-10 run-level evidence aggregation must retain stage outcomes and redact secrets.
grep -Fq 'ws10-redox-sftp-evidence-${{ github.run_id }}' .github/workflows/ws10-redox-sftp-guest.yml
grep -Fq 'aggregate-ws10-evidence.py' .github/workflows/ws10-redox-sftp-guest.yml
grep -Fq 'needs: [host-sftp, package-repository, guest-sftp]' .github/workflows/ws10-redox-sftp-guest.yml
grep -Fq 'sudo chown "$(id -u):$(id -g)" .orun/evidence/host-integration/sshd.log' .github/workflows/ws10-redox-sftp-guest.yml
grep -Fq 'sshd=.orun/evidence/host-integration/sshd.log' .github/workflows/ws10-redox-sftp-guest.yml
