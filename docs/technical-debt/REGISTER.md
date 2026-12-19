# Technical debt and unresolved engineering questions

This register includes deliberate deferrals and gaps. It is not a defect list for code that does not yet exist.

| ID | Item | Impact | Planned resolution | Status |
|---|---|---|---|---|
| TD-001 | Project licence and governance undecided | External contributions and redistribution ambiguous | ADR and licence review before external contributions | Open |
| TD-002 | Machine authority and key-custody design decision pending | Identity continuity and recovery cannot be implemented safely until the authority model is approved | Review [identity specification](../specifications/identity.md), select cryptographic suite, key hierarchy, custody, rotation, revocation, recovery authority, clone and delegation semantics in an ADR | Draft complete; design decisions and owner approval pending — the specification defines required invariants and conformance tests but deliberately does not invent cryptography. |
| TD-003 | State taxonomy and persistence architecture require review/implementation | Snapshot, restore and migration correctness depend on explicit ownership and durability boundaries | Review [state and persistence specification](../specifications/state-and-persistence.md); implement generation, integrity, versioning and crash-boundary tests | Draft complete; architecture review and implementation evidence pending — authoritative, volatile, derived, host-bound, secret and audit state classes plus persistence invariants are specified. |
| TD-004 | Host compatibility profile requires review/implementation | Transfer target eligibility cannot be inferred from CPU/ABI alone | Review [host compatibility specification](../specifications/host-compatibility.md); implement versioned capability manifests, attestation/provenance and admission checks | Draft complete; architecture review and implementation evidence pending — required capability dimensions, admission outcomes and fail-closed rules are specified. |
| TD-005 | Threat model owner/security review and residual-risk acceptance pending | Security requirements are documented but not approved; unaccepted assumptions must not be treated as controls | Owner/security review the threat register, prioritise risks and explicitly accept, reject or assign residual risks | Draft complete; review pending |
| TD-006 | Independent Redox/QEMU boot and restart-persistence evidence | M1 requires clean-runner proof of userspace and durable state | Build only when explicitly authorised; boot the published image artifact and verify login, commands, filesystem write/read and restart persistence | **Closed —** Build Redox [#50477156823](https://github.com/zharia/orun/actions/runs/50477156823) produced the image; Boot Verification [#50483152360](https://github.com/zharia/orun/actions/runs/50483152360) passed both boots, ordinary commands, write/read and persistence read-back using the same disk image. No rebuild was used for acceptance. |
| TD-007 | Migration transaction and fencing implementation pending | Duplicate authoritative runtimes or stale writes could corrupt machine state | Review [migration specification](../specifications/migration.md); select atomic authority store/CAS primitive, implement monotonic epochs, durable journal and phase-by-phase fault injection | Draft complete; authority primitive decision, implementation and proof pending — restart-based phases, invariants, recovery and split-brain tests are specified. |
| TD-008 | Nix is optional development tooling, not the Redox build substrate | Treating Nix as a required target toolchain would misrepresent the supported build path | Keep the upstream rootless Podman build as the supported Redox image path; retain Nix only as optional developer tooling | Accepted constraint; not outstanding debt |
| TD-009 | Unicode brand may not be supported by every tool | Inconsistent display/identifiers | Use Ọ̀run in prose and ASCII orun in technical identifiers | Accepted constraint |
| TD-010 | Host-runner and transitive-source provenance | Mutable or unrecorded inputs weaken release attribution | Keep Debian base/snapshot pinned; capture complete package/tool and nested-source manifests; emit a transitive Cookbook SBOM; evaluate immutable host-runner provisioning | **Partially mitigated.** Existing image checksum, source/kernel revisions and core toolchain evidence are verified. The artifact lacks the package/container manifest and capture-status files. The collector now uses exact-path `safe.directory`, records capture status and has a synthetic nested-checkout fixture in Basic CI; future image publication fails closed without a non-empty manifest. Real-container collector output remains unverified, and provider-managed runner identity plus complete transitive Cookbook SBOM remain open. Do not rebuild the existing OS image solely to regenerate metadata. |
| TD-011 | Live Redox SFTP guest filesystem acceptance pending | Host tests do not prove the complete Redox-side filesystem contract | Against the published compatible guest image, pass installation, host-key rejection, authentication, registration, confinement, read/write, rename, truncate, append, unlink, mkdir and rmdir | **Open; cold toolchain bootstrap underway.** Host adapter/libssh2 acceptance passed in [#50485393006](https://github.com/zharia/orun/actions/runs/50485393006), [#50499771925](https://github.com/zharia/orun/actions/runs/50499771925) and [#50500625576](https://github.com/zharia/orun/actions/runs/50500625576). Guest run [#50498222175](https://github.com/zharia/orun/actions/runs/50498222175) passed prerequisites, source validation, published-image resolution/download, checksum/kernel verification, pinned checkout preparation and lockfile checks. Its cache restore missed; current logs show it rebuilding the Redox prefix via `host:binutils-gdb`/`binutils-install`. The SFTP daemon package itself and guest matrix have not started. It reuses image #50477156823 and may not rebuild Redox. |
| TD-012 | Redox source/build cache retention for guest consumers | The prior 14.8 GB cache missed the guest consumer, forcing repeated package-toolchain bootstrap | Use a dedicated compact SFTP guest cache with one emitted path manifest for restore/save; retain the prefix/toolchain and SFTP dependency targets, exclude unrelated desktop outputs, mutable sccache and disk image; provide a one-time broad-cache migration fallback; verify archive size and a subsequent restore hit | **Compact guest cache wired; verification open.** The guest workflow now uses `scripts/redox/sftp-cache-paths.txt` via `emit-sftp-cache-paths.sh` for the same compact path manifest on restore and save. It retains `.git`, `.config`, provenance markers, the container `/root` toolchain, Redox prefix, host build tools and the SFTP daemon/libssh2/OpenSSL/zlib/zstd target trees; it excludes the desktop package tree, mutable sccache, container image stamp and disk image. A one-time fallback can restore the broad guest cache written by the active old-workflow run #50498222175, then save the compact cache after package compilation. The old Build Redox cache #50477156823 is incompatible because it was saved under a different path manifest. Basic and Integration Testing passed on #50501067491 and #50501067426. The compact archive size and a subsequent restore hit remain unverified. No OS rebuild is authorised for cache recovery. |

Each entry should have evidence, impact, workstream, proposed resolution and status. Close only when the underlying risk is resolved, not merely documented.

## Current execution update — 2026-12-19

The extended image build [#50349038770](https://github.com/zharia/orun/actions/runs/50349038770) completed its 210-minute job without producing an image. This was a real source-build failure, not a timeout: the upstream `installer-gui` Cargo manifest is nested under the separately built `installer` package. The existing host-tools patch makes the parent installer an explicit Cargo workspace root, while the GUI package is deliberately excluded from that parent package. Cargo consequently refused to build `gui/Cargo.toml` because it detected the parent workspace but the GUI package was not a member. The ordinary installer package itself compiled successfully.

The correction extends `0003-fstools-cargo-workspace-boundary.patch` to give `installer/source/gui/Cargo.toml` its own explicit `[workspace]` boundary, matching the existing treatment of the installer and RedoxFS packages. Patch validation and Basic CI now guard this exact path. The build workflow's cache invalidation has also been narrowed: a change to Ọ̀run's Redox target configuration discards compiled outputs, while local recipe/kernel patches retain the large compatible build tree and rely on Cookbook's dependency fingerprints to rebuild affected packages. This preserves the reusable cache produced by #50349038770 instead of needlessly repeating the multi-hour toolchain build.

The run successfully exported the OCI base container and saved its run-scoped cache (the cache archive completed at 100%; the earlier sccache archive failure belongs to #50344650215, not this run). It uploaded build diagnostics but no disk-image artifact. Both automatic post-build workflows were therefore correctly skipped because the build conclusion was failure; no QEMU boot or guest SFTP acceptance occurred. The next image build must pass before either acceptance gate can execute.

### Cached host-tool invalidation — 2026-12-19

A restored Redox build cache can contain an existing `build/fstools` directory. Merely patching `mk/fstools.mk` does not force GNU Make to rerun that directory target, because the makefile is not itself a prerequisite of the target. `prepare.sh` now compares the SHA-256 of the workspace-boundary patch with a build-cache marker and removes only `build/fstools` when the marker is absent or stale; the host Cargo target cache (`build/fstools-target`), compiler/toolchain, OCI image and other Redox build outputs remain reusable. `build.sh` records the patch hash in build evidence and writes the marker only after a successful complete image build. This ensures the new GUI `[workspace]` declaration is actually applied on the resumed build and prevents an unsuccessful build from falsely certifying the cache.


## Execution update — 2026-12-19 00:25 UTC

See [canonical execution status](../EXECUTION_STATUS.md). The current cold image build has a cache miss rather than a code/preflight failure; the workspace patch and narrow cache invalidation are guarded by Basic CI. Do not claim M1 or WS-10 complete until their separate live-guest workflows produce passing evidence. TD-010 (hermetic upstream container and transitive package provenance) remains a distinct reproducibility debt; it is not silently waived by the current build.


## Cache storage finding — 2026-12-19

The Build Redox cache upload in #50349038770 transmitted 11,815,989,905 bytes. GitHub's default repository cache allowance is 10 GB, so the subsequent cache miss in #50415412713 is consistent with automatic eviction. The cache path is now reduced by excluding the base OCI archive, final disk image, host Cargo registry/git directories and sccache. The WS-10 guest workflow no longer writes a duplicate full source/build cache and now restores from the canonical broad Build Redox prefix. The next Build Redox run reports uncompressed component sizes; the cache work remains open until the saved archive is actually restored by a subsequent run.


## Website QA and photo-credit closure — 2026-12-19

Pages run #50419376475 passed the browser gate and deployed successfully; its desktop/mobile screenshot set was inspected. The homepage, Why and security-operations photo credits are now verified and displayed adjacent to their imagery. The Why-page parallax image was replaced with a source-verified photograph, and the expanded browser suite checks image loading, credits, reduced-motion page fade and mobile navigation. The updated Pages run #50420063008 is queued for final verification and deployment. The manual screenshot review of the refreshed ten-image artifact remains pending.


Current website QA is tracked in [docs/design/WEBSITE.md](../design/WEBSITE.md): browser acceptance and first screenshot inspection passed in #50419376475; the verified-photo-credit refresh and ten-screenshot suite are running in #50420063008. TD-010 (hermetic container and transitive package provenance) remains separate and open.


The original TD-002/003/004/007 wording (“undefined” or “not specified”) is superseded: the four architecture specifications exist and now define requirements and conformance boundaries. They remain open because a draft is not an approved architecture decision or a verified implementation. Do not treat these as missing-documentation tasks; the remaining work is review, decision, implementation and evidence.


The provenance design and acceptance boundary are specified in [BUILD_PROVENANCE.md](../specifications/runtime/BUILD_PROVENANCE.md). TD-010 is reduced but not closed until the next successful build uploads the manifest and the remaining host-runner/transitive-source provenance gaps are dispositioned.


## Build provenance failure analysis — 2026-12-19 08:34 UTC

Build [#50423253019](https://github.com/zharia/orun/actions/runs/50423253019) was not a compiler failure: the pinned Debian build container could not validate the TLS certificate chain presented by the Debian snapshot endpoint. The apt indexes were consequently unavailable and the base-container package install failed. The evidence artifact was inspected; it contains no image checksum or container image identity and records exit status 2. The uploaded image-artifact step correctly found no disk image. The compact cache was only 44 MiB uncompressed and 12,130,190 bytes transmitted, but no later run has yet restored this exact cache entry.

Corrective patch `0006-mount-host-ca-bundle.patch` supplies the host trust store read-only to Podman build/runtime containers without disabling TLS verification. `prepare.sh` now requires the host CA bundle and invalidates the container tag when either the patch or bundle digest changes. `build.sh` records both digests in `run.env`. The preflight downloads the exact pinned upstream makefile and checks the patch application. Basic CI also guards the new provenance fields. This is a trust boundary change, not a hermeticity claim: runner CA bundle digest is now captured, while the hosted runner image remains provider-managed.

The corrected build is being exercised in [#50465840676](https://github.com/zharia/orun/actions/runs/50465840676); its source snapshot predates the final evidence-field correction. The latest corrected-source build [#50465869615](https://github.com/zharia/orun/actions/runs/50465869615) is queued behind it. Do not close TD-006/TD-010 until a successful build produces a checksum-verified image and provenance artifact, a subsequent run restores the compact cache, and QEMU/guest SFTP acceptance passes.


## Debian bootstrap recovery — 2026-12-19 08:36 UTC

The attempted host CA mount did not resolve the container's TLS verification failure; run #50465992996 proves the certificate error remained. The mount patch and associated cache/evidence wiring were removed. The corrected approach uses Debian snapshot's documented HTTP transport only for APT bootstrap, while preserving the immutable snapshot, `Signed-By` Debian archive keyring and mandatory APT signature/hash verification. The build installs `ca-certificates` from that authenticated archive for later HTTPS downloads. CI preflight checks all three pinned HTTP Release endpoints, applies the patch to the pinned upstream Containerfile, asserts the keyring and CA package, and rejects insecure APT configuration. Do not close TD-006 or TD-010 until a successful image/provenance artifact, subsequent cache restore, QEMU restart-persistence proof and guest SFTP acceptance are recorded.


## Current evidence reconciliation — 2026-12-19 11:50 UTC

- TD-006 is closed by independent QEMU boot, userspace and restart-persistence evidence. The boot verifier's prompt matcher was corrected to recognise Redox's non-root `$` prompt as well as the previous `#` form.
- The build cache is no longer merely configured: Build Redox #50477156823 restored 14,877,738,546 bytes from a compatible cache and saved 14,878,510,430 bytes under its run-specific key. The actual disk image is a separate 650 MiB artifact.
- TD-010 remains open. The image's checksum and core build provenance are verified, but the package manifest was absent from the artifact because the previous nested-checkout collector stopped on Git's dubious-ownership protection. The collector is fixed and has a synthetic regression fixture. No OS rebuild is authorised merely to regenerate this evidence.
- TD-011 remains open. Guest run #50498222175 is compiling the SFTP package against the existing published image; guest installation and the complete filesystem/security matrix have not yet run. It does not build the OS.
- The governing rebuild prohibition is [REDOX_IMAGE_REUSE_POLICY.md](../specifications/runtime/REDOX_IMAGE_REUSE_POLICY.md). Only an explicit manual Build Redox dispatch with a task-specific reason may create a new OS image.


### WS-10 retry — 2026-12-19 12:03 UTC

The first guest run timed out during the package/toolchain bootstrap; it had already downloaded and checksum/kernel-verified the published image. The corrected sentinel rerun is active with 120 minutes. This is not a Redox OS image build. The guest job is compiling the SFTP application and its required Cookbook dependencies before exercising the unmodified guest.


### WS-10 300-minute retry — 2026-12-19 14:15 UTC

Guest run [#50497549173](https://github.com/zharia/orun/actions/runs/50497549173) was superseded during fallback source-pin hardening. Current run [#50498222175](https://github.com/zharia/orun/actions/runs/50498222175) uses its triggering commit as package source, has verified the existing image and is compiling the SFTP package and recursive dependencies. The guest cache save follows the provenance-fingerprint step and is conditioned on successful package compilation and fingerprint capture. No Redox OS build was invoked.


### SFTP source revision correction — 2026-12-19 14:21 UTC

The patch's default recipe revision `aec70ccd502ced71013f61e60908070c23ea4d38` predated later daemon, core, libssh2 and Redox scheme changes. The guest workflow already overwrites it with the triggering `GITHUB_SHA` before package compilation. The fallback pin is now `80eeb933b012da3b895daaa9ef08df70f36d5747`; all 14 SFTP package files, including tests, match current `main`, and Basic CI enforces that equality. Guest run #50497549173 was superseded during this hardening, not because its workflow-selected source was stale. Current run [#50498222175](https://github.com/zharia/orun/actions/runs/50498222175) uses its triggering commit and the existing image.


### Guest verifier completeness — 2026-12-19 14:31 UTC

The previous verifier's conditional rename fallback did not exercise both absolute and relative rename paths. Both are now independent guest operations with read-back checks and host-side source-removal assertions. The evidence JSON/environment records the exact package source commit. Basic and Integration Testing passed; the active package-build run predates this verifier change, so the next cached-image guest run must exercise the revised matrix.


## TD-012 cache manifest diagnosis — 2026-12-19 14:33 UTC

Build Redox #50477156823 saved a 14,877,738,546-byte cache using a path manifest that included recipe source trees and archives. The current guest restore excludes those paths. Since GitHub cache versioning includes the path manifest, the old producer entry cannot satisfy the guest restore; this explains the explicit misses in #50497549173 and #50498222175. The current Build Redox and guest workflow definitions now use aligned exclusions. The historic 14.9 GB archive remains a possible quota risk, but the corrected archive size has not yet been measured.

The active guest run is rebuilding the prefix toolchain, with logs showing `host:binutils-gdb` and `binutils-install`. The SFTP daemon package has not yet begun compiling. Its successful package-build step can seed a cache using the corrected manifest. Verify the resulting archive size and a subsequent guest restore hit before closing TD-012. No OS image rebuild is required for this cache recovery.


## TD-012 compact guest cache workflow — 2026-12-19 14:50 UTC

The guest workflow now has a dedicated compact SFTP cache namespace (`ws10-redox-sftp-<OS>-<commit>`) whose restore and save steps consume the same emitted path list. The manifest retains the pinned Redox checkout's Git metadata and configuration, cache provenance markers, container `/root` toolchain home, prefix cross-toolchain, host build tools and the transitive SFTP package target trees. It excludes unrelated desktop package outputs, mutable sccache, the OCI container image and the final disk image. A one-time fallback attempts to restore the broad cache written by the previous guest workflow; if that cache is available, the new workflow can migrate it into the compact namespace after a successful package build. Basic Testing and Integration Testing passed on #50501067491 and #50501067426. The active run #50498222175 still uses the previous workflow revision and is building the prefix toolchain; its package build, cache save, guest matrix and outcome remain pending. Verify the compact archive size and a subsequent consumer hit before closing TD-012.
