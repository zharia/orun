# WS-10 Redox SFTP implementation and acceptance audit

**Status:** libssh2 transport, Redox scheme adapter and host acceptance are implemented; the kernel ABI pin is satisfied by published image #50477156823. Final live guest filesystem acceptance is running against that existing image; no further OS build is required.  
**Scope:** Outbound SFTP client scheme only. No inbound SFTP server or local filesystem export.

This document is the current authoritative audit. Earlier investigative checklists and hypotheses have been consolidated here; they must not be treated as still-open work when later evidence has resolved them.

## 1. Latest definitive guest finding

Guest run [#50317077183](https://github.com/zharia/orun/actions/runs/50317077183) restored the compatible Redox cache, built and published the daemon package, installed it in an unmodified guest, rejected the deliberately incorrect host key, authenticated with the configured password, initialised SFTP, registered the scheme, listed the remote directory, rejected the outside-root symlink, handled the dangling symlink, and read the host-created file.

It failed on the first guest-created file. The corrected daemon log records:

```text
orun-sftp-redox: profile openat rejected flags=0x70201a4, fcntl_flags=0x0
```

This is the actual failure point. The flags decode as:

- `O_WRONLY` = `0x00020000`
- `O_CREAT` = `0x02000000`
- `O_TRUNC` = `0x04000000`
- `O_CLOEXEC` = `0x01000000`
- creation mode `0644` = `0x1a4`

The scheme's accepted mask omitted the low twelve POSIX creation-mode bits. Redox/Ion therefore received `EOPNOTSUPP` in `open_at_path`, before the backend OPEN or WRITE operation. This was not an SSH transport failure, an OpenSSH server rejection, or a libssh2 `File::write` failure. The previous inference from the stale diagnostic snapshot was incorrect.

## 2. Corrections now committed

- The Redox adapter accepts the low twelve creation-mode bits while continuing to reject unsupported open/status flags.
- `OpenOptions` carries the requested mode.
- The libssh2 backend passes that mode to SFTP file creation.
- Directory creation now carries and passes its requested mode as well.
- The default `OpenOptions` mode is `0644`, while an explicit mode of zero remains representable.
- Host adapter regressions cover file mode propagation, directory mode propagation, profile-root mutation rejection, and deliberate rejection of unsupported nonblocking flags.
- The OpenSSH backend contract asserts that file and directory creation modes survive the SFTP round-trip.
- The guest verifier now captures the daemon log after the failing operation, rather than retaining a stale readiness snapshot.
- The verifier waits for the explicit command-completion marker or Ion's explicit pipeline/redirection error. It does not use prompt redraws as a completion signal.
- The guest acceptance workflow was initially manual-dispatch plus one dated acceptance sentinel. It now also triggers once after a successful main-branch Build Redox run; ordinary source-code pushes still do not boot QEMU. Code commits and host-side checks cannot accidentally trigger a guest boot.

## 3. CI evidence

- Guest failure and diagnosis: [#50317077183](https://github.com/zharia/orun/actions/runs/50317077183).
- The last completed full adapter acceptance, [#50321175240](https://github.com/zharia/orun/actions/runs/50321175240), passed native adapter tests, Cookbook patch validation, the complete libssh2/OpenSSH backend contract, Redox cross-compilation, daemon configuration and secret-handling tests, and lockfile publication.
- Fast acceptance [#50321175285](https://github.com/zharia/orun/actions/runs/50321175285) passed the SFTP test build, SFTP unit tests and acceptance-framework tests, but failed the libssh2 rustfmt check. The formatting discrepancy was corrected in commit `25d2a526`.
- Consolidated host acceptance [#50322294546](https://github.com/zharia/orun/actions/runs/50322294546) passed after the mode, unsupported-flag and profile-root regression changes: adapter tests, Cookbook patch validation, full OpenSSH backend contract, Redox cross-compilation, daemon configuration/secret tests and lockfile publication all passed. Basic Testing [#50322375959](https://github.com/zharia/orun/actions/runs/50322375959) and Integration Testing [#50322375870](https://github.com/zharia/orun/actions/runs/50322375870) also passed after the manual-only workflow guard and verifier checks.

The guest workflow remains capped at 30 minutes and reuses the fingerprinted Redox build cache. Ordinary code pushes do not trigger it; a successful image build triggers one consolidated run, with manual dispatch and the dated sentinel retained for explicit reruns. The base-image build is a separate WS-01 dependency; the kernel ABI defect means a corrected image rebuild is required before the final WS-10 guest run.

## 4. Current implementation contract

The current host-tested and cross-compiled implementation provides:

- Per-profile outbound SSH connections with exact OpenSSH host-key blob pinning and password authentication from a protected runtime secret file.
- SFTP v3 file open, read, write, create, truncate, append, close, metadata and sync operations.
- Directory open, snapshot enumeration, create and remove.
- Rename, unlink, stable per-open directory iteration and explicit Redox errno mapping.
- `O_STAT` metadata-only handles, `O_CLOEXEC`, `O_NOFOLLOW`, and creation mode propagation.
- Explicit rejection of unsupported nonblocking/status flags rather than silently weakening their semantics.
- Lexical traversal rejection and remote REALPATH/root-boundary checks.
- A synchronous scheme service with bounded network operation retries and timeouts.

## 5. Deliberate limitations and deferred work

These are documented constraints or future hardening items, not reasons to keep repeating the guest build:

- The scheme dispatch loop is synchronous and serialises requests. Concurrent remote-writer throughput and multi-profile stress are future performance work.
- SFTP v3 does not provide portable atomic directory-handle-relative OPEN/RENAME/UNLINK operations. A malicious concurrent remote writer can race client-side REALPATH checks. Deployments requiring strong isolation must use a server-side chroot or equivalent export boundary.
- Live guest stress of process detach/close callbacks and abrupt transport-loss cleanup remains future lifecycle hardening. The current source path is reviewed and resource cleanup is RAII-backed.
- Unsupported nonblocking descriptor semantics remain explicitly unsupported; they return `EOPNOTSUPP`.

## 6. Only remaining acceptance gate

The previous host CI batch passed, but the renameat2 correction is not yet host-CI validated. First complete the adapter tests, OpenSSH overwrite/no-replace contract, Redox cross-compilation and verifier checks for this entire change set. Only when that batch is green, run **one** deliberate guest acceptance against the resulting `main` commit. The existing verifier exercises:

1. Package repository verification and installation in an unmodified Redox guest.
2. Wrong-host-key rejection, correct host-key acceptance, password authentication and SFTP initialisation.
3. Scheme registration and remote directory enumeration.
4. Outside-root and dangling symlink behaviour.
5. Host-to-guest read and guest-to-host create/write/read-back.
6. Existing-file truncate, append ordering, rename, unlink, mkdir and rmdir.

Inspect the final evidence bundle, including the daemon log captured after the last filesystem operation. Close WS-10 only if that single run passes all assertions. If it fails, treat the complete evidence bundle as one diagnosis; do not resume one-operation-at-a-time guest runs.


### Follow-up host regression correction

Host run [#50322006302](https://github.com/zharia/orun/actions/runs/50322006302) caught an error in the newly-added profile-root rename test, not in the implementation: its destination `renamed-profile` selected a nonexistent profile and correctly returned `ENOENT`. The test was corrected to rename the profile root to `archive/renamed-profile`, keeping both paths within the same configured profile. The full adapter/host acceptance run [#50322294546](https://github.com/zharia/orun/actions/runs/50322294546) then passed all steps.


### Final guest-run harness failure — run 50323343521

The consolidated run restored the Redox cache, verified the base image, built and published the SFTP package, passed the host OpenSSH contract, and reached the guest. The guest step failed before package installation, at the preflight command `ls /usr/bin/orun-sftp-daemon`. The new verifier's fail-fast branch treated Ion's interactive prompt redraw—emitted while the line editor was echoing the command—as proof that the command had returned. The command had not executed. The daemon log is consequently empty apart from the failed log-refresh diagnostic; no SFTP daemon started and no guest filesystem operation was attempted. This run provides no evidence against the creation-mode correction.

The verifier now waits only for the completion sentinel or the explicit `ion: pipeline execution error:` diagnostic. It no longer matches the prompt during command entry. Basic Testing [#50324743466](https://github.com/zharia/orun/actions/runs/50324743466) passed Python compilation and the static verifier guard; Integration Testing [#50324743536](https://github.com/zharia/orun/actions/runs/50324743536) also passed. The verifier correction is therefore host-validated. One final guest acceptance is now authorised through the dated sentinel; no further iterative guest runs are planned.


### Consolidated guest contract — run 50325386705

The verifier correction was host-validated, and the next single consolidated guest run [#50325386705](https://github.com/zharia/orun/actions/runs/50325386705) advanced materially: it restored the compatible Redox cache, verified the pristine base image, built and published the package, passed the host OpenSSH contract, installed the package in the unmodified guest, rejected the wrong host key, authenticated with the pinned key/password configuration, registered `/scheme/sftp`, listed the remote directory, enforced symlink confinement, read the host file, and wrote/read back a guest-created file.

The run then failed at rename. Redox `mv` returned `EINVAL` (`Invalid input`) and the destination did not exist. The daemon trace shows the parent directory opened but no rename-dispatch diagnostic, so the available evidence does not yet distinguish syscall argument/dirfd resolution from the backend. The host OpenSSH backend's own rename test passed; the failure is in the Redox scheme/syscall integration or its invocation, not the SSH transport.

The failure is now traced to Redox relibc's `renameat2` contract: `renameat2` passes `RENAME_NOREPLACE` (`0x01`) through to `frenameat`, but the scheme rejected every non-zero flag. The upstream call path is visible in [relibc's Redox `renameat2` implementation](https://github.com/redox-os/relibc/blob/b719574625daa894b4467a947c45fc4b3bd2d1f1/src/platform/redox/mod.rs) and its [flag definition](https://github.com/redox-os/relibc/blob/b719574625daa894b4467a947c45fc4b3bd2d1f1/src/header/stdio/constants.rs). The scheme now accepts `RENAME_NOREPLACE` while preserving the backend's no-overwrite guarantee; unknown flags remain rejected. The adapter test that previously opened the wrong directory was also corrected to use the fixture's actual `/srv/root/sub` file location. Tests now cover both ordinary dirfd-relative rename and the relibc no-replace flag, plus rejection of unsupported flags. The verifier captures and validates each command's exit status before proceeding, and Basic CI statically guards these semantics. The remaining guest contract (truncate, append, remove, mkdir/rmdir) has not yet been exercised live; host-side tests cover the backend and adapter primitives. No further guest run is authorised until the complete host-side batch passes.


### Host OpenSSH contract follow-up — dangling symlink metadata

The first adapter batch after the rename correction passed all native scheme tests but the live host OpenSSH contract exposed a second issue: the `metadata()` path used the canonical target returned by SFTP REALPATH for its final LSTAT. That incorrectly looked up the target of a dangling symlink rather than the symlink directory entry itself, returning `NotFound`. The fix now canonicalises the entry path, separately validates the followed target against the configured root, then issues LSTAT against the entry path. This preserves the no-follow metadata contract while still rejecting an escaping symlink target. The host contract now also explicitly verifies that rename refuses to overwrite an existing destination. The next host batch must pass formatting, scheme adapter, OpenSSH transport, Redox cross-compilation and daemon tests before any further guest acceptance.


### Rename ABI failure — run 50325386705

The final guest run passed the verifier preflight, package build/publication, host OpenSSH contract, guest package installation, daemon startup, scheme registration, remote listing, host-to-guest read, and guest-to-host file create/write/read-back. It then failed at `mv` with `Invalid input`; the destination was not created.

The Redox ABI investigation identified the missing operation flag. Redox relibc implements `renameat2` by resolving each parent directory to a scheme directory handle and calling `frenameat` with its flags. It supports `RENAME_NOREPLACE` and passes that bit to the scheme. The adapter previously rejected every non-zero rename flag, so Redox's ordinary `mv` path could not complete even though direct host tests used flags zero.

The correction now:
- accepts `RENAME_NOREPLACE` and rejects other unsupported rename flags;
- resolves source and destination relative to open directory handles;
- passes no-replace semantics through the core backend contract;
- uses SFTP overwrite semantics for ordinary POSIX rename and no-overwrite semantics for `RENAME_NOREPLACE`;
- canonicalises mutation paths under the configured remote root while preserving the final symlink entry.

Regression coverage now includes dirfd-relative rename, ordinary replacement, no-replace collision handling, unsupported flags and final-symlink-safe mutation paths. The OpenSSH contract additionally exercises actual destination replacement. These changes are not yet host-CI validated. Do not modify the dated guest trigger or run the guest again until the complete host CI batch is green.


### SFTP v3 replacement semantics — OpenSSH host run 50328938036

The host OpenSSH contract then exposed a separate backend defect: `ssh2::Sftp::rename` with `RenameFlags::OVERWRITE` sends `SSH_FXP_RENAME`; for SFTP v3 the flags field is not transmitted. OpenSSH's SFTP v3 server therefore rejected replacement with `SSH_FX_FAILURE`, even though the Rust API appeared to request overwrite. This is not a Redox scheme issue. The backend now sends the explicit `posix-rename@openssh.com` extended request on a dedicated SFTP subsystem channel for `replace_existing=true`; the standard `SSH_FXP_RENAME` path remains the no-replace operation. The channel packet framing is bounded and validates response type/request ID/status. The host OpenSSH contract already exercises both replace and no-replace cases. The implementation and packet helpers now use bounded partial-read/write loops that preserve offsets across `WouldBlock` and `Interrupted`; subsystem startup, channel creation and close operations use the existing bounded libssh2 EAGAIN retry driver. This is required because the Redox session remains nonblocking after handshake. Unit regressions simulate partial writes/reads and an EAGAIN between chunks. The implementation is awaiting the complete CI batch; no guest run is authorised until formatting, adapter, host OpenSSH, Redox cross-compile and daemon checks pass.


### Consolidated host gates passed — final guest acceptance authorised

The full host-side correction batch is green. [WS-10 adapter/host acceptance #50330187133](https://github.com/zharia/orun/actions/runs/50330187133) passed native adapter tests (including dirfd-relative rename, ordinary replacement, `RENAME_NOREPLACE`, collision preservation, unsupported flags and nonblocking partial channel I/O), cookbook patch validation, the chrooted OpenSSH contract (including POSIX replacement and no-replace), Redox cross-compilation, and daemon configuration/secret handling. [Basic Testing #50330206732](https://github.com/zharia/orun/actions/runs/50330206732), [Integration Testing #50330206474](https://github.com/zharia/orun/actions/runs/50330206474), and [Engineering Acceptance #50330115040](https://github.com/zharia/orun/actions/runs/50330115040) passed as well. The only remaining acceptance is live Redox guest execution of the complete sequence: package install/authentication, host-key rejection, scheme registration, listing/read, symlink confinement, write/read-back, rename, truncate, append, delete and directory create/remove. The verifier now checks each command's exit status and captures daemon diagnostics. One consolidated guest run is now authorised; no iterative guest-debugging runs are planned.

### Final guest-run verifier correction — run 50330690121

The final guest run [#50330690121](https://github.com/zharia/orun/actions/runs/50330690121) passed cache/source validation, base-image integrity, package compilation/publication, host OpenSSH transport and repository serving. It did not install the package or start the daemon. The verifier stopped at its intentional pre-install probe `ls /usr/bin/orun-sftp-daemon`, whose expected result is `ENOENT`/exit status 2 because the base image must not contain the daemon before package installation. The new command-status enforcement correctly surfaced the non-zero status but had no way to declare an expected failure. The same harness also intentionally expects non-zero from `cat` on the outside-root and dangling symlinks. All three expected outcomes are now explicit: `run_command` accepts `expected_status` (default 0), with 2 for the absent pre-install binary and 1 for each expected symlink read failure. Every other command still requires exit status 0. No SFTP daemon was started and no SFTP operation was attempted in this run. Basic CI now guards these expected-status call sites. The next guest acceptance remains gated until the complete host-side CI batch passes; no incremental guest-debugging run is planned.


### Expected-status verifier correction validated

The expected-status correction for the pristine-image preflight and negative symlink probes passed [Basic Testing #50331961482](https://github.com/zharia/orun/actions/runs/50331961482), [Integration Testing #50331762483](https://github.com/zharia/orun/actions/runs/50331762483), and [Engineering Acceptance #50331961441](https://github.com/zharia/orun/actions/runs/50331961441). The complete adapter/OpenSSH/Redox target/daemon batch [#50330187133](https://github.com/zharia/orun/actions/runs/50330187133) remains green; no product code changed after that run. The only remaining acceptance is one consolidated live Redox guest run. The dated sentinel is to be advanced once after this documentation update; no iterative guest runs are planned.


### Guest TCP probe expected status — run 50332233955

The next consolidated guest run [#50332233955](https://github.com/zharia/orun/actions/runs/50332233955) passed package installation and the deliberate wrong-host-key rejection, then established a TCP connection from Redox to `10.0.2.2:2222`. The verifier used curl to send HTTP to this SFTP-only port; curl reported the expected receive failure (exit 56) after logging `Established connection to 10.0.2.2`. The new command-status checker incorrectly expected zero, so the run stopped before starting the real SFTP daemon. This is a verifier expectation defect, not a transport-connectivity failure. The probe now explicitly expects exit 56 and still requires the established-connection marker; other commands continue to require zero unless a specific expected status is declared. No live SFTP operation occurred. Basic CI guards the status-56 call site; host CI must pass before another guest acceptance.


### Consolidated guest run 50341183777 — kernel ABI pin mismatch

Run [#50341183777](https://github.com/zharia/orun/actions/runs/50341183777) passed package installation, wrong-host-key rejection, TCP reachability, authentication, SFTP setup, scheme registration, listing, confinement, dangling-link handling, host read and guest write/read-back. It failed at remote rename with the user-visible `EINVAL`; the verifier stopped at that operation, so truncate, append, unlink, mkdir and rmdir were not exercised.

The previous diagnosis blaming redox-scheme's default translator was incorrect. Inspection of the actual guest kernel pin found the defect: the image contains kernel revision `260f55f076d2fe62c03ec30c1378ca7546336c73`. Its `syscall/src/flag.rs` defines `StdFsCallKind` only through `GetLock = 14`; it has no `Frenameat = 15` or `Flinkat = 16`. The kernel's `UserScheme::translate_std_fs_call` resolves the kind with `StdFsCallKind::try_from_raw` and rejects an unknown kind before queuing a request to the userspace scheme. This explains why the daemon log records the parent directory OPEN but no `RENAME request` and why the OpenSSH server receives no rename operation.

The pinned `redox-scheme 0.12.0` parser already has dedicated multi-ID decoding for `Frenameat` and dispatches it to `SchemeSync::frenameat`. The adapter's attempted `translate_std_fs_call` override was therefore never on the live call path; it has been removed, along with its misleading regression test. Existing direct adapter tests still cover confined dirfd-relative rename, replacement and `RENAME_NOREPLACE`.

The kernel pin in `patches/redox/0004-pin-kernel-source.patch` is now updated to `24b4775f12f23b2fe3b86c31085fa1cc8edec52a`, verified from upstream source to define `Frenameat = 15` and `Flinkat = 16`. The patch guard now requires this ABI-capable revision. The Redox image workflow was initially reduced from six hours to 30 minutes, but the cold-cache attempt demonstrated that this was insufficient. The current workflow allows 210 minutes and fingerprints local Redox patches/build scripts. The first attempt did not preserve compiled source/toolchain state: its cache-save stage failed because the live sccache directory changed during archive creation. The follow-up therefore rebuilds cold; sccache is excluded from subsequent cache snapshots.

Do not run the guest against the old base image again. Adapter/host acceptance [#50344564451](https://github.com/zharia/orun/actions/runs/50344564451), Basic Testing [#50352077259](https://github.com/zharia/orun/actions/runs/50352077259) and Integration Testing [#50352077221](https://github.com/zharia/orun/actions/runs/50352077221) passed. Image build [#50344650215](https://github.com/zharia/orun/actions/runs/50344650215) reached its original 30-minute limit without producing an image; the base-container export succeeded, but cache save failed because sccache files changed during archive creation. Follow-up run [#50349038770](https://github.com/zharia/orun/actions/runs/50349038770) is rebuilding cold under the 210-minute timeout. Future cache snapshots exclude sccache; the build evidence records the exact kernel source revision, and the guest workflow now refuses any base image whose recorded kernel revision does not match the required pin. Only after that build succeeds should one consolidated guest run verify rename, truncate, append, unlink and directory create/remove alongside the already-passing installation, authentication, confinement, listing, read and write/read-back checks.



### Kernel ABI root cause and image provenance gate — 2026-12-18

The complete guest matrix exposed a deterministic rename failure. Source inspection established that the prior image kernel `260f55f076d2fe62c03ec30c1378ca7546336c73` predates `StdFsCallKind::Frenameat = 15` and `Flinkat = 16`. The kernel rejects these standard filesystem calls before userspace scheme dispatch. This explains why the adapter's rename handler was not reached; adding an adapter-side translation override was the wrong layer and it has been removed. The Redox source pin in the local kernel recipe is now `24b4775f12f23b2fe3b86c31085fa1cc8edec52a`.

The consolidated verifier now persists per-operation JSON and continues after an individual failure. It distinguishes local rename, remote absolute rename and remote relative rename, then independently checks rename read-back, truncate, append ordering, unlink, mkdir and rmdir. All failures still fail the overall guest gate.

The first follow-up guest run [#50345869815](https://github.com/zharia/orun/actions/runs/50345869815) did not test the new kernel: the resolver chose the older successful image because its Redox source config matched. The image checksum was valid, but its legacy build evidence lacked `kernel_source_revision`, and the new ABI check correctly rejected it. The resolver now validates kernel provenance from each candidate's build-evidence artifact before selecting/downloading the large disk image. The build script records `kernel_source_revision` in `run.env`, and the build workflow's cache marker now uses the complete fingerprint shared with the restore/save key.

Image build [#50344650215](https://github.com/zharia/orun/actions/runs/50344650215) reached its original 30-minute limit without producing an image; base container export succeeded, but cache save failed on mutable sccache files. Follow-up [#50349038770](https://github.com/zharia/orun/actions/runs/50349038770) is rebuilding cold under the 210-minute timeout. Future cache snapshots now exclude sccache. WS-10 remains open; the next live run must use the new provenance-verified image and complete the whole guest matrix in one execution.


## 4. Current consolidated status — 2026-12-18

The prior sections retain the historical failure evidence and root-cause analysis. The current state is:

- Kernel source is pinned to `24b4775f12f23b2fe3b86c31085fa1cc8edec52a`, which defines `Frenameat = 15` and `Flinkat = 16`. The ineffective adapter-side syscall translation has been removed.
- The guest verifier captures a per-operation result set and continues through local/remote rename, truncate, append ordering, unlink, mkdir and rmdir. Any failed assertion still fails the aggregate acceptance result.
- The image resolver for WS-10 checks the exact kernel revision from build evidence before downloading/selecting a base image.
- The separate M1 boot verifier had a second provenance-selection defect: run [#50352677228](https://github.com/zharia/orun/actions/runs/50352677228) selected a historical successful image with matching Redox configuration but the wrong kernel revision, then correctly failed its post-download kernel check before QEMU. The resolver in `.github/workflows/redox-boot-verification.yml` now filters successful candidates by source config, kernel revision, build exit status and unexpired image/evidence artifacts before download. Basic and Integration Testing now guard this selection contract.
- Corrected image build [#50349038770](https://github.com/zharia/orun/actions/runs/50349038770) remains in progress under the 210-minute timeout. The previous run [#50344650215](https://github.com/zharia/orun/actions/runs/50344650215) reached its 30-minute limit without an image; its cache-save stage failed because mutable sccache files changed during archive creation. The follow-up is rebuilding cold; do not describe its cache restore as a cache hit.

**Acceptance remains open.** Once the compatible image build succeeds, the automatic workflows must independently demonstrate (1) ordinary Redox userspace, console commands, filesystem write/read and persistence across QEMU restart, and (2) the full SFTP guest contract. The image build itself, successful host tests, and pre-QEMU provenance rejection do not satisfy either gate.

## Current execution update — 2026-12-19

The extended image build [#50349038770](https://github.com/zharia/orun/actions/runs/50349038770) completed its 210-minute job without producing an image. This was a real source-build failure, not a timeout: the upstream `installer-gui` Cargo manifest is nested under the separately built `installer` package. The existing host-tools patch makes the parent installer an explicit Cargo workspace root, while the GUI package is deliberately excluded from that parent package. Cargo consequently refused to build `gui/Cargo.toml` because it detected the parent workspace but the GUI package was not a member. The ordinary installer package itself compiled successfully.

The correction extends `0003-fstools-cargo-workspace-boundary.patch` to give `installer/source/gui/Cargo.toml` its own explicit `[workspace]` boundary, matching the existing treatment of the installer and RedoxFS packages. Patch validation and Basic CI now guard this exact path. The build workflow's cache invalidation has also been narrowed: a change to Ọ̀run's Redox target configuration discards compiled outputs, while local recipe/kernel patches retain the large compatible build tree and rely on Cookbook's dependency fingerprints to rebuild affected packages. This preserves the reusable cache produced by #50349038770 instead of needlessly repeating the multi-hour toolchain build.

The run successfully exported the OCI base container and saved its run-scoped cache (the cache archive completed at 100%; the earlier sccache archive failure belongs to #50344650215, not this run). It uploaded build diagnostics but no disk-image artifact. Both automatic post-build workflows were therefore correctly skipped because the build conclusion was failure; no QEMU boot or guest SFTP acceptance occurred. The next image build must pass before either acceptance gate can execute.

### Guest acceptance cache hand-off — 2026-12-19

The WS-10 guest workflow now restores the Build Redox cache using the same broad `redox-build-${runner.os}-` prefix as the image builder. It no longer assumes that the Redox target configuration hash is the first cache-key component; the builder's key also fingerprints local patches and build scripts. On a restored cache, only a changed Redox target configuration invalidates compiled outputs. Application, recipe and kernel-patch changes are left to Cookbook's package fingerprints, preserving the expensive toolchain and base build for the post-image SFTP acceptance run.

### Cached host-tool invalidation — 2026-12-19

A restored Redox build cache can contain an existing `build/fstools` directory. Merely patching `mk/fstools.mk` does not force GNU Make to rerun that directory target, because the makefile is not itself a prerequisite of the target. `prepare.sh` now compares the SHA-256 of the workspace-boundary patch with a build-cache marker and removes only `build/fstools` when the marker is absent or stale; the host Cargo target cache (`build/fstools-target`), compiler/toolchain, OCI image and other Redox build outputs remain reusable. `build.sh` records the patch hash in build evidence and writes the marker only after a successful complete image build. This ensures the new GUI `[workspace]` declaration is actually applied on the resumed build and prevents an unsuccessful build from falsely certifying the cache.


## Current execution status — 2026-12-19 00:47 UTC

The historical run IDs above document diagnosis and prior attempts; the current live state is maintained in [docs/EXECUTION_STATUS.md](../EXECUTION_STATUS.md). Build Redox [#50415412713](https://github.com/zharia/orun/actions/runs/50415412713) is active after a cold-cache miss. The installer-GUI workspace boundary is corrected. The prior cache archive was 11.8 GB, above GitHub's default 10 GB repository allowance; the compact cache policy excludes the base OCI archive, final disk image, host Cargo registries and sccache, and makes Build Redox the sole cache writer. Validation build [#50422403822](https://github.com/zharia/orun/actions/runs/50422403822) is queued. Basic [#50420180435](https://github.com/zharia/orun/actions/runs/50420180435), Engineering [#50420180419](https://github.com/zharia/orun/actions/runs/50420180419) and Integration [#50420063248](https://github.com/zharia/orun/actions/runs/50420063248) passed. The QEMU boot/persistence and full SFTP guest gates remain open until a provenance-verified image exists.


## Current guest acceptance — 2026-12-19 11:50 UTC

The compatible published Redox image [#50477156823](https://github.com/zharia/orun/actions/runs/50477156823) has kernel revision `24b4775f12f23b2fe3b86c31085fa1cc8edec52a` and SHA-256 `701dfc4e53060287d5362902577bb581e6349c2ba3c5d9dad54e40ee741da374`. Boot Verification [#50483152360](https://github.com/zharia/orun/actions/runs/50483152360) independently passed userspace and restart-persistence acceptance. WS-10 host adapter/libssh2 acceptance [#50483214071](https://github.com/zharia/orun/actions/runs/50483214071) passed.

The consolidated guest workflow [#50482122384](https://github.com/zharia/orun/actions/runs/50482122384) restored its source/build cache, resolved and downloaded the existing image, verified its SHA-256 and kernel ABI, and reached the daemon package-repository build step. It has not yet reached the live guest filesystem matrix; do not claim WS-10 complete until that run (or a rerun against the same image) passes all assertions. The workflow must never invoke the full Redox image build.
