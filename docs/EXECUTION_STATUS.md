# Execution status

**As of:** 2026-12-19 01:22 UTC
**Canonical branch:** `main`  
**Observed HEAD:** `162e523926ab9bd729cc91d56838a1f25107ba30`

This file is the concise, current execution record. Milestone completion is evidence-based; a successful source build, host test, cross-compile or workflow configuration check is not a substitute for live guest acceptance.

## Current state

| Work item | State | Evidence / completion boundary |
|---|---|---|
| M0 — governance and security baseline | **Blocked on owner review** | ADR-0005 proposes Apache-2.0 with DCO; no licence is selected or implied. The threat model is a review draft. The owner/security reviewer must disposition authority/fencing, identity-key custody/recovery, malicious-host confidentiality and supply-chain trust roots. The decision packet and explicit residual-risk register are documented; approval remains yours. |
| Architecture specifications | **Drafts complete; architecture review and implementation evidence open** | Identity/key authority, state/persistence, host compatibility and restart-based migration specifications now define required invariants, failure handling and conformance tests. See [identity](specifications/identity.md), [state](specifications/state-and-persistence.md), [host compatibility](specifications/host-compatibility.md) and [migration](specifications/migration.md). The remaining work is owner/architecture decisions and implementation proof, not missing specification documents. |
| M1 — Redox/QEMU golden path | **Build in progress; guest acceptance pending** | Build Redox [#50415412713](https://github.com/zharia/orun/actions/runs/50415412713) remains active from a cold cache under the earlier 210-minute limit. The installer-GUI workspace correction is in place. The earlier follow-up was superseded while the provenance collector was being hardened. Consolidated run [#50423253019](https://github.com/zharia/orun/actions/runs/50423253019) is pending behind the active build; it uses the 300-minute timeout, compact-cache policy, pinned Debian base digest/snapshot and complete container/source provenance capture. No new image or independent QEMU boot/persistence evidence is available yet. |
| WS-10 — Redox SFTP client scheme | **Host acceptance green; live guest acceptance pending** | Host/adapter acceptance [#50421810488](https://github.com/zharia/orun/actions/runs/50421810488) passed. The complete guest matrix remains gated on the newly built ABI-compatible image. |
| Build provenance / TD-010 | **Container inputs pinned; evidence capture implemented; build verification pending** | Debian Trixie amd64 base manifest and fixed APT snapshot are applied by patch `0005`; Basic CI preflights the patch and snapshot Release metadata. `build.sh` captures container image/layer identity, Containerfile hash, APT sources, installed package/version manifest, toolchain versions, nested Git checkout revisions, cookbook recipe/lockfile hashes and GitHub runner image identity under `.orun/evidence/container-provenance/` and `run.env`; embedded credentials in source URLs are redacted before artifact publication. Build Redox [#50423253019](https://github.com/zharia/orun/actions/runs/50423253019) must prove the evidence is present in the uploaded artifact. GitHub-hosted runner image and a unified transitive cookbook source SBOM remain residual gaps; see [BUILD_PROVENANCE.md](specifications/runtime/BUILD_PROVENANCE.md). |
| Redox build-cache correction | **Policy implemented; size/restore verification pending** | The previous cache archive was 11.8 GB, above GitHub's default 10 GB repository allowance. The current policy excludes the base OCI archive, final disk image, host Cargo registries and mutable sccache; Build Redox is the sole writer and WS-10 workflows restore from its broad prefix. Validation build [#50422403822](https://github.com/zharia/orun/actions/runs/50422403822) is queued behind #50415412713. The new archive size and a subsequent successful restore are not yet evidenced. |
| Public website browser acceptance | **Passed; deployed; manual visual review complete** | Pages [#50419376475](https://github.com/zharia/orun/actions/runs/50419376475) passed the first gate. The expanded suite [#50420799641](https://github.com/zharia/orun/actions/runs/50420799641) passed, deployed the verified photo credits and uploaded ten screenshots. The artifact was inspected, including the desktop parallax viewport and mobile layouts. |
| Basic / engineering / integration checks | **Green on latest documented source** | Basic Testing [#50422635685](https://github.com/zharia/orun/actions/runs/50422635685) passed, including the exact upstream patch application and Debian snapshot Release metadata checks. Engineering Acceptance [#50422635645](https://github.com/zharia/orun/actions/runs/50422635645), Integration Testing [#50421946692](https://github.com/zharia/orun/actions/runs/50421946692) and WS-10 host acceptance [#50421810488](https://github.com/zharia/orun/actions/runs/50421810488) passed. |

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
