# Execution status

**As of:** 2026-12-19 12:05 UTC
**Canonical branch:** `main`
**Last fully evidenced source commit:** `2978ecf343b7acb978acbb7d6a053d2c4afbc13a`

This is the canonical current execution record. Older run notes below are historical chronology; the table here supersedes stale run-state summaries. **The Redox OS image must not be rebuilt unless a task expressly requires an OS-image change.** Current boot and guest acceptance consume the existing published image artifact.

## Current state

| Work item | State | Evidence / completion boundary |
|---|---|---|
| M0 — governance and security baseline | **Blocked on owner review** | Licence selection and explicit security residual-risk dispositions remain owner decisions. No licence grant or risk acceptance is inferred. |
| Architecture specifications | **Drafts complete; review and implementation evidence open** | Identity/key authority, state/persistence, host compatibility and restart-based migration specifications define invariants and conformance tests. Architecture decisions and implementation proof remain open; this is not missing-documentation work. |
| M1 — Redox/QEMU golden path | **Passed independent CI acceptance** | Build Redox [#50477156823](https://github.com/zharia/orun/actions/runs/50477156823) produced the pinned x86_64 desktop image. Redox Boot Verification [#50483152360](https://github.com/zharia/orun/actions/runs/50483152360) passed: serial login, `pwd`, `ls /`, filesystem write/read, QEMU shutdown/restart and persistence read-back. Both boots passed (11.811s and 8.244s). Image SHA-256: `701dfc4e53060287d5362902577bb581e6349c2ba3c5d9dad54e40ee741da374`. |
| WS-10 — Redox SFTP client scheme | **Host acceptance green; live guest acceptance running** | Host adapter/libssh2 acceptance [#50483214071](https://github.com/zharia/orun/actions/runs/50483214071) passed. Consolidated guest acceptance [#50482122384](https://github.com/zharia/orun/actions/runs/50482122384) has validated the cached source, resolved/downloaded the existing image, verified its checksum/kernel ABI and reached package-repository build. The live guest filesystem matrix has not yet run. The original guest run [#50482122384](https://github.com/zharia/orun/actions/runs/50482122384) hit its 30-minute timeout while compiling host/target toolchain prerequisites; it did not invoke `make all` or create a Redox OS image. Sentinel-triggered rerun [#50484386552](https://github.com/zharia/orun/actions/runs/50484386552) has started with the corrected 120-minute timeout. |
| Build provenance / TD-010 | **Image provenance partial; collector correction implemented, fixture CI pending** | Image build evidence records Redox revision `099f7e44f8a2c97f491c6de1acb9621e9c9db035`, kernel revision `24b4775f12f23b2fe3b86c31085fa1cc8edec52a`, image size and checksum, runner/tool versions and container image ID. Inspection found the nested-checkout collector aborted before writing its package manifest/status files because Podman-created nested Git repositories can be root-owned. The collector now scopes `safe.directory` to each exact checkout, writes status before collection and records the package manifest. The synthetic nested-Git/Podman fixture passed Basic Testing [#50483551135](https://github.com/zharia/orun/actions/runs/50483551135) and subsequent Basic Testing [#50484038573](https://github.com/zharia/orun/actions/runs/50484038573). This fixes future captures but does not retroactively complete the existing build artifact. Provider-managed runner identity and a unified transitive-source SBOM remain open. |
| Redox build cache | **Consumer manifest mismatch corrected; cache hit pending** | The producer's cache path manifest excludes only recipe source archives, mutable sccache and the final disk image, while the guest consumer had excluded the entire `.cache/redox/build/podman` directory. GitHub incorporates the path manifest into cache versioning, so the broad restore prefix could not match the producer cache even when its key prefix matched. The guest workflow now uses the producer's exact manifest and is restore-only; Build Redox is the sole cache writer. Run [#50484386552](https://github.com/zharia/orun/actions/runs/50484386552) was already running with the defective manifest and must not be used to judge the correction. The guest still consumes the verified published image; no OS rebuild is involved. |
| Redox image build policy | **Implemented; CI regression guards in place** | Build Redox is manual-dispatch-only and requires `build_reason`. Ordinary pushes cannot start an OS build. QEMU acceptance may be explicitly invoked by the single sentinel `tests/redox/boot-verification-trigger`; it downloads and verifies the published image and never builds Redox. Guest SFTP acceptance likewise consumes the published image. |
| Public website browser acceptance | **Passed; deployed; manual visual review complete** | Pages [#50420799641](https://github.com/zharia/orun/actions/runs/50420799641) passed the expanded desktop/mobile browser suite and screenshot review. |
| Host CI | **Latest provenance fixture run pending** | Basic Testing [#50485053560](https://github.com/zharia/orun/actions/runs/50485053560) and Engineering Acceptance [#50485053609](https://github.com/zharia/orun/actions/runs/50485053609) passed on the latest documentation/workflow commit; Integration Testing [#50484386615](https://github.com/zharia/orun/actions/runs/50484386615) passed after the guest sentinel was added. WS-10 host acceptance [#50483902405](https://github.com/zharia/orun/actions/runs/50483902405) passed. |

## Immediate remaining technical acceptance

- [x] A provenance-verified, kernel-compatible Redox image exists and its SHA-256 matches the published build evidence.
- [x] Independent QEMU boot reaches the logged-in Redox userspace and executes ordinary commands.
- [x] Filesystem write/read and persistence across a QEMU restart pass against the same image.
- [x] A compatible Redox source/build cache was restored and saved.
- [x] The provenance collector fixture and latest Basic CI pass; actual package manifest capture will be proven on the next explicitly authorised image build, not by rebuilding now.
- [ ] The source/build cache is reduced to a reliably retained size and a guest consumer demonstrates a cache hit.
- [ ] WS-10 guest acceptance passes the complete filesystem/security matrix in one unmodified guest.
- [ ] TD-010's provider-managed runner and complete transitive source SBOM limitations are either closed or explicitly retained as residual limitations.
- [ ] M0 owner decisions are recorded; these cannot be self-approved by implementation.

## Rebuild constraint

Do not run `Build Redox`, `scripts/redox/build.sh` or `make all` for documentation, CI, host code, SFTP package, workflow, test or QEMU-verifier changes. Use the existing `redox-x86_64-desktop-50477156823` artifact for acceptance. A future OS build requires an explicit task requirement and a deliberate manual dispatch with a non-empty reason. See [REDOX_IMAGE_REUSE_POLICY.md](specifications/runtime/REDOX_IMAGE_REUSE_POLICY.md).

## Build findings and corrective actions

1. The previous 210-minute build [#50349038770](https://github.com/zharia/orun/actions/runs/50349038770) failed at the upstream `installer-gui` Cargo workspace boundary. The Redox host-tools patch now creates a standalone workspace boundary for the excluded GUI crate as well as the installer and RedoxFS crates.
2. A restored build cache can retain the old `build/fstools` Make target even after its recipe patch changes. The current `prepare.sh` hashes the workspace patch and invalidates only that target when its marker is absent or stale. The marker is written only after a successful complete image build. Basic CI checks the patch and invalidation contract.
3. Build #50415412713 did **not** restore a cache. Inspection of #50349038770's cache-upload log shows an 11,815,989,905-byte archive. This exceeds GitHub's default 10 GB repository cache allowance and explains the likely eviction/cache-thrashing cycle. The revised cache payload excludes `.cache/redox-base.oci.tar`, the final disk image, host `~/.cargo/registry` and `~/.cargo/git`, and mutable sccache. The SFTP guest workflow no longer writes a second full cache; it restores the canonical Build Redox cache using the broad `redox-build-Linux-` prefix. A size-report step now records the largest cache directories before the next save. The reduced payload size must be verified in run #50422403822 before calling the cache issue resolved.
4. The earlier SFTP rename failure was traced to an old kernel lacking `StdFsCallKind::Frenameat = 15` and `Flinkat = 16`. The pinned kernel revision is now `24b4775f12f23b2fe3b86c31085fa1cc8edec52a`; the adapter workaround was removed. Image resolvers require exact kernel provenance and successful build evidence before downloading large image artifacts.

## Acceptance sequence

- [ ] Build Redox image completes successfully and uploads image plus provenance/checksum evidence.
- [ ] Redox Boot Verification proves QEMU boot, serial login, ordinary userspace commands, filesystem write/read, shutdown/restart and persistence read-back.
- [ ] WS-10 guest acceptance passes the entire filesystem and security matrix against a verified image.
- [ ] Update the milestone issues and documentation from the actual machine-readable evidence; do not infer acceptance from build success.
- [ ] M0 owner/security review records explicit licence and residual-risk dispositions.

## Scope and authority

M2–M7 are future roadmap capabilities, not prerequisites for declaring the current M1/WS-10 execution gates complete. M0 cannot be self-approved by an implementation agent. No `LICENSE` file, Apache-2.0 grant, DCO requirement or security-risk acceptance is to be created without the owner's decision.


## Public website acceptance

The public roadmap now reflects the actual Redox build and SFTP guest status rather than the stale previous-build narrative. The Pages workflow runs a pinned Playwright/Chromium suite against the built static preview and blocks deployment on failure. The first browser gate passed and deployed in [#50419376475](https://github.com/zharia/orun/actions/runs/50419376475); its seven screenshots were inspected. The refreshed suite now verifies ten desktop/mobile screenshots, verified photo credits, actual parallax-image loading, mobile navigation routing and reduced-motion page transitions. The updated site and ten-image screenshot artifact passed and deployed in [#50420799641](https://github.com/zharia/orun/actions/runs/50420799641); manual visual review is complete.


## Cache consumer manifest correction — 2026-12-19 14:05 UTC

Inspection of the active WS-10 guest job log identified the actual cache miss mechanism. The producer and consumer used different cache path manifests: Build Redox excluded only mutable sccache, whereas the guest excluded the complete `.cache/redox/build/podman` directory. GitHub Actions cache versioning includes the path manifest; therefore the consumer's restore prefixes could not select the producer entry. The guest workflow also contained a second cache-save step, contradicting the single-producer policy.

The guest workflow now mirrors the producer's path manifest exactly, restores only from the canonical `redox-build-Linux-` namespace, and no longer writes a competing cache. Build Redox remains the sole cache producer. This is a workflow-only correction; it does not touch Redox source, image composition or the published disk image. The in-flight run [#50484386552](https://github.com/zharia/orun/actions/runs/50484386552) was created before this correction and cannot validate it. It has resolved and verified the published image but is still compiling the package toolchain (LLVM, 2,878 build actions); the guest filesystem matrix has not started. The next explicitly triggered guest run must demonstrate a cache hit before TD-012 can be closed.

## Cache quota correction — 2026-12-19

The prior cache save reported 11,815,989,905 bytes. GitHub's default Actions cache storage is 10 GB per repository and evicts least-recently-used entries when the configured limit is exceeded; the cache miss on the next build is consistent with that policy. The workflow now caches only the reusable Redox source/build tree, excluding the OCI base archive, final disk image, host Cargo registries and mutable sccache. Build Redox is the only cache writer; the two WS-10 guest workflows restore from its broad prefix. The next build reports per-directory sizes so the remaining payload can be reduced if it still exceeds the configured quota. No billing/storage-limit increase was made.


## Verified website photography

The three incomplete photo-credit records have been resolved in `docs/design/WEBSITE.md` and the rendered pages. The homepage hero now credits Taylor Vick, the security operations hero credits the imgix Unsplash contributor account shown on the source page, and the Why-page parallax image now uses a verified power-grid photograph by Maxim Tolchinskiy. The updated browser suite checks visible credits and actual parallax image loading; Pages run #50420799641 passed and deployed the final credits, and its desktop/mobile artifact was inspected.


## Provenance privacy hardening — 2026-12-19 01:11 UTC

The provenance collector now redacts embedded URL user information from the root and nested Git remotes as well as package-source metadata before publishing the evidence artifact. Basic CI asserts the redaction helper and package-manifest capture remain present and validates both shell scripts. The latest Basic Testing run [#50422946100](https://github.com/zharia/orun/actions/runs/50422946100) and Engineering Acceptance run [#50422946080](https://github.com/zharia/orun/actions/runs/50422946080) passed; the credential-redaction hardening itself is committed after those runs and is awaiting its own CI confirmation.


## Latest consolidated preflight — 2026-12-19 01:16 UTC

The final provenance collector now refuses to report success with an empty `dpkg-query` package inventory and redacts embedded credentials from Git remote and package-source URLs. Basic Testing [#50423286778](https://github.com/zharia/orun/actions/runs/50423286778) passed the shell, patch-hygiene, focused unit and provenance guards. Integration Testing [#50423286815](https://github.com/zharia/orun/actions/runs/50423286815) and WS-10 host acceptance [#50423252900](https://github.com/zharia/orun/actions/runs/50423252900) passed. Build Redox [#50415412713](https://github.com/zharia/orun/actions/runs/50415412713) remains active; consolidated pinned-container/provenance build [#50423253019](https://github.com/zharia/orun/actions/runs/50423253019) is pending behind it. No new image, QEMU restart-persistence proof or live SFTP guest acceptance is yet available. The last available build log from #50415412713 shows the cross-GCC/libgcc build stage without a reported fatal error; the run remains active.


## Documentation reconciliation — 2026-12-19 01:19 UTC

The current M1/WS-10 run matrix has been propagated to the roadmap, sprint plan, workstream index, Redox/QEMU golden-path specification and SFTP scheme specification. Historical diagnostic entries remain as chronology; their current-state summaries now point to #50415412713 (active cold build), #50423253019 (pending consolidated pinned-container/provenance build), #50423286778 (Basic pass), #50423286815 (Integration pass) and #50423252900 (WS-10 host acceptance pass). The Pages site and ten-image manual screenshot review remain accepted at #50420799641.


## Patch-hygiene correction — 2026-12-19 01:22 UTC

Basic Testing #50423522815 identified a single trailing-space Markdown line break in this execution record. The line break was removed; the rerun [#50423582081](https://github.com/zharia/orun/actions/runs/50423582081) passed patch hygiene, shell/provenance checks and focused Rust tests. Engineering acceptance [#50423582104](https://github.com/zharia/orun/actions/runs/50423582104) also passed. No source-code defect was implicated.


## Revalidation — 2026-12-19 01:27 UTC

The latest main commit at this check is `3e324e561b01a6cf9c8624452462dbb4e2e1f40b`. Basic Testing [#50423662253](https://github.com/zharia/orun/actions/runs/50423662253) and Engineering Acceptance [#50423662175](https://github.com/zharia/orun/actions/runs/50423662175) passed on that commit. Integration Testing [#50423286815](https://github.com/zharia/orun/actions/runs/50423286815) and WS-10 host acceptance [#50423252900](https://github.com/zharia/orun/actions/runs/50423252900) also passed.

The Redox image build remains the blocking technical gate. Earlier run [#50415412713](https://github.com/zharia/orun/actions/runs/50415412713), started at 00:05 UTC, is still reported `in_progress`; its only job remains in the `Build pinned Redox image` step. The last retrievable log line is timestamped 00:37:26 UTC in the GCC/libgcc cross-compiler build, with no fatal compiler/build error in the retrieved log. No later log output, image artifact or evidence artifact is available. The consolidated pinned-container/provenance build [#50423253019](https://github.com/zharia/orun/actions/runs/50423253019), started at 01:09 UTC, remains pending behind that run and has not yet created a job. Do not infer success or failure from the quiet log interval.

Consequently, the following requirements remain technically unverified and cannot be closed by host CI: successful completion of the current pinned build; evidence artifact contents and image checksum; actual compact-cache archive size and a subsequent restore; independent QEMU boot/userspace/restart-persistence; and the full live Redox SFTP guest matrix. The build concurrency group prevents the consolidated build from starting while #50415412713 remains active. The current workflow is configured for a 300-minute build timeout; the active older run was created under the prior timeout configuration.

No further source changes are being made to build-triggering paths while these expensive builds are queued/running. This avoids invalidating or superseding the only active build and the consolidated run waiting behind it. M0 licence selection and security residual-risk disposition remain owner decisions, not implementation tasks. The host-runner immutability and complete transitive-source SBOM remain explicitly scoped provenance limitations in [BUILD_PROVENANCE.md](specifications/runtime/BUILD_PROVENANCE.md), not proven guarantees.


## Build failure diagnosis and corrective change — 2026-12-19 08:33 UTC

The previously pending consolidated build [#50423253019](https://github.com/zharia/orun/actions/runs/50423253019) has now completed and failed before any Redox source compilation. The captured build log and provenance artifact were downloaded and inspected. The failure is specific and reproducible: the Debian snapshot APT endpoints fail TLS certificate verification from inside the digest-pinned Debian build container. APT consequently has no package indexes and cannot install the Redox build dependencies. This is not a Redox source/compiler defect. The job uploaded a 167,537-byte evidence archive (SHA-256 `d5e26bac5e9db18e62bc41985816836d2736f01c6b422000c1a5af12556396fd`); it did not upload a disk image. The evidence records `build_exit_status=2`, `container_image_id=unavailable`, and no image checksum. The compact cache was 44 MiB uncompressed / 12,130,190 bytes transmitted, so the earlier 10 GB cache-quota problem is materially reduced; a subsequent restore is still needed to prove cache reuse.

The corrective implementation is now in the source patch series: `patches/redox/0006-mount-host-ca-bundle.patch` mounts the host's CA trust directory read-only into upstream Podman's build and runtime containers. This preserves TLS verification rather than disabling certificate checks or weakening APT signature verification. `prepare.sh` invalidates a previously tagged Redox base image when this patch changes, preventing reuse of an image built without the trust mount. The patch digest is captured in `run.env`. Basic CI's pinned-source preflight now downloads the exact upstream `mk/podman.mk`, applies the patch and checks the mount. The patch hunk was corrected to the actual upstream line location after inspection.

Build Redox [#50465686650](https://github.com/zharia/orun/actions/runs/50465686650) was already running against the preceding patch hunk when the line-location correction landed; its result must not be used to certify the corrected patch. The next build [#50465775584](https://github.com/zharia/orun/actions/runs/50465775584) is queued behind it on the corrected source. Basic Testing and host acceptance are also rerunning on the corrected commit. Boot and guest SFTP workflows were correctly skipped for failed/non-successful build events; no guest acceptance has occurred.

Remaining acceptance is unchanged until the corrected build passes: image and provenance verification, successful cache restoration, independent QEMU boot/restart persistence, and full live Redox SFTP guest acceptance. The host CA mount also means the host trust bundle is an explicit build input; the bundle's digest is not yet captured, so this remains a reproducibility limitation to close after the immediate build recovery.


## Debian bootstrap transport correction — 2026-12-19 08:36 UTC

The read-only host CA mount did not solve the actual failure: the corrected build [#50465992996](https://github.com/zharia/orun/actions/runs/50465992996) confirmed the snapshot TLS verification error persisted despite the volume being present. The downloaded evidence confirms the host bundle was present and its digest was recorded; therefore the host-mount workaround was removed rather than retained as an ineffective, non-hermetic input.

The base-container patch now uses the Debian snapshot service's documented HTTP transport for the bootstrap APT sources, while retaining the pinned snapshot timestamp, Debian archive keyring via `Signed-By`, and normal APT signature/hash verification. It adds `ca-certificates` to the package install so HTTPS trust is available for subsequent source downloads from inside the container. Debian explicitly documents that snapshot HTTP transport remains supported and that archive integrity is independently authenticated by APT signatures. The preflight now checks the pinned HTTP Release endpoints, verifies the patch against the exact upstream Containerfile, asserts the CA package and keyring, and rejects APT authentication bypass flags.

The latest corrected source has a new Build Redox run queued/running after the preceding failures; its result is the next acceptance gate. No disk image, QEMU boot or guest SFTP proof has yet been produced. See [BUILD_PROVENANCE.md](specifications/runtime/BUILD_PROVENANCE.md) for the revised trust boundary.


## Current acceptance run — 2026-12-19 08:40 UTC

The signed-HTTP snapshot correction is now in [Build Redox #50466219358](https://github.com/zharia/orun/actions/runs/50466219358), currently executing the image-build step on commit `0303197a1f276f2bc351b08f95c27a00eb16073c`. The patch preflight itself passed in Basic Testing #50466297739 before that run reached a later independent assertion; it verified that all three HTTP snapshot Release endpoints were retrievable and the pinned Containerfile patch applied. The Basic CI failure was solely an over-specific grep expecting two literal backslashes for the `ca-certificates` line; the assertion has been simplified to check the package token. Basic Testing #50466414862 is now past shell automation and is running its Rust formatting/unit-test stage. Integration Testing #50466414881 passed on commit `a2d3fb05657310de7470c23bf4481b79789b5e0c`.

No build conclusion, image artifact, QEMU boot, persistence proof or live guest SFTP result exists yet. The latest image build remains the gating run.


## Host checks completed — 2026-12-19 08:41 UTC

Basic Testing [#50466414862](https://github.com/zharia/orun/actions/runs/50466414862) has now passed in full, including the pinned Debian patch preflight, shell automation, Rust formatting and focused unit tests. Integration Testing [#50466414881](https://github.com/zharia/orun/actions/runs/50466414881) passed. The image build [#50466219358](https://github.com/zharia/orun/actions/runs/50466219358) remains in the image-build step. The image, build provenance, cache restoration, QEMU persistence and guest SFTP gates remain open until their respective artifacts and passing results exist.

## Redox image rebuild prohibition — 2026-12-19

The governing execution rule is now explicit and mandatory: **never rebuild the Redox OS image unless the task expressly requires a changed OS image**. The Build Redox workflow is manual-dispatch-only and requires a task-specific reason. No ordinary push, documentation change, CI change, guest-test failure or SFTP application change may trigger a full image build. Boot and guest acceptance consume the latest compatible published image artifact, verify its recorded SHA-256 and kernel ABI, and fail closed if no compatible artifact exists. The canonical image artifact retention is 30 days.

Guest workflows may restore the resumable Redox source/toolchain cache to compile Ọ̀run's package, but they must not invoke `scripts/redox/build.sh` or `make all`. A test failure is rerun against the same image; rebuilding requires a separately justified, explicit dispatch. Basic CI contains static guards for this policy. See [REDOX_IMAGE_REUSE_POLICY.md](specifications/runtime/REDOX_IMAGE_REUSE_POLICY.md) and [BUILD_PROVENANCE.md](specifications/runtime/BUILD_PROVENANCE.md).

## Image-reuse policy enforcement validated — 2026-12-19

The enforcement changes are on `main` at `6bde8b6ede9a49c52c5dde823642c8d869aeeaec`. Basic Testing [#50477419229](https://github.com/zharia/orun/actions/runs/50477419229) passed, including the new static workflow-policy guards and focused Rust tests. Integration Testing [#50477419228](https://github.com/zharia/orun/actions/runs/50477419228) passed. These commits did not trigger Build Redox; only Basic and Integration Testing ran on the policy commit. The single pre-policy Build Redox run [#50466219358](https://github.com/zharia/orun/actions/runs/50466219358), originally triggered by a push, was still reported in progress at this update. The connected GitHub actions interface did not expose a workflow-cancellation operation, so that pre-existing run could not be cancelled here; it is not triggered or repeated by the new workflow configuration.


## Latest CI reconciliation — 2026-12-19 11:55 UTC

- Basic Testing [#50484038573](https://github.com/zharia/orun/actions/runs/50484038573) passed after adding the provenance collector fixture, explicit build-reason evidence guard, and sentinel-only workflow-trigger checks.
- Engineering Acceptance [#50484038471](https://github.com/zharia/orun/actions/runs/50484038471) and Integration Testing [#50484019061](https://github.com/zharia/orun/actions/runs/50484019061) passed.
- WS-10 host adapter/libssh2 acceptance [#50483902405](https://github.com/zharia/orun/actions/runs/50483902405) passed.
- The live guest run [#50482122384](https://github.com/zharia/orun/actions/runs/50482122384) remains active in the package-repository build step. Its latest available log shows it compiling the host `binutils-gdb` prerequisite after restoring the compatible source/build cache and downloading the already-published disk image. This is package/toolchain work, not a full Redox OS image build. The current run retains its original 30-minute limit; future runs use 120 minutes and can be explicitly triggered through `tests/redox/ws10-guest-acceptance-trigger` without rebuilding the OS.
- No Build Redox run has been triggered by these documentation, provenance, verifier or guest-workflow changes.


## Guest acceptance retry queued — 2026-12-19 11:58 UTC

The original guest run [#50482122384](https://github.com/zharia/orun/actions/runs/50482122384) has completed image resolution, download, checksum verification, kernel ABI verification, source validation and package setup. It is still compiling the SFTP package's required host/target toolchain dependencies; the last available output was GCC 13 `libgcc` compilation. This is package-build work, not an OS image build, and it has not invoked `make all`.

The original run was configured with a 30-minute timeout, which is inadequate for the first package-toolchain bootstrap. The explicit sentinel run [#50484386552](https://github.com/zharia/orun/actions/runs/50484386552) is queued behind it and uses the corrected 120-minute timeout. It resolves the same compatible published image; no Build Redox workflow was triggered. Basic Testing [#50484466060](https://github.com/zharia/orun/actions/runs/50484466060) passed after the sentinel and workflow guards were added.


## WS-10 guest retry started — 2026-12-19 12:03 UTC

The first consolidated guest run [#50482122384](https://github.com/zharia/orun/actions/runs/50482122384) timed out at its original 30-minute job limit while compiling the SFTP package's required host/target toolchain dependencies. It had already verified and downloaded the correct published Redox disk image; no OS build was invoked. The package build step had not yet completed, so no guest filesystem assertions were run.

The sentinel-triggered rerun [#50484386552](https://github.com/zharia/orun/actions/runs/50484386552) is now running with a 120-minute timeout. It restores the Redox source/build cache and resolves the existing published image. It must complete the package build and then the full guest filesystem/security matrix before WS-10 can be marked accepted. No Build Redox workflow was triggered.


## Source/build cache consumer miss — 2026-12-19

Build Redox [#50477156823](https://github.com/zharia/orun/actions/runs/50477156823) restored and saved a 14.8 GB compressed cache archive. The first WS-10 guest run [#50482122384](https://github.com/zharia/orun/actions/runs/50482122384) nevertheless reported `Cache not found` for its exact and prefix restore keys. The guest therefore bootstrapped package-build prerequisites from pinned sources. This is not a Redox disk-image rebuild: it downloaded and verified the already-published image #50477156823, and it did not invoke `make all`.

The archive size exceeds the nominal 10 GB Actions cache allowance and is not reliably retained/available. This is now a distinct cache-retention issue (TD-012). The active guest retry [#50484386552](https://github.com/zharia/orun/actions/runs/50484386552) continues against the same published image with a 120-minute timeout. The cache must be slimmed and a real guest cache hit demonstrated before claiming source/build cache reuse.


## CI and guest status — 2026-12-19 12:26 UTC

Basic Testing [#50486718809](https://github.com/zharia/orun/actions/runs/50486718809) and Integration Testing [#50486718821](https://github.com/zharia/orun/actions/runs/50486718821) passed after the repository-wide no-OS-build guard, exact cache-exclusion checks and provenance fixture changes. Engineering Acceptance [#50486588825](https://github.com/zharia/orun/actions/runs/50486588825) also passed.

WS-10 guest run [#50484386552](https://github.com/zharia/orun/actions/runs/50484386552) has verified the existing image and is still building the SFTP package and recursive dependencies. The source/build cache hit is not yet confirmed; the first guest run demonstrated a cache miss. This is package/toolchain bootstrap only. The guest workflow does not call `scripts/redox/build.sh` or `make all`, and no Redox disk image is being rebuilt.


## Build authorisation gate verified — 2026-12-19 12:31 UTC

The Redox build is now protected at three levels: the producer workflow has only a manual trigger with required `build_reason`; it passes that reason as `ORUN_BUILD_REASON`; and `scripts/redox/build.sh` refuses to run without it before performing any build work. Basic Testing [#50487235581](https://github.com/zharia/orun/actions/runs/50487235581) passed the negative invocation test (missing reason is rejected). Engineering Acceptance [#50487235489](https://github.com/zharia/orun/actions/runs/50487235489) and Integration Testing [#50487201750](https://github.com/zharia/orun/actions/runs/50487201750) passed. No Build Redox workflow has been triggered by these changes.


The active guest retry [#50484386552](https://github.com/zharia/orun/actions/runs/50484386552) has now confirmed the same source/build cache miss and absence of a cached `redox-base` OCI container. It is compiling only the package's required host/target toolchain and SFTP package. It has downloaded and verified the published OS disk image; no OS build target is being invoked.
