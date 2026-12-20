# Execution status

**As of:** 2026-12-20
**Branch:** `main`
**Governing rule:** reuse the accepted Redox image. Do not rebuild it without an explicit OS-image change and a manual Build Redox dispatch with a task-specific reason.

## Acceptance summary

| Area | State | Evidence / remaining work |
|---|---|---|
| Redox x86-64 desktop image | **Accepted** | Build Redox [#50477156823](https://github.com/zharia/orun/actions/runs/50477156823); SHA-256 `701dfc4e53060287d5362902577bb581e6349c2ba3c5d9dad54e40ee741da374`; kernel `24b4775f12f23b2fe3b86c31085fa1cc8edec52a`. |
| QEMU userspace and persistence | **Accepted** | Boot Verification [#50483152360](https://github.com/zharia/orun/actions/runs/50483152360). |
| Website build, browser QA and deployment | **Accepted** | Pages [#50420799641](https://github.com/zharia/orun/actions/runs/50420799641). |
| WS-10 host adapter / libssh2 | **Accepted** | Host acceptance [#50503235869](https://github.com/zharia/orun/actions/runs/50503235869) and refreshed acceptance [#50520901349](https://github.com/zharia/orun/actions/runs/50520901349); host OpenSSH contract, adapter cross-compilation for Redox and daemon configuration/secret tests passed. |
| WS-10 live Redox guest | **Accepted** | Full guest acceptance [#50527179252](https://github.com/zharia/orun/actions/runs/50527179252): 22/22 guest checks passed, including package repository signature/BLAKE3 verification, wrong-host-key rejection, authentication, symlink confinement, read/write, absolute and relative rename plus readbacks, truncate, append, unlink, mkdir and rmdir. Host OpenSSH protocol integration passed (1/1 stage; 3 Rust integration tests passed). Guest used existing image SHA-256 `701dfc4e53060287d5362902577bb581e6349c2ba3c5d9dad54e40ee741da374`, kernel `24b4775f12f23b2fe3b86c31085fa1cc8edec52a`; no OS rebuild. Final host acceptance [#50528342641](https://github.com/zharia/orun/actions/runs/50528342641) passed against the refreshed package pin. Post-promotion Engineering acceptance [#50528621069](https://github.com/zharia/orun/actions/runs/50528621069) exposed pre-existing rustfmt drift in the libssh2 transport and OpenSSH tests; both files were formatted in commits `03c0a3f44e2df92970e02efa4e8a97994baf2e79` and `3bfb538851e21a7b264b95c893e79ac301365944`. The package pin now targets the latter. Basic [#50528760826](https://github.com/zharia/orun/actions/runs/50528760826) and host acceptance [#50528760786](https://github.com/zharia/orun/actions/runs/50528760786) passed on the corrected revision. Basic Testing [#50528342649](https://github.com/zharia/orun/actions/runs/50528342649) passed after applying rustfmt and refreshing the immutable source pin to `3bfb538851e21a7b264b95c893e79ac301365944`. |
| Compact guest cache (TD-012) | **Deterministic cache seeded; exact-key proof pending** | The corrected OrbUtils package run [#50555390748](https://github.com/zharia/orun/actions/runs/50555390748) restored the prior cache via fallback and successfully saved the stable fingerprint key `redox-build-v2-Linux-5d4a88c1247ef5d4ef01a2c422ac8b3925ad4a27c65a35f5329922f2392434bc`. A second unchanged run must prove an exact-key hit. No OS image rebuild. |
| Signing-key cache mitigation (TD-013) | **Legacy cache purge completed; owner disposition open** | Migration [#50509069762](https://github.com/zharia/orun/actions/runs/50509069762) removed both private and public key files before compact save and purged one legacy broad cache. Historical copies remain potentially exposed; owner/security review must decide trust-root rotation. |
| Build provenance (TD-010) | **Partially complete** | Image checksum, Redox/kernel revisions and core toolchain provenance are verified; complete package/container manifest, provider runner identity and transitive Cookbook SBOM remain open. |
| M0 governance/licensing | **Owner decision required** | Licence/contribution model and residual security-risk disposition remain unapproved. |
| M2–M7 | **Planned, not implemented** | Identity, persistence/recovery, secure migration, detachable seats, decentralised placement and live-migration research remain later phases. |

## Canonical image baseline

- Producer: [Build Redox #50477156823](https://github.com/zharia/orun/actions/runs/50477156823).
- Redox source: `099f7e44f8a2c97f491c6de1acb9621e9c9db035`.
- Kernel source: `24b4775f12f23b2fe3b86c31085fa1cc8edec52a`.
- SHA-256: `701dfc4e53060287d5362902577bb581e6349c2ba3c5d9dad54e40ee741da374`.
- Boot/persistence proof: [#50483152360](https://github.com/zharia/orun/actions/runs/50483152360).

**Important image fact:** the Build Redox log records `orun-sftp-daemon` in the image package manifest and shows it extracted into the desktop image. The package is part of the accepted image's dependency graph. Do not uninstall it in the disposable guest: pinned pkgutils resolves reverse dependencies and may plan to remove a large part of the desktop. The verifier does not create a fake sysroot: pinned pkgutils commands operate on the guest root. Instead it temporarily disables the Cloudflare-protected default repository, tests the locally served signed WS-10 repository and updates only the existing `orun-sftp-daemon` package in the guest database with `pkg --curl --yes update orun-sftp-daemon`. It compares installed package-state BLAKE3 with signed repository metadata, verifies registration and binary presence, then restores the default repository. The accepted image is reused; do not remove the daemon or rebuild the OS.

## WS-10 — live guest acceptance

Guest [#50518735015](https://github.com/zharia/orun/actions/runs/50518735015) passed accepted-image verification, package build/publication, libssh2 source-flag verification and host OpenSSH transport acceptance. The revised package update path reached the signed package TOML and retrieved its BLAKE3 hash, but the verifier rejected it because terminal control sequences and prompt redraws meant the field did not begin a clean line. This was a verifier parsing defect, not a repository/signature/download failure. The parser has been corrected to strip ANSI CSI/OSC sequences and match the TOML key without depending on serial-console line boundaries. A regression fixture exercises ANSI OSC/CSI-wrapped TOML output; Basic [#50519496584](https://github.com/zharia/orun/actions/runs/50519496584) passed. Guest [#50519550293](https://github.com/zharia/orun/actions/runs/50519550293) then completed package publication, host OpenSSH transport, local signed-repository cURL update and entered live scheme checks. The package metadata hash was printed and the wrong-host-key path logged an explicit rejection. The guest filesystem matrix recorded seven failures: `ls -ld` returned non-zero after printing a symlink because it also attempted unsupported readlink; absolute and relative `mv` failed before the existing `frenameat` diagnostics appeared; `mkdir` returned EINVAL and the following `rmdir` consequently saw no directory. The implementation now handles the descriptor-based `Frename` operation, the symlink test uses `test -L`, and MKDIR/FRENAME diagnostics expose the next server/backend response. The corrected guest run [#50520925226](https://github.com/zharia/orun/actions/runs/50520925226) is restoring the compact cache before package publication and live acceptance. The current package source pin is `c7cd05f9cf0a9290800aad37ee771e11ea99d425`; Basic Testing [#50520955127](https://github.com/zharia/orun/actions/runs/50520955127) passed. No OS image rebuild. No OS image rebuild.

The current verifier:
- confirms the accepted image already contains `orun-sftp-daemon`;
- configures the locally served, signed WS-10 repository and moves the image's Cloudflare-protected `50_redox` source out of pkgutils' active repository directory for the duration of the test;
- runs `pkg test`, then `pkg --curl --yes update orun-sftp-daemon` against the existing guest package database (Redox pkgutils operates on the guest root; changing the shell working directory does not create an isolated sysroot);
- rejects explicit transaction errors even when pkg-cli returns zero;
- compares the installed package database BLAKE3 with the signed repository package TOML;
- verifies package registration and the installed binary, then restores the default repository configuration before transport/security/filesystem acceptance.

This avoids the Cloudflare challenge without weakening signature verification or changing the accepted OS image. It updates only the target SFTP package; the verifier does not remove the daemon or attempt a desktop dependency cascade. Guest [#50518735015](https://github.com/zharia/orun/actions/runs/50518735015) completed with failure at the metadata parser after the guest successfully downloaded and printed signed package TOML containing a BLAKE3 value. The parser now normalises ANSI terminal control sequences and matches `blake3` independent of prompt redraws. The package update's installed-hash comparison, wrong-host-key rejection, authenticated scheme registration and full live guest filesystem matrix remain unverified pending rerun. The accepted OS image has not been rebuilt.
## TD-012 — compact cache

The previous migration [#50509069762](https://github.com/zharia/orun/actions/runs/50509069762) saved a ~2.9 GB compact archive; [#50509361411](https://github.com/zharia/orun/actions/runs/50509361411) restored it by restore-key, not exact key. The follow-up audit identified commit-scoped keys and an uncached host Podman image as the remaining bootstrap causes.

The guest workflow now uses a v2 cache key derived from `config/redox.env`, Redox build scripts, Cookbook recipes/patches and Cargo lockfiles, independent of `github.sha`. The previous compact key prefix remains a one-time migration fallback. The host `redox-base` OCI image is exported to `.cache/redox/build/podman/redox-base.oci.tar`, checksummed, restored after Podman installation and included in the compact cache manifest. The final Redox disk image is excluded from the cache and remains downloaded from the accepted Build Redox artifact after SHA-256 and kernel-provenance verification.

The guest workflow does not invoke `scripts/redox/build.sh`; Build Redox remains manual-dispatch-only. The v2 seed run [#50530619615](https://github.com/zharia/orun/actions/runs/50530619615) was cancelled by the user before completing package publication. It had restored its cache path, installed prerequisites and resolved/checksum/kernel-verified the existing image. Its partial compiler work was discarded; the next WS-10 run must seed the compact cache. The superseded SHA-keyed run [#50528621057](https://github.com/zharia/orun/actions/runs/50528621057) was cancelled. Basic Testing [#50530619530](https://github.com/zharia/orun/actions/runs/50530619530) and Integration Testing [#50530619512](https://github.com/zharia/orun/actions/runs/50530619512) pass. TD-012 remains open until the v2 cache is saved and a subsequent guest run proves `cache-hit=true` on the exact fingerprint. No OS rebuild.

## Cross-cutting open work

- **M0 / TD-001:** owner decision on licence and contribution governance.
- **M0 / TD-005:** owner/security review and explicit residual-risk disposition.
- **TD-010:** complete package/container provenance, real collector evidence, runner identity, transitive Cookbook SBOM and clean supported local-host reproduction.
- **M2 / TD-002:** machine identity authority, key custody, lifecycle, clone/delegation and recovery.
- **M3 / TD-003:** state ownership, durable snapshots, integrity/versioning and interrupted restore recovery.
- **M4 / TD-004 / TD-007:** host admission, authority store, monotonic epochs, durable migration journal, fencing and fault-injected recovery.
- **M5:** detachable terminal/GUI seats and device ownership independent of machine identity.
- **M6:** peer discovery, trust and policy-controlled decentralised placement.
- **M7:** live-migration feasibility report, consistency envelope and explicit go/no-go gate.
- **TD-013:** owner/security disposition on potential historical signing-key exposure and trust-root rotation; production repository key bootstrap must be authenticated and pinned.


## WS-10 workflow decomposition

The package publication stage has been extracted to `scripts/redox/build-sftp-package-repository.sh`. It consumes the prepared pinned Redox checkout, builds the SFTP package and recursive dependencies, validates the signed repository contents, creates SHA256SUMS and stages a standalone artifact directory. The workflow delegates to this script. This reduces YAML complexity and creates an independently executable boundary without changing the accepted guest image. Host acceptance is independent, and package publication now feeds a separate guest-sftp consumer through a checksummed artifact hand-off. The diagnostics/evidence aggregation boundary is now implemented by a fourth evidence job; the full producer/consumer/evidence graph still requires live Actions validation. Basic CI includes shell syntax and non-OS-build regression guards. The v2 cache seed run remains independent and must complete before exact-key cache acceptance can be claimed.


## M8 — incremental Redox branding implementation (2026-12-19)

**State: implementation underway; accepted guest image unchanged.**

The first host-only implementation slice is committed to `main`:

- `config/branding/brand.json` defines the approved canonical palette and records Orun Navy as a proposed derived token rather than silently promoting it.
- `config/branding/layers.json` defines the initial L1 identity-bundle and L2 filesystem-overlay dependency graph.
- `config/branding/overlay/README.md` establishes a narrow, data-only distribution overlay boundary. It is intentionally not yet an installable guest payload.
- `scripts/redox/branding.py` validates the machine-readable identity and layer graph and computes deterministic SHA-256 fingerprints from each layer's declared file inputs and dependency fingerprints.
- `scripts/redox/branding-cache.py` seals artifact inventories atomically and verifies the exact layer fingerprint, complete file inventory and SHA-256 hashes before a cache can be trusted.
- `tests/engineering/test_branding.py` and `tests/engineering/test_branding_cache.py` cover manifest validity, stable fingerprints, dependency-cycle rejection, exact artifact verification, tamper/extra-file rejection, symlink rejection and host-only invocation. Basic CI runs both suites.

This slice does not prepare the Redox checkout, invoke Podman/Make/QEMU, change host configuration, write to the guest image or alter package trust. It does not yet implement verified cache storage/restoration, asset packaging, overlay application, OrbUtils patches or image composition. The L1/L2 graph is a fingerprinting foundation, not evidence that those layers have been built or cached.

**Validation status:** Basic Testing [#50534568179](https://github.com/zharia/orun/actions/runs/50534568179), Engineering acceptance [#50534568165](https://github.com/zharia/orun/actions/runs/50534568165) and Integration Testing [#50534447109](https://github.com/zharia/orun/actions/runs/50534447109) passed for the initial slice. After adding the cache-integrity primitive and its tests, Basic Testing [#50534685189](https://github.com/zharia/orun/actions/runs/50534685189) and Integration Testing [#50534685160](https://github.com/zharia/orun/actions/runs/50534685160) passed. The initial Basic Testing attempt [#50534483634](https://github.com/zharia/orun/actions/runs/50534483634) correctly caught trailing whitespace in the M8 specification; that was corrected before the successful run.

**Next implementation boundary:** complete manifest/cache integrity tests and an isolated L1 asset-bundle builder before introducing any guest filesystem mutation. The wallpaper must be an actual approved asset with provenance; no placeholder will be installed.


## WS-10 decomposition — host acceptance extracted (2026-12-19)

The host OpenSSH transport contract now runs in an independent GitHub Actions job, concurrently with the package-publication/guest workflow. Fixture provisioning moved to scripts/redox/start-ws10-host-sftp-fixture.sh, with explicit prerequisite and runner-account checks, root-owned chroot boundaries, test-only credentials, generated host keys, a validated sshd configuration and a bounded readiness probe. The job runs only the manifest's host-integration stage, normalises protocol evidence and uploads a separate host evidence artifact. The former in-job host fixture and acceptance steps were removed, eliminating duplicated runner state and preventing guest acceptance from depending on host-job processes. Basic CI now checks the script syntax and workflow boundary. This is the second decomposition increment; guest acceptance and diagnostics remain coupled to package publication and are the next boundary. The existing accepted Redox image remains immutable and is not rebuilt.


## M8 — L1 asset bundle and L2 overlay composition (2026-12-19)

**State: implemented as isolated host-side build stages; no branded image accepted.**

- `scripts/redox/generate-wallpaper.py` creates original deterministic 1920×1080 RGB PNG artwork using only the Python standard library. The artwork is Deep Azure-dyed figured timber throughout, with near-black blue recesses and richer Azure ridges; it contains no brown substrate or separate horizon panel. No external image licence is involved.
- `scripts/redox/branding.py build-assets --output <directory>` builds an L1 bundle outside the source checkout. It emits the wallpaper, canonical `brand.json` and `asset-manifest.json` with SHA-256 hashes, dimensions, generator version and generator/input provenance. It refuses non-empty output directories.
- `config/branding/overlay/overlay.json` defines the only permitted L2 payload paths, intended owner/group and restrictive 0644 mode.
- `scripts/redox/compose-branding-overlay.py` verifies every L1 asset against its manifest and composes a separate L2 tree. It rejects symlinks, unsafe paths, undeclared sources and unsafe modes. It records hashes, sizes, owner/group/mode and source manifest identity. It does not chown, write to host system paths or merge into a Redox image.
- The L1/L2 dependency graph now fingerprints the generator, overlay mapping and composition code. Tests cover deterministic output, dimensions, provenance, staged paths/modes, checksum tampering and refusal to overwrite non-empty destinations.

**Activation limitation:** OrbUtils currently uses `/usr/share/ui/background.jpg` as its system fallback. The generated PNG is staged at `/usr/share/ui/background.png`; this alone does not activate it as the desktop default. A pinned OrbUtils change must explicitly support that PNG fallback or install a correctly encoded JPEG at the existing fallback path. The documentation now states this limitation rather than claiming the wallpaper is visible.

**Safety:** no Redox checkout preparation, Podman/Make/QEMU invocation, OS-image rebuild, host configuration change or accepted-image mutation was performed.

**Validation:** Basic Testing [#50535230623](https://github.com/zharia/orun/actions/runs/50535230623) and Engineering acceptance [#50535230577](https://github.com/zharia/orun/actions/runs/50535230577) passed on the corrected L1/L2 implementation. The suite first caught a composition-manifest serialization defect (a literal backslash-n after the JSON object); the writer was corrected in commit `dc23d5c779751c63c6bedafad0f2e15846321801` and the full suite then passed. No OS image build was triggered.


## WS-10 decomposition — package publication and guest acceptance separated (2026-12-19)

The third boundary is implemented. The former combined job is now `package-repository` plus a dependent `guest-sftp` consumer. The producer retains pinned Cookbook preparation, compact cache restore/save, package-container reuse, recursive package compilation, repository completeness validation, SHA256SUMS generation and signed repository upload. The consumer downloads the run-scoped repository artifact and verifies the manifest before use. Base-image selection, artifact download, checksum and pinned-kernel verification now belong to the consumer; the guest runtime has no Cookbook, Podman or Rust package-build dependency. The consumer creates only its QEMU workspace, starts its own chrooted SSH fixture, serves the downloaded repository, runs the guest acceptance and uploads guest diagnostics. This also repairs the fixture dependency inadvertently removed when host acceptance was extracted: the guest now provisions its own SSH endpoint instead of relying on another job's ephemeral runner. Package-build diagnostics are retained in a separate artifact. Basic CI guards job dependency, artifact hand-off, checksum verification, guest fixture provisioning and the no-image-builder invariant. Live guest execution is still required to validate the new artifact boundary. No OS rebuild.


## M8 L3 — OrbUtils package preparation

The Redox preparation script now pins the Cookbook OrbUtils source to `8ac499e054924b3445effe2c26ef4245b91e99cb` and injects the Orun launcher/login palette and PNG wallpaper fallback patch after Cookbook environment initialisation. L1 emits both wallpaper and login artwork; L2 stages both exact consumer paths. A regression test covers source pinning, patch placement and idempotence. Basic CI now runs that test.

The patch has not yet been proven by an actual Cookbook package compilation. The accepted Redox image remains unchanged (`701dfc4e53060287d5362902577bb581e6349c2ba3c5d9dad54e40ee741da374`). Package compilation, QEMU rendering, input/focus/authentication smoke tests and full image acceptance remain mandatory before promotion.


## WS-10 decomposition — consolidated evidence boundary (2026-12-19)

The fourth decomposition increment is implemented on `main`. A dedicated `evidence` job runs after the independent host transport, package-repository producer and guest consumer jobs, including when an upstream stage fails or is skipped. It downloads each run-scoped evidence artifact independently with best-effort handling, consolidates the files through `engineering/diagnostics/collect.py`, records the three upstream job conclusions in `ws10-run-summary.json`, writes a GitHub Actions summary and uploads one 30-day run-level evidence artifact. Missing stage artifacts are recorded rather than silently treated as successful.

The evidence collector's authorization redaction was strengthened: `Authorization: Bearer <token>` is now removed as a complete value, rather than leaving the bearer scheme and credential tail in the output. The new synthetic regression test exercises successful and failed stage outcomes, missing inputs, sensitive-name exclusion, binary capture preservation and bearer-token redaction. Basic CI now compiles and executes the aggregator test and statically guards the evidence job dependency, script and artifact name.

The cache-seed run #50530619615 was cancelled by the user. This does not alter the accepted Redox image. The next WS-10 run is expected to populate the compact cache while validating the producer → guest consumer → evidence chain. Live end-to-end validation and inspection of the consolidated artifact remain pending. No OS rebuild; the guest continues to download and verify the existing compatible image.


## M8 L3 — incremental package input integrity

The L3 layer now has an independently addressable fingerprint. The branding CLI accepts
`--layer L3`; the layer manifest records the package recipe patcher and its regression
test as direct inputs, with L1/L2 as dependencies. The L1 output inventory explicitly
includes both desktop wallpaper and login artwork. The Redox build cache fingerprint also
includes the OrbUtils recipe patcher, so changing its recipe transformation invalidates
cached build state rather than silently reusing an older themed package.

The OrbUtils regression test parses the generated recipe as TOML, verifies the immutable
source revision, executes the embedded source transformation against fixtures matching
the pinned upstream files, checks the expected palette and wallpaper fallback, and reruns
the transformation to verify idempotence. Basic CI runs this test.

Package compilation and QEMU guest rendering are still not claimed. The accepted image
checksum remains unchanged.


The first expanded TOML/source-fixture regression run exposed a quoting defect: a nested
triple-quoted Python replacement prematurely terminated the Cookbook recipe's TOML
multiline string. The embedded replacement now uses newline-escaped adjacent strings;
the regression test parses the complete patched recipe with Python's TOML parser before
executing the source patch. A fresh Basic Testing run is pending on the correction.


## M8 — isolated OrbUtils package build boundary (2026-12-19)

The package-only path is now implemented separately from full image construction. Redox's documented single-recipe target is `make r.orbutils`; the manual-only **Build OrbUtils package** workflow calls this target through `scripts/redox/build-orbutils-package.sh`. The script requires a non-blank package-build reason, reuses the pinned Redox preparation path and rootless Podman build environment, records the build log and hashes produced package archives, and fails if no package archive is emitted. It does not call `make all`, `make image`, or the full image builder. The workflow cache excludes the accepted disk image.

Basic CI now checks the package build script's shell syntax, the exact single-recipe target, explicit authorisation, the no-image-build invariant and the manual-only workflow boundary. The complete design, evidence and remaining gates are recorded in [M8 execution addendum](plan/M8_EXECUTION_ADDENDUM_2026-12-19.md).

The first expanded OrbUtils recipe regression run (#50536946487) caught a TOML-invalid backslash in its shell-variable fixture; the fixture has been corrected to preserve the literal Cookbook variable and to parse the generated recipe before executing the embedded source patch. The source patch itself was not implicated. Engineering acceptance run #50536946475 separately failed `acceptance-framework-tests` while its documentation-links check passed; that failure is not yet resolved.

**Not yet demonstrated:** a successful package compilation, QEMU rendering, keyboard/login functional checks or branded guest acceptance. The new manual package workflow has not yet been dispatched. The accepted image SHA-256 remains `701dfc4e53060287d5362902577bb581e6349c2ba3c5d9dad54e40ee741da374`; no OS image rebuild or replacement was performed.


## WS-10 live workflow validation — evidence and corrective findings (2026-12-19)

The new run-level evidence job has been exercised live. Run [#50536674545](https://github.com/zharia/orun/actions/runs/50536674545) completed the evidence stage successfully despite host/package failures and a skipped guest; it downloaded the available stage artifacts, recorded each upstream conclusion, noted the missing guest evidence and uploaded the consolidated artifact. Run [#50536853330](https://github.com/zharia/orun/actions/runs/50536853330) then confirmed that the host acceptance test itself passed, but its diagnostics collector could not read the root-owned `/tmp/orun-ws10-sshd.log`. The workflow now copies that log into the runner-owned evidence tree before collection; the host job passed in [#50537059925](https://github.com/zharia/orun/actions/runs/50537059925).

The first package attempts exposed two independent workflow issues: an OrbUtils patcher quoting defect in the current main checkout, and a cache-footprint loop that returned failure when no SFTP dependency target directories existed in the restored cache. The quoting and its regression fixture were corrected; the cache loop now tests for each path before calling `du`. In [#50537059925](https://github.com/zharia/orun/actions/runs/50537059925), cache reporting, Redox checkout preparation and lockfile enforcement have passed; the SFTP package/recursive-dependency build is still in progress. The guest consumer will run only after the signed package repository artifact is published.

The aggregator's synthetic regression test covers missing artifacts, upstream failure/skipped outcomes, sensitive filename exclusion, binary capture preservation and complete bearer authorization redaction. Basic Testing [#50537368846](https://github.com/zharia/orun/actions/runs/50537368846) passed after the independent OrbUtils regression fixture and import defects were corrected; this run includes the aggregator test. Integration Testing [#50537251821](https://github.com/zharia/orun/actions/runs/50537251821) also passed. Do not claim the full producer → guest consumer → evidence graph accepted until the current live run completes and its consolidated artifact is inspected. The accepted Redox image remains unchanged; no OS rebuild.


### M8 package-only hardening follow-up (2026-12-19)

Code review found that the first isolated package path inherited image-assembly FUSE prerequisites and did not explicitly bootstrap the Redox build container on a cold cache. Both defects are corrected: package preparation bypasses host FUSE checks only under `ORUN_PACKAGE_ONLY=1`; a cold cache builds the documented `build/container.tag` target, while a warm cache reuses `container_touch`; the persistent container toolchain is checked before the single `r.orbutils` recipe target. The package workflow fingerprint now includes preparation logic, and Basic CI guards these invariants. See the [M8 execution addendum](plan/M8_EXECUTION_ADDENDUM_2026-12-19.md).

Basic Testing [#50537368846](https://github.com/zharia/orun/actions/runs/50537368846) and Engineering acceptance [#50537362940](https://github.com/zharia/orun/actions/runs/50537362940) passed on the previous package-boundary revision. New runs are triggered by the hardening commits. Package compilation remains unexecuted; no OS image build was invoked and the accepted image hash remains unchanged.


### M8 Cookbook archive discovery correction (2026-12-19)

The isolated OrbUtils build path has been corrected after checking the Redox Cookbook output layout. The package script now inventories `recipes/gui/orbutils/target/` (including `stage.pkgar`) and `build/$ARCH/$CONFIG/pkg/`, rather than searching the recipe source directory. It writes an archive inventory and SHA-256 manifest, and the workflow uploads both output locations. Basic CI guards the paths and script syntax. See the [M8 execution addendum](plan/M8_EXECUTION_ADDENDUM_2026-12-19.md).

Engineering acceptance [#50537585000](https://github.com/zharia/orun/actions/runs/50537585000) and Basic Testing [#50537584967](https://github.com/zharia/orun/actions/runs/50537584967) passed on the package-preparation hardening revision. The manual package run [#50537851496](https://github.com/zharia/orun/actions/runs/50537851496) was started against that earlier revision; it cannot validate the archive-path correction. Fresh Basic Testing [#50538317009](https://github.com/zharia/orun/actions/runs/50538317009), Engineering acceptance [#50538316902](https://github.com/zharia/orun/actions/runs/50538316902), and related integration checks are queued/in progress on the correction. No package build success is yet claimed for the corrected path. No OS image build was invoked; accepted image SHA-256 remains `701dfc4e53060287d5362902577bb581e6349c2ba3c5d9dad54e40ee741da374`.

### M8 package run — cold-cache toolchain diagnosis (2026-12-19)

Inspection of job logs for [#50537851496](https://github.com/zharia/orun/actions/runs/50537851496/job/155938708376) established the cause of the apparent full-system build. The job did **not** assemble the OS image, but upstream Redox's `r.%` Make rule depends on `prefix` and Cookbook/fstools. Our pinned configuration sets `PREFIX_BINARY=0` and `REPO_BINARY=0` because the hosted runner receives HTTP 403 from the upstream static binary/toolchain host. With no restored build cache, the prefix must be compiled from source (binutils/GCC/LLVM/relibc), and recipe dependencies are fetched/built from source. The log shows host binutils-gdb, gcc13, llvm21 and relibc being fetched/cooked. This explains the lengthy compilation; it is cross-toolchain/package dependency work, not a full Redox image build.

The package script now makes `make prefix` an explicit, logged phase before `make r.orbutils`. The workflow title and job/step names now disclose toolchain bootstrap. Basic CI checks these boundaries and the selected source-build mode. The build cache includes the prefix tree; after a successful cache seed, later package builds should reuse it. The run that exposed this behaviour predates the explicit phase split. No full image target was invoked; accepted image SHA-256 remains `701dfc4e53060287d5362902577bb581e6349c2ba3c5d9dad54e40ee741da374`.

Optimisation remains open: find a dependable route to pinned upstream prebuilt toolchain artefacts, or continue with the verified source-built prefix and persistent cache. Do not substitute unverified binaries or rebuild the OS image as a workaround.

### M8 follow-up — build evidence and runner budget (2026-12-19)

The package build attempt #50537851496 remains in progress and the latest job log shows GCC's Redox-targeted libgcc compilation, not OrbUtils itself. No package archive or successful package build has yet been confirmed. The latest completed validation on revision `f5b33b509d33a8b38dc7c8c64bcd06edce48e90f` is green: Basic Testing #50540372127 and Engineering acceptance #50540372122. WS-10 host acceptance #50540313527 passed on its earlier implementation revision.

The package script now captures its entire execution from before prerequisite checks, checkout preparation and container bootstrap through prefix and OrbUtils compilation. Previously, only the final make block was guaranteed to be in build.log. The workflow timeout has been raised from 180 to 360 minutes to accommodate the one-time source-built toolchain prefix on a cold cache. CI guards both changes. They apply to future package runs; the active attempt predates them. Package compilation, archive checksums, cache seeding and guest-level acceptance remain outstanding. No OS image target was invoked and the accepted image SHA-256 remains `701dfc4e53060287d5362902577bb581e6349c2ba3c5d9dad54e40ee741da374`.


### M8 live build reconciliation — 2026-12-19 21:30 UTC

A fresh inspection confirms that manual package run [#50537851496](https://github.com/zharia/orun/actions/runs/50537851496) is still reported as in progress. Its active step remains the isolated OrbUtils compile; the latest retrievable compiler output is timestamped 21:13:41 UTC and is still compiling GCC's Redox-targeted libgcc. No package archive, checksum manifest, build-evidence upload or cache-save step has been observed. The run was started from commit `bafcfd52151dcdc8e6c65a655fd11f3c7f9def90`, before the final archive-discovery and six-hour timeout changes on `main`. Its workflow revision had a 180-minute timeout. Treat it as an older cache-seed attempt, not validation of the current package script.

The current `main` implementation captures the complete bootstrap/build transcript, explicitly separates `make prefix` from `make r.orbutils`, discovers archives from Cookbook's recipe target and configuration package output directories, and allows a six-hour first seed. A fresh manual dispatch with an explicit build reason is still required to validate that revision. The available GitHub connection in this work session exposes run inspection and logs but not the workflow-dispatch write operation; no substitute push trigger was introduced because it would bypass the workflow's explicit authorisation input.

The earlier `acceptance-framework-tests` failure in [#50536946475](https://github.com/zharia/orun/actions/runs/50536946475) is superseded by a later green Engineering acceptance run [#50540372122](https://github.com/zharia/orun/actions/runs/50540372122). Integration Testing [#50541843170](https://github.com/zharia/orun/actions/runs/50541843170) also passed on its recorded revision. Basic Testing [#50541869344](https://github.com/zharia/orun/actions/runs/50541869344) and Engineering acceptance [#50541869323](https://github.com/zharia/orun/actions/runs/50541869323) for the latest M8 documentation revision were still pending at inspection. Do not infer those pending runs passed.

No branded OrbUtils package or guest visual/functional acceptance is claimed. The accepted image SHA-256 remains `701dfc4e53060287d5362902577bb581e6349c2ba3c5d9dad54e40ee741da374`; no image build was invoked and the image was not modified.


### M8 package build completion and evidence audit — 2026-12-20

The earlier status above is superseded by the completed manual package run [#50537851496](https://github.com/zharia/orun/actions/runs/50537851496). All ten job steps passed, including pinned preparation, isolated `make r.orbutils`, package evidence, cache save and artifact upload. Cookbook produced `stage.pkgar` (14,931,222 bytes); the artifact's `package-archives.sha256` digest matches the extracted archive byte-for-byte: `1f73153e50d2eaf79a6ff1409d62a9918a4d3641cd0fb906f02626f857135feb`. Artifact `orun-branded-orbutils-50537851496` (ID `17334871641`, 204,188,247 bytes, 726 files) also contains the complete build transcript and pinned provenance (`REDOX_REVISION=099f7e44f8a2c97f491c6de1acb9621e9c9db035`, `ORBUTILS_REVISION=8ac499e054924b3445effe2c26ef4245b91e99cb`). The workflow saved cache key `redox-build-v2-Linux-1160a2f144da6aabcef4ac6f094b03f4f917040760d2ea91ede4563aa1371aea-50537851496-1` (5,379,376,455 bytes transferred). This is a successful cache seed, not yet proof of an exact-key restore on a later run.

Independent artifact inspection exposed a portability defect in `package-archives.list` and `package-archives.sha256`: they contained runner-specific absolute paths. The current script now records paths relative to the pinned Cookbook checkout and computes hashes from that checkout root. Added `tests/engineering/test_orbutils_package_evidence.py` to guard relative inventory and checksum paths. This correction is committed to `main` as `470a5a208045691a9961a5fea5374e6786f7e231` (script) and `fe058a26fbb73f19f7036ba772239c4ebe863f1c` (regression test); CI validation for these commits is pending at the time of this entry.

Basic Testing [#50542388145](https://github.com/zharia/orun/actions/runs/50542388145) and Engineering acceptance [#50542388158](https://github.com/zharia/orun/actions/runs/50542388158) passed on documentation revision `1f79bec2223f89f2787fdac087feaa64455377ad`. The accepted Redox disk image remains byte-for-byte outside this package workflow: its recorded SHA-256 is `701dfc4e53060287d5362902577bb581e6349c2ba3c5d9dad54e40ee741da374`; no image target or QEMU guest acceptance was invoked. Remaining M8 gates: verify the portable evidence correction in CI, prove exact-key cache reuse on a subsequent build, apply L2/L3 composition only to a disposable candidate, then perform QEMU visual/functional acceptance and rollback verification. Do not rebuild or replace the accepted image as a shortcut.


### M8 acceptance timeout correction and disposable candidate pipeline — 2026-12-20

A fresh Engineering acceptance run [#50551769021](https://github.com/zharia/orun/actions/runs/50551769021) exposed a harness timeout rather than a product failure: the always-run Python acceptance suite exceeded its 30-second manifest limit while executing the L1 tamper-rejection test; the evidence log shows 18 preceding tests passed. Raised `acceptance-framework-tests` to 120 seconds and added a regression assertion in `tests/engineering/test_acceptance.py` requiring at least that timeout. Engineering acceptance [#50552655781](https://github.com/zharia/orun/actions/runs/50552655781) passed on the correction revision. Integration Testing [#50552661840](https://github.com/zharia/orun/actions/runs/50552661840) also passed on the immediately subsequent test revision. Basic Testing for that exact test revision was cancelled by a following commit; a later Basic run is required for final acceptance.

The Engineering acceptance workflow now has a dedicated host-only staging step for a disposable L1/L2 candidate. It builds the L1 bundle, composes L2, verifies exact L1-manifest binding plus every L2 file's SHA-256 and mode, writes a candidate manifest, and uploads the staged tree as a separate artifact. The candidate manifest explicitly states that no image is included and no image composition has occurred. This advances the asset/overlay work without touching the accepted image or invoking Redox image targets. Workflow validation and candidate artifact publication are pending on the latest revision.

Commits: `8ed5d4810b53b85ceb4d60915839e770d70258ac` (120-second timeout), `d20650e9285d0bf3c1126b87b1fea1018aefb458` (timeout regression test), `5b67035d59d80a2a603ae9d72d75c72ad491859a` (candidate artifact stage), `01136bb76f4a7660a5fff36175ccacd1908042de` (candidate manifest newline serialization), and `c7852879fccabe283ed69566914b6e15068a8e42` (M8 plan update). Exact-key Redox cache restore remains unproven because this session's GitHub connection exposes no workflow-dispatch operation; the manual authorization boundary has not been weakened. QEMU visual/functional acceptance and rollback verification remain open. Accepted image SHA-256 remains `701dfc4e53060287d5362902577bb581e6349c2ba3c5d9dad54e40ee741da374`; no OS image build or image modification was performed.


### M8 disposable candidate verified — 2026-12-20

The latest Engineering acceptance workflow [#50552777262](https://github.com/zharia/orun/actions/runs/50552777262) passed, including the full fast acceptance manifest, the new L1/L2 candidate staging step and artifact upload. Basic Testing [#50552777241](https://github.com/zharia/orun/actions/runs/50552777241) also passed on the same revision `e713ebbb8a659d9b137bfd036627a7928ab5786a`. The 120-second acceptance-suite timeout correction and its regression assertion are therefore validated.

Downloaded and independently audited candidate artifact `orun-disposable-branding-candidate-50552777262` (ID `17336175732`; 1,144,441 bytes; nine files). It contains three L1 assets and three L2 payload files. Verified the L2 manifest binds the exact L1 manifest hash; each L2 file's recorded SHA-256 matches its bytes and each staged mode is `0644`. Candidate ZIP SHA-256: `b943796e77bca80e90812a6505f9d549c914641687e9cdbb115dc086a414b4b1`. Candidate manifest states `staged-not-installed`, `image_included=false`, and `image_composition_performed=false`. The host-side disposable L1/L2 candidate stage is complete and evidenced.

Still outstanding: exact-key Redox package-cache restore proof (requires a fresh authorised manual package-workflow dispatch; no dispatch action is exposed by the connected GitHub interface), composition against a disposable Redox base image, QEMU visual/functional acceptance, guest operational/security acceptance and rollback verification. No full OS build was run and no accepted image was changed. Baseline image SHA-256 remains `701dfc4e53060287d5362902577bb581e6349c2ba3c5d9dad54e40ee741da374`.
\n\n### M8 OrbUtils patch source-format defect corrected — 2026-12-20

Reviewing the generated source patch (rather than relying only on its fixture assertions) exposed a defect in the L3 wallpaper fallback transformation: the replacement string contained escaped backslash-n text, which would have been written literally into `orbutils/src/background/main.rs` instead of producing valid Rust statements on separate lines. The previous test only checked for the two path strings and missed this malformed output. Fixed the patch to emit actual newlines and use fully qualified `std::path::Path::new(name).is_file()`; expanded `tests/engineering/test_orbutils_recipe_patch.py` to assert the exact multiline output and absence of literal backslash-n sequences, while retaining idempotence coverage. Commits: `322c557d2bd42a64a90a65667572d4daf895ffe9`, `063ec59cd544ba34a38281a9817712a801db9de2`, `f0a83461bc1d461fddabd4aba791b824c90693dc`, `9539db2ebfeb81647620259e3ef20f1906bdc3e0`, `36e6a0193db4d7fed5fab506db7efadb3e3e9851`. Basic Testing and Integration Testing are pending on the latest revision; the earlier CI runs were superseded during successive test corrections. A real package build remains the authoritative compile check and has not been repeated. No OS image build or accepted-image modification was performed.


The subsequent CI failure identified a TOML/Python escaping interaction in the embedded source patch: TOML consumed `\n` before Python parsed the heredoc, producing invalid Python. Doubled the backslashes in the recipe patch template so the generated build script retains valid Python escape sequences and ultimately writes real Rust line breaks. Basic Testing [#50553382410](https://github.com/zharia/orun/actions/runs/50553382410) and Integration Testing [#50553382389](https://github.com/zharia/orun/actions/runs/50553382389) passed on `6c621aa5c0a34415602bfaf5ce222a708457e1c0`. Engineering acceptance has not yet rerun on that revision. The pinned OrbUtils package compilation and cache-hit proof remain open; no OS build was run and the accepted image was not modified.


### L2 overlay path-confinement hardening — 2026-12-20

The overlay composer previously rejected a symlink at the final asset filename but did not reject symlinks in parent directories. A crafted L1 bundle could therefore redirect asset reads outside the bundle. Added component-wise symlink rejection for the manifest and all asset paths, structural checks for a non-empty asset list, unique safe paths and valid SHA-256 values, plus rejection of duplicate L2 destination paths. Added three regressions: intermediate-directory symlink traversal, symlinked manifest and duplicate destination overwrite. Commit: `52081995d00679682473356efad3d9b9bfc46650`. Basic, Integration and WS-10 CI are queued for this revision; no pass is claimed yet. The earlier Basic and Engineering acceptance workflows passed on `7e6f30a44b470e985feb9506f8ddfda82203d0f1`. The package rebuild and guest acceptance remain outstanding. No full OS build was run and the accepted image remains unchanged.

### M8 L2 path-confinement follow-up — 2026-12-20

Basic Testing [#50553805049](https://github.com/zharia/orun/actions/runs/50553805049) exposed a diagnostic-contract defect: the symlinked-manifest test was correctly rejected, but the composer reported “not a regular file” rather than explicitly identifying the symlink. Engineering acceptance [#50553805173](https://github.com/zharia/orun/actions/runs/50553805173) failed on the same shared test; its documentation-link check passed. WS-10 host adapter acceptance [#50553775196](https://github.com/zharia/orun/actions/runs/50553775196) passed.

Corrected the composer to report final-component symlinks distinctly. A further root-boundary audit found that resolving the L1 bundle before checking it erased evidence of a caller-supplied bundle-root symlink; resolving the output root first could similarly write through a symlink. The composer now preserves the lexical bundle path until root validation and rejects a symlinked output root before resolving it. Added regressions for both root cases.

Implementation commits: `0a83eab420133f7faf4a55f2c8dbd09d3898bf93` (composer) and `65f1b61fba267bf4a8dd9f9dbf55172f99c7e94b` (tests). Documentation commits follow. Fresh Basic and Engineering acceptance runs on the corrected revision are required; earlier failures are not validation of the correction. No OS image build or accepted-image modification was performed. Accepted image SHA-256 remains `701dfc4e53060287d5362902577bb581e6349c2ba3c5d9dad54e40ee741da374`.
 
### M8 L2 ancestor-path and mapping validation — 2026-12-20

A follow-on boundary audit identified that checking only the final bundle/output component still permitted an ancestor directory symlink to redirect filesystem access. The L2 composer now checks every component of each lexical absolute bundle and output path before creating or reading anything. It also validates the overlay mapping as a non-empty array of well-formed records, requiring explicit source, destination, mode, owner, group and purpose fields and the approved 0644 mode. L1 manifest top-level type is checked before field access.

Regression coverage added for symlinked bundle ancestors, symlinked output ancestors (including proof that no destination directory is created), and malformed mapping records. Implementation commit: `65879a348878da105496617d21a43d4f40e1941e`; tests commit: `15e6ba73f502fa58277da3a25d811d867e3e5e19`.

Validation on the test commit: Integration Testing [#50554284011](https://github.com/zharia/orun/actions/runs/50554284011) passed. Basic Testing [#50554283962](https://github.com/zharia/orun/actions/runs/50554283962) was still in progress at documentation update; patch hygiene passed and shell automation validation was running. The preceding corrected L2 root-symlink implementation had Basic Testing and Engineering acceptance pass on `03f1cf1691ca50327eebaf3ec8361989b3e15064`. The new ancestor/mapping regressions require the Basic run to complete successfully before this additional hardening is called fully validated.

No guest image was composed, no OS build was run, and the accepted image remains unchanged at SHA-256 `701dfc4e53060287d5362902577bb581e6349c2ba3c5d9dad54e40ee741da374`.


### M8 ancestor-path acceptance correction — 2026-12-20

Basic Testing [#50554367647](https://github.com/zharia/orun/actions/runs/50554367647) failed at patch hygiene because the M8 plan contained one trailing-whitespace line. Engineering acceptance [#50554367680](https://github.com/zharia/orun/actions/runs/50554367680) passed documentation-link validation but its Python suite reported 31/33 passing: two assertions expected obsolete bundle/output root diagnostics, while the composer correctly emitted the newer component-wise symlink diagnostic. Updated both assertions and removed plan whitespace. These are acceptance-test/documentation corrections, not a relaxation of path validation. Fresh CI is required on the correction. Integration Testing [#50554284011](https://github.com/zharia/orun/actions/runs/50554284011) and WS-10 host acceptance [#50554269579](https://github.com/zharia/orun/actions/runs/50554269579) passed on the implementation/test lineage. No image composition or OS rebuild occurred; accepted image SHA-256 remains `701dfc4e53060287d5362902577bb581e6349c2ba3c5d9dad54e40ee741da374`.

### M8 package-cache correctness correction — 2026-12-20

The isolated OrbUtils package workflow previously appended the GitHub run ID and attempt to its cache key. That made an exact-key hit impossible on a later run, even when every build input was unchanged. It also published the cache under `always()`, allowing an unsuccessful package build to publish an incomplete cache.

Corrected `.github/workflows/build-orbutils-package.yml`:
- Cache key is now deterministic from runner OS and the complete declared package-build input fingerprint, including the pinned Redox build-container definition; run ID/attempt are excluded.
- Cache publication occurs only after a successful package build and only when the restore was not an exact cache hit.
- The existing broad restore prefix remains a fallback cache source, not proof of an exact-key hit.
- Added a regression test asserting stable key construction and success-only cache publication.

This fixes the workflow's ability to demonstrate exact-key reuse. It does not itself prove a cache hit; two package-only workflow runs with identical inputs are still required. No full OS build is triggered by this change.


## M8 package-only execution update — 2026-12-20

The package-only workflow [#50555390748](https://github.com/zharia/orun/actions/runs/50555390748) completed successfully on `main` at `27e83cdd5a4fd5be935d3b98d263b8c7419f599d`. The pinned `make r.orbutils` recipe completed with Cookbook's `cook orbutils - successful` result; the package staging log shows the Orun wallpaper/background, login, viewer and launcher executables installed. The job saved the reusable cache and uploaded artifact `orun-branded-orbutils-50555390748` (ID `17336548609`, 203,667,001 bytes; ZIP SHA-256 `b1c9418af075582e16d88c12a03a1a2544467464bbed0a61cbf4fed2b79a6e1e`).

The first restore used the broad fallback cache key, as expected for the first run after correcting the key; the job then saved the new deterministic key. This establishes the seed only. Exact-key cache reuse remains unproven until a second manual package dispatch with identical inputs logs an exact cache hit. Basic Testing [#50555362446](https://github.com/zharia/orun/actions/runs/50555362446) and Integration Testing [#50555362573](https://github.com/zharia/orun/actions/runs/50555362573) passed on the same commit.

No image target, filesystem image assembly or QEMU boot ran. The accepted image checksum remains `701dfc4e53060287d5362902577bb581e6349c2ba3c5d9dad54e40ee741da374`. The compiled package and verified L1/L2 overlay are still separate host-side artifacts; no bootable branded candidate exists yet. Next M8 gates are exact-key cache-hit proof, safe composition into a disposable copy of the accepted image, then QEMU visual/functional acceptance and rollback evidence. Do not rebuild or mutate the accepted image.


## M8 disposable candidate composition path — 2026-12-20

The accepted image build evidence confirms GPT partition 3 is the RedoxFS filesystem partition. Its nested-checkout provenance identifies RedoxFS host tooling revision `581378a4d6f4e2750478c1d010a65cdaca24cf03`. Added a fail-closed candidate composer and manual workflow that download the approved baseline and branded package artifacts, verify their hashes/provenance, clone the baseline image to a separate output, mount only the clone's RedoxFS partition, install the allowlisted OrbUtils staged files plus L2 assets, and run the existing two-boot QEMU userspace/persistence verifier. The original image is rehashed after composition and is never a write target.

Added focused tests for staged file sets/modes, symlink rejection and GPT partition geometry; Basic CI now runs them and guards the workflow's manual-only/no-OS-build boundary. The candidate path deliberately does not update the guest package database: it is a disposable runtime/visual acceptance candidate only, not a production promotion path. The manual workflow has not yet been dispatched; therefore no bootable branded candidate, QEMU pass, visual screenshot or rollback acceptance is claimed. Exact-key package cache reuse also remains unproven. Full detail: [M8 execution addendum](plan/M8_EXECUTION_ADDENDUM_2026-12-19.md).


### M8 GPT partition identity correction — 2026-12-20

The disposable candidate composer now distinguishes GPT partition 3 from partition 13 by enforcing a numeric boundary on the partition-node suffix and rejects ambiguous matches. The geometry test deliberately lists partition 13 before partition 3 to prevent regression. Code commits: `7b66417a9341a847ab52904ddd1fa03569973d60` and `e846914f796c783171b459ab54fad8dd9cb07871`. CI for the latter revision is running; see [Basic Testing](https://github.com/zharia/orun/actions/runs/50560168233), [Integration Testing](https://github.com/zharia/orun/actions/runs/50560168238), and [WS-10 host acceptance](https://github.com/zharia/orun/actions/runs/50560165734). This is a fail-closed partition-selection correction, not evidence of a composed or booted branded candidate. The accepted image remains unchanged.


### M8 RedoxFS host-tool workspace isolation — 2026-12-20

Manual candidate run [#50560551855](https://github.com/zharia/orun/actions/runs/50560551855) validated the selected image/package artifacts, immutable baseline checksum and source provenance, then failed while compiling the pinned RedoxFS host utility. The checkout had been placed under the Orun repository, so Cargo discovered the root Orun workspace and rejected the nested RedoxFS package as an unlisted workspace member. No composition or guest boot ran; the artifact upload correctly found no candidate output. Fixed in `53ecb8c00f0f59e97de8ee1f5e492937851bc2c0` by cloning/building RedoxFS under `$RUNNER_TEMP` and passing the resulting binary path to the composer. This preserves the pinned RedoxFS revision and avoids modifying Orun's workspace manifest. The manual candidate workflow must be rerun; composition and boot remain unverified. The accepted image remains unchanged.



### M8 candidate asset staging boundary correction — 2026-12-20

Manual candidate run [#50560990120](https://github.com/zharia/orun/actions/runs/50560990120) successfully validated the selected immutable image and OrbUtils package inputs and compiled the pinned RedoxFS host utility. It then failed at L1 asset generation because the workflow directed the generator to `.candidate/l1` inside the repository checkout, while `branding.py` deliberately requires asset output outside the source tree. L2 validation, image composition and guest boot were skipped; no candidate image was created and the accepted baseline was not modified.

Corrected the manual workflow to generate L1 and L2 under `$RUNNER_TEMP/orun-branding`, export the isolated L2 path for the composer, and added a regression assertion preventing either layer from being staged inside the checkout. Commits: `ad669a137064dbbc8f98dbe2d7d6d3a04de6a30a`, `865cff48c87995d5721c078437d7b4eab49ea764`, `9dce0fbadb6fdb07b093ac9fe9ee48fea227d59d`, and `0fd8698c11254a9bf7ec4d0fd2ad7479c7393f83`. Fresh Basic/Engineering CI and another manual candidate dispatch are required; composition and boot remain unverified. The workflow remains manual-only and continues to use the same approved base image and package artifacts. No OS rebuild or accepted-image modification occurred.


### M8 Actions artifact permission metadata correction — 2026-12-20

Manual candidate composition [#50561374773](https://github.com/zharia/orun/actions/runs/50561374773) passed immutable input/provenance validation, compiled the pinned RedoxFS host tool, and generated/validated L1 and L2. Composition then stopped because the downloaded OrbUtils stage's `usr/bin/background` no longer carried its declared executable mode. GitHub Actions artifact extraction transports the individual stage files without preserving the original POSIX executable bits; the composer correctly rejected the resulting `0644` metadata. The image-composition and QEMU steps were skipped. No candidate image was produced and the accepted baseline was not modified.

Corrected the composer to restore only the five allowlisted package-file modes after validating that the stage is a real directory containing exactly the expected regular files. It rejects symlinks, special files, missing paths and unexpected paths before changing metadata; the existing strict mode/type and checksum checks still run afterwards. This is a transport-metadata normalization, not a relaxation of the guest-mode contract. Added regression coverage for restoring modes and rejecting symlinked stage content. A rerun can use the same accepted-image and package artifacts; no package rebuild or OS-image rebuild is required.

Implementation commit: a21330fb2bdfb61c649c14f8657927843238197a. Test commit: f5ab668fdb2eb67624189bd21c87bb187e9cc89a. Fresh Basic and Engineering CI plus a new manual candidate dispatch are required. Guest composition, two-boot acceptance, visual inspection and rollback verification remain open. Accepted baseline SHA-256 remains `701dfc4e53060287d5362902577bb581e6349c2ba3c5d9dad54e40ee741da374`.


## M8 — disposable branding candidate: mount and artifact-integrity audit

Candidate composition run [#50561708603](https://github.com/zharia/orun/actions/runs/50561708603) passed immutable-image and package-archive provenance checks, built the pinned RedoxFS host utility, and generated/validated both branding layers. Composition then mounted the wrong block address space: the composer selected GPT partition 3 and presented that partition as a standalone RedoxFS device. The pinned Redox build system's mk/disk.mk instead invokes redoxfs against the complete harddrive.img; RedoxFS locates its filesystem header within that image. The resulting mount did not contain /boot/kernel. The FUSE unmount diagnostic was emitted during failure cleanup. No candidate image was accepted and no QEMU boot was attempted.

The composer now mounts the complete disposable disk image, matching the upstream Redox mount path, and reports root entries when the expected kernel path is absent. The guessed partition geometry path and its fdisk prerequisite have been removed. The accepted image remains a read-only input; only the disposable copy is mounted and modified.

The package hand-off was also hardened. The package-only build now emits package-stage-manifest.json containing the exact five-file inventory, SHA-256, size and declared mode for each staged OrbUtils file. Candidate composition requires this manifest, verifies every staged file's bytes and size against it, restores only the declared transport modes, then applies the existing exact-tree/symlink/special-file checks. The package archive retains its independent SHA-256 verification. This prevents artifact transport from silently changing staged content or executable metadata.

Regression coverage now checks that the RedoxFS invocation receives the complete disk image, that stage transport modes are restored only after manifest verification, and that tampered bytes and symlinks are rejected. The candidate workflow requires the stage manifest and no longer installs fdisk solely for the abandoned partition-selection approach.

**Validation state:** code and tests are committed to main; fresh Basic Testing, Engineering acceptance and Integration Testing runs must pass before another candidate composition is warranted. The existing package artifact [#50555390748](https://github.com/zharia/orun/actions/runs/50555390748) predates the new stage manifest and is therefore not eligible for the corrected workflow. A new package-only run is required after CI passes. No full Redox OS build is authorized or required. Visual acceptance and package-database registration remain separate gates after a candidate boots.


### M8 follow-up audit — package selection and CI closure

The broader review found one further latent hand-off defect: the candidate workflow previously paired the first checksum line with whichever stage.pkgar happened to be selected. That assumption was unsafe if Cookbook emitted more than one archive. The workflow now selects the exact OrbUtils recipe-local stage directory and resolves the checksum by its repository-relative archive path. It fails closed if that exact entry is absent or malformed. The package build also verifies the five source-stage POSIX modes before emitting the stage manifest; candidate transport normalisation therefore cannot conceal an incorrectly-modeled build output.

A test-helper omission discovered by Basic Testing during this correction was fixed before acceptance. The focused branding-candidate suite now passes. Current CI on commit f101bea4e7bd1fff9fdf9a7d865f2f9dade2710d:
- Basic Testing [#50562294505](https://github.com/zharia/orun/actions/runs/50562294505): passed.
- Integration Testing [#50562293980](https://github.com/zharia/orun/actions/runs/50562293980): passed.
- WS-10 host acceptance [#50562294134](https://github.com/zharia/orun/actions/runs/50562294134): passed.

The corrected candidate workflow now requires a new package-only artifact because package artifact #50555390748 predates package-stage-manifest.json. The package-only workflow remains explicitly manual; no OS-image build is needed. Once the new package artifact exists, candidate composition can be dispatched against the unchanged accepted image #50477156823. Candidate boot, visual acceptance and package-database registration remain unproven gates.


### M8 stale package artifact rejected — 2026-12-20

Candidate run [#50562872889](https://github.com/zharia/orun/actions/runs/50562872889) downloaded the accepted image and the previously successful OrbUtils package artifact, then failed during input preflight. The selected package artifact [#50555390748](https://github.com/zharia/orun/actions/runs/50555390748) was produced at 23:45 UTC on 2026-12-19 from commit `27e83cdd5a4fd5be935d3b98d263b8c7419f599d`. It predates the package-stage manifest implementation (commit `fc37d43e37f108dbd09d47a8266ed806e6cb137a`), so it contains no `package-stage-manifest.json`. The candidate workflow's required-file compound test exited without identifying which input was absent. This was stale-artifact selection, not a composition failure; RedoxFS compilation, asset generation, image composition and QEMU were not reached. The accepted image remained untouched.

Corrected the manual candidate workflow in commit `73f4c2d36b51f6b52ce755ac3d5f23ed8dda617a`: removed the obsolete package-run default to prevent accidental reuse, added individual preflight diagnostics, and explicitly identifies pre-manifest artifacts as incompatible. The package-only workflow already emits and uploads the manifest on current main; its archive and stage content are bound by the generated per-file SHA-256/size/mode manifest, with the archive independently checksummed.

**Next required input:** run the manual package-only workflow on current `main`, then use that new run ID in the candidate workflow alongside the unchanged accepted image run [#50477156823](https://github.com/zharia/orun/actions/runs/50477156823). Do not rebuild the OS. CI must validate the workflow diagnostic change before another candidate dispatch. No candidate image or guest acceptance is claimed.


### M8 current package artifact rebuilt and verified — 2026-12-20

The package-only workflow was rerun on current `main` after the stage-manifest and candidate preflight changes. Run [#50567681250](https://github.com/zharia/orun/actions/runs/50567681250) completed successfully on commit `8e12f56ccbf6cbc7764c7c7d53b20f34b1da9dcb`; all eight substantive job steps passed, including pinned toolchain bootstrap, OrbUtils compilation, evidence generation, cache save and artifact upload. The pinned Cookbook recipe reported `cook orbutils - successful`. The full Redox image build was not invoked.

The new artifact is `orun-branded-orbutils-50567681250` (artifact ID `17341963202`, 203,667,580 bytes; ZIP SHA-256 `7fc52c87602d625b6db122df9b9894b1796e7456ed57c766060b09096a8cbb2f`). The archive was downloaded and inspected. It contains `package-stage-manifest.json` with exactly the five declared staged files, their SHA-256 hashes, byte sizes and intended modes. The package archive `stage.pkgar` is 14,931,222 bytes with SHA-256 `1f73153e50d2eaf79a6ff1409d62a9918a4d3641cd0fb906f02626f857135feb`. Its embedded run evidence binds the artifact to Redox revision `099f7e44f8a2c97f491c6de1acb9621e9c9db035`, OrbUtils revision `8ac499e054924b3445effe2c26ef4245b91e99cb`, and the accepted image SHA-256 recorded above.

The package run restored the prior v2 cache by its broad fallback prefix and saved the newly computed deterministic key `redox-build-v2-Linux-9063aeab9973683f4a5e183398caa10e665dc8ff913ba7c97eb7afe11994fac4`. This is a successful cache seed, not an exact-key hit. A second package-only run with identical inputs is still required to prove exact-key reuse.

CI closure for the workflow/documentation revision is now confirmed: Basic Testing [#50563166624](https://github.com/zharia/orun/actions/runs/50563166624) and Engineering acceptance [#50563166619](https://github.com/zharia/orun/actions/runs/50563166619) both passed on `8e12f56ccbf6cbc7764c7c7d53b20f34b1da9dcb`. The package workflow run itself also succeeded on that revision.

**Next M8 action:** manually dispatch [Compose disposable Orun branding candidate](https://github.com/zharia/orun/actions/workflows/compose-branding-candidate.yml) using accepted image run ID `50477156823` and package run ID `50567681250`. The old package artifact `50555390748` is superseded and must not be selected. The candidate workflow remains manual-only; no workflow-dispatch action is available through this session. Candidate composition, two-boot QEMU acceptance, visual inspection, package-database registration and production promotion remain open. The accepted image has not been modified and no full OS build has run.

## M8 workflow usability correction — automatic input discovery

The disposable branding-candidate workflow no longer exposes three manual dispatch fields. A single **Run workflow** action now discovers its own inputs from successful, unexpired artifacts on `main`:

- It locates the latest successful Build Redox run with its matching `redox-x86_64-desktop-<run-id>` artifact and requires the companion build-evidence artifact.
- It locates the latest successful OrbUtils package-only run with its matching `orun-branded-orbutils-<run-id>` artifact.
- It records the selected run IDs, source commits and an automatically generated composition reason in the workflow log.
- Existing downstream checks remain authoritative: the accepted image must match the pinned SHA-256, and package checksums, stage manifest and Redox/OrbUtils revisions must match the pinned source provenance. Discovery does not weaken these gates.
- The workflow fails closed if either artifact is absent, expired or unsuccessful. It does not launch a Redox image build or package compilation; it consumes the latest eligible outputs.

Implementation committed directly to `main` as `ecd7fcf968b8ae52ef8e9dd134deb21572c74d1d`. The workflow YAML was re-read after the update and contains no remaining `inputs.*` references. A fresh GitHub Actions run is still required to validate the discovery step in the hosted runner; candidate composition, two-boot QEMU acceptance, visual review and package-database registration remain pending. The accepted image checksum remains the immutable baseline.

## M8 candidate run #50572570601 — composition environment failure

The first parameter-free candidate dispatch successfully discovered the intended immutable inputs:

- Accepted Redox image run: `50477156823` (`redox-x86_64-desktop-50477156823`).
- Branded OrbUtils package run: `50567681250` (`orun-branded-orbutils-50567681250`).
- Both run commits and artifact identities were emitted in the discovery log. The pinned RedoxFS utility compiled successfully; L1 branding assets and the L2 overlay were generated and validated.

The run then stopped immediately before image composition because the shell command referenced `COMPOSITION_REASON` under `set -u`, but the generated value from the discovery step had not been exported into that step's environment. This was a workflow wiring defect, not an artifact, image-integrity, RedoxFS or branding-generation failure. No candidate image was composed and the accepted image was not modified.

Fixed on `main` in `8bfed839dc93eb952062e2f907bfa2e6aa0038d5`: the compose step now receives `COMPOSITION_REASON` directly from `steps.discover.outputs.composition_reason`. The next candidate dispatch should reuse automatic artifact discovery and proceed past this failure point. Composition and QEMU acceptance are not yet claimed; they require a successful rerun.


### M8 candidate composition — Redox root-layout correction (2026-12-20)

The first candidate run with automatic artifact discovery and the generated composition reason reached the composer. Immutable image/package provenance checks, the pinned RedoxFS host build, L1 asset generation and L2 overlay validation all passed. Composition then mounted the complete disposable disk image and exposed the RedoxFS userspace root, but failed because the composer incorrectly required `/boot/kernel` beneath that mount. The observed root contained `filesystem.toml`, `etc`, `usr`, and `var`; the boot payload is not part of this mounted root. The composer now validates the actual userspace-root contract (`filesystem.toml`, `etc`, `usr`, `usr/bin`, and `var`) instead of conflating the root filesystem with the boot partition.

- Failed candidate run: [#50572793413](https://github.com/zharia/orun/actions/runs/50572793413). The accepted image remained unchanged; candidate boot and upload steps were correctly skipped.
- Composer correction: `866b31310b63c5d3e7859adfa3662505abbe6bd1`.
- Regression coverage for a valid userspace root without `boot/kernel`, and for missing required directories: `4eb92287933aef93cf043205f82582d5d74bb3d8`.
- Basic CI and Engineering acceptance must pass on the corrected commits. The candidate workflow must then be rerun to establish that filesystem composition, two-boot persistence and evidence upload succeed. Visual acceptance and package-database registration remain separate gates. No OS build was invoked and the accepted image was not modified.


### M8 — first composed candidate and persistence-verifier diagnosis (2026-12-20)

Candidate workflow [#50573110121](https://github.com/zharia/orun/actions/runs/50573110121) passed every composition stage. It selected the accepted image and package artifacts automatically, verified immutable provenance, built the pinned RedoxFS host utility, generated L1/L2 branding assets, and composed a disposable disk image. The candidate SHA-256 is `f777941c9f7a3f3e2c178277dfe434bd870869db41ed510afd190bb963138d7d`. The accepted source image remained byte-identical at `701dfc4e53060287d5362902577bb581e6349c2ba3c5d9dad54e40ee741da374`.

The subsequent QEMU check completed the first boot and ordinary userspace interaction, but the second boot reached the user shell without the persistence marker being observed. This is an acceptance failure, not a pass. The candidate and evidence artifact was uploaded (artifact ID `17344291883`; 681,620,944 bytes). The boot verifier previously captured guest output but not host-sent serial input, making the exact failing command sequence unnecessarily opaque. Commit `66ad4ee1347112094a4f6b937e317ccbc78de802` now captures both directions and includes the last 4,000 console characters in its raised failure diagnostic. This is an observability correction only; it does not relax or alter the persistence assertion.

Next: rerun Basic/Engineering CI, then rerun the disposable candidate workflow and use the expanded second-boot trace to identify whether the marker write, sync, shutdown, image reuse or readback is responsible. Do not promote this candidate, alter the accepted image, or claim persistence acceptance until the two-boot round-trip passes. Package database registration and visual acceptance remain separate gates.


### M8 branded candidate — two-boot persistence accepted (2026-12-20)

Candidate workflow [#50573949339](https://github.com/zharia/orun/actions/runs/50573949339) completed successfully on the current `main` revision. Automatic discovery selected the unchanged accepted Redox image from run [#50477156823](https://github.com/zharia/orun/actions/runs/50477156823) and the verified OrbUtils package-only artifact from run [#50567681250](https://github.com/zharia/orun/actions/runs/50567681250). Immutable image/package checks, pinned RedoxFS host-tool compilation, L1 asset generation, L2 overlay validation, disposable image composition, and the two-boot QEMU userspace/persistence verifier all passed.

- Disposable candidate SHA-256: `b0d69efee46d51afaf2ab87b8d0c3aeefd630e74f8c86296aa3b0fa7a75f9f1f`.
- Accepted source image SHA-256 remained unchanged: `701dfc4e53060287d5362902577bb581e6349c2ba3c5d9dad54e40ee741da374`.
- Candidate artifact: [orun-branded-disposable-candidate-50573949339](https://github.com/zharia/orun/actions/runs/50573949339/artifacts/17344531978), artifact ID `17344531978`, 681,631,929 bytes; uploaded ZIP SHA-256 `7eaebe2d3f7e01d04a408685f3729b8b0f07810a0fc9e6eeb039650d1e68d6ed`.
- The verifier reported: `Redox boot verification passed`. This closes the previous second-boot persistence failure; the expanded serial capture was retained.
- Basic Testing [#50573826743](https://github.com/zharia/orun/actions/runs/50573826743), Engineering acceptance [#50573826754](https://github.com/zharia/orun/actions/runs/50573826754), and WS-10 host acceptance [#50573815276](https://github.com/zharia/orun/actions/runs/50573815276) passed on the current implementation/documentation lineage.

**Remaining M8 gates:** the candidate is a successfully composed and boot-verified disposable artifact, not a production installation. Visual review of the actual guest desktop has not been performed. OrbUtils files were staged directly into the disposable RedoxFS root; this does not register/update them in the guest package database. A supported package-database publication/install strategy and its verification are still required before promotion. Do not alter or rebuild the accepted image; do not treat this candidate as promoted.


## M8 — branded candidate wired into the local QEMU launcher (2026-12-20)

The local launcher previously selected only the ordinary `Build Redox` workflow. Consequently, running `scripts/redox/boot-latest.sh` downloaded the accepted unbranded image even though the branded disposable candidate had passed its two-boot persistence gate. This was the direct cause of the missing theme/background observed during local testing.

The launcher now selects the latest successful `Compose Branding Candidate` run on the configured branch by default and downloads its matching `orun-branded-disposable-candidate-<run-id>` artifact. Before installing the candidate into its guest cache, it requires the embedded `composition.json`, checks the schema/result and immutable accepted-base identity, confirms the accepted base was not modified, and verifies the candidate disk SHA-256 against the composition evidence.

Branded and ordinary images now use separate persistent guest roots and metadata files:

- Branded candidate: `.cache/redox-runtime/branded/build/x86_64/desktop/harddrive.img`.
- Ordinary upstream image: the original `.cache/redox-runtime/build/x86_64/desktop/harddrive.img` path is retained, preserving the existing unbranded guest disk and its state.
- Select the ordinary image explicitly with `ORUN_QEMU_BRANDED=0 bash scripts/redox/boot-latest.sh`.

The existing QEMU setup, OVMF handling, KVM/TCG selection, secondary disk and persistence behaviour remain in place. The launcher does not modify the accepted image. Candidate package-database state remains explicitly unpromoted; this path is for visual/runtime acceptance only.

The launcher prints the selected flavour before querying Actions, and branded mode no longer queries or reports the ordinary Redox build at all. This makes an accidental fallback immediately visible. The original upstream cache path and `latest-redox-build.env` metadata name are retained; branded mode uses its isolated `branded/` cache and `latest-redox-branded.env` metadata.

Implementation was committed directly to `main` in:
- `7a9c73fc104d641f154fedb81e8c26e3044acbb0` — candidate workflow discovery.
- `2a27bd6244905d1c47b31395d65a9cd70ab4eba9` — separate guest cache and composition/checksum verification.
- `0341bbbcd43fac278f2883ec3cf03b9f303ef0f7` — selection and evidence-flow correction.
- `1208838416db8308ba3f3c6fb3b550c0d82ef0c5` — launcher usage and identity.
- `3f8a0afc8b403d7de2c6620df8b407e3ce04777f` — record image flavour in metadata.
- `b6eaa06f8cfd62f993df5f720a7ffe4b7c770955` — explicit branded/upstream selection and preservation of the legacy upstream cache.
- `9826c4345524f1c023685c4d9f6493f4e33eafb5` — correct status-line output.

**Verification still required:** the push-triggered Basic Testing and Engineering acceptance workflows must pass, and the launcher must be exercised on the CachyOS host. The first branded run downloads the candidate into the separate branded cache; subsequent runs preserve that guest disk unless `--update-image` is supplied. Existing upstream guest state remains at its original cache path and is not moved or deleted. This change does not register the staged OrbUtils files in the guest package database and does not promote the candidate to production.


### M8 wallpaper correction — Deep Azure-dyed figured timber (2026-12-20)

Local visual acceptance identified a material-specification defect: the first wallpaper generator rendered dark brown walnut with a narrow Azure horizon, despite the later approved direction being one continuous field of Deep Azure-dyed figured timber. The original generated asset and candidate are therefore visually non-conformant and must not be reused.

The corrected generator is version 2. It dyes the entire figure in the Ink Black/Steel Azure family, with near-black blue recesses, richer Azure ridges and restrained satin illumination. It contains no brown substrate and no separate horizon panel. The canonical brand manifest, identity guide, Redox guest specification, L1 asset documentation and M8 plan now carry the same material direction. The L1 manifest obtains its generator version directly from the generator source, avoiding stale hard-coded provenance.

A regression test samples the generated pixel function across the frame and rejects warm/brown channel relationships. The next candidate must be recomposed from the corrected `main` revision; the prior candidate run and its wallpaper are superseded. Visual inspection of the newly booted candidate remains required before closing the wallpaper acceptance gate.
