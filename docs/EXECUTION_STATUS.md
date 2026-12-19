# Execution status

**As of:** 2026-12-19 15:18 UTC
**Branch:** `main`
**Governing rule:** do not build or rebuild the Redox OS image unless an explicit task requires an OS-image change and a manual Build Redox dispatch supplies a task-specific reason. All current guest workflows reuse the published image.

## Acceptance summary

| Area | State | Evidence / remaining work |
|---|---|---|
| Redox x86-64 desktop image | **Accepted** | Build Redox [#50477156823](https://github.com/zharia/orun/actions/runs/50477156823); SHA-256 `701dfc4e53060287d5362902577bb581e6349c2ba3c5d9dad54e40ee741da374`; pinned kernel `24b4775f12f23b2fe3b86c31085fa1cc8edec52a`. |
| QEMU userspace and persistence | **Accepted** | Boot Verification [#50483152360](https://github.com/zharia/orun/actions/runs/50483152360): ordinary commands, filesystem write/read, restart and persistence read-back on the same image. |
| Website build, browser QA and deployment | **Accepted** | Pages [#50420799641](https://github.com/zharia/orun/actions/runs/50420799641); browser checks passed, ten screenshots inspected and deployment verified. |
| WS-10 host adapter / libssh2 | **Accepted** | Host acceptance [#50499771925](https://github.com/zharia/orun/actions/runs/50499771925) and [#50500625576](https://github.com/zharia/orun/actions/runs/50500625576) passed host OpenSSH integration, adapter integration, Cookbook patch validation, Redox-target cross-compilation, daemon configuration/secret tests and lockfile publication. |
| WS-10 live Redox guest | **Open — cold toolchain bootstrap** | Current run [#50498222175](https://github.com/zharia/orun/actions/runs/50498222175) passed prerequisite installation, source validation, compatible-image resolution/download, checksum/kernel verification, pinned checkout preparation and lockfile checks. Its cache restore missed because the available producer cache used an older path manifest. It is rebuilding the prefix toolchain from source; the latest available log progressed through GCC13/libgcc and into LLVM21 C++ compilation (`1924/2878` build actions); the SFTP daemon package and guest filesystem matrix have not started. It uses source commit `36d9cd2d841172e0212ddd759547da1033a8d130`, predating current transport/verifier changes. |
| Redox source/build cache (TD-012) | **Compact guest cache wired; seed/restore proof pending** | Guest workflow now emits and uses `scripts/redox/sftp-cache-paths.txt` for both compact restore and save. It retains the prefix/toolchain home and SFTP dependency targets, excludes the full desktop package tree, mutable sccache and disk image, and has a one-time fallback to the previous broad guest cache. The old Build Redox cache #50477156823 has an incompatible path manifest. Basic Testing [#50503797362](https://github.com/zharia/orun/actions/runs/50503797362) and Integration Testing [#50503776745](https://github.com/zharia/orun/actions/runs/50503776745) passed compact-cache, signing-key exclusion/migration and resumable partial-cache checks. Measure the compact archive and prove a subsequent guest restore hit. |
| Build provenance (TD-010) | **Partially complete** | Existing image checksum and core source/kernel/toolchain provenance are verified. Package/container manifest and capture-status files are absent from the baseline artifact; real collector output, provider-managed runner identity and complete transitive Cookbook SBOM remain open. Do not rebuild the existing image solely to regenerate metadata. |
| M0 governance/licensing | **Blocked on owner decision** | Owner approval of the proposed licence/contribution model and owner/security disposition of residual risks remain outstanding. |
| M2–M7 | **Planned, not implemented** | Identity/lifecycle, persistence/recovery, secure restart migration, detachable seats, decentralised placement and live-migration research remain later phases. |

## Published Redox image — canonical reusable baseline

- Producer: [Build Redox #50477156823](https://github.com/zharia/orun/actions/runs/50477156823).
- Redox source revision: `099f7e44f8a2c97f491c6de1acb9621e9c9db035`.
- Kernel source revision: `24b4775f12f23b2fe3b86c31085fa1cc8edec52a`.
- Image SHA-256: `701dfc4e53060287d5362902577bb581e6349c2ba3c5d9dad54e40ee741da374`.
- Independent boot/persistence proof: [Boot Verification #50483152360](https://github.com/zharia/orun/actions/runs/50483152360).

This image is the baseline for all current guest acceptance. Routine WS-10, cache, provenance-documentation, package and CI work must not invoke a Redox OS image build. A new image requires an expressly required OS-image change and a manual dispatch with a non-empty task-specific reason; `ORUN_BUILD_REASON` is enforced by the build script.

## WS-10 — live guest acceptance

Host-side implementation is accepted. The current host acceptance [#50499771925](https://github.com/zharia/orun/actions/runs/50499771925) passed. Basic Testing [#50499823415](https://github.com/zharia/orun/actions/runs/50499823415) and Engineering Acceptance [#50499823447](https://github.com/zharia/orun/actions/runs/50499823447) passed on main revision `034d6ad5`; Integration Testing [#50499685930](https://github.com/zharia/orun/actions/runs/50499685930) passed the expanded short-write/ambiguous-failure contract. The compact-cache manifest and migration workflow subsequently passed Basic Testing [#50501566724](https://github.com/zharia/orun/actions/runs/50501566724), Integration Testing [#50501566707](https://github.com/zharia/orun/actions/runs/50501566707) and Engineering Acceptance [#50501374606](https://github.com/zharia/orun/actions/runs/50501374606). A transient Basic failure [#50499734101](https://github.com/zharia/orun/actions/runs/50499734101) caught the fallback package source pin lagging the new transport-test source revision. The fallback pin was refreshed to `80eeb933b012da3b895daaa9ef08df70f36d5747`; the subsequent Basic and Engineering checks passed.

The active guest run [#50498222175](https://github.com/zharia/orun/actions/runs/50498222175):

1. Passed prerequisite installation and Redox source/configuration validation.
2. Resolved the existing compatible image, downloaded it and verified SHA-256 and kernel ABI.
3. Prepared the pinned Redox checkout and verified committed Cargo lockfiles.
4. Reported `Cache not found`; the package-build step is rebuilding the prefix toolchain from source. The latest available logs show GCC13/libgcc compilation after the binutils stage.
5. Has not yet compiled the Ọ̀run SFTP daemon package, published its package repository, installed the package in the guest or started the filesystem/security matrix.

The run uses triggering source commit `36d9cd2d841172e0212ddd759547da1033a8d130`. It predates the latest transport/verifier changes. If it completes, it can seed a compatible cache, but it cannot close current-main guest acceptance. A subsequent sentinel run must exercise the current verifier.

### Required guest acceptance

All assertions must pass in one unmodified Redox guest:

1. Install the signed package and start the daemon.
2. Reject an incorrect host key; authenticate using the pinned host key and protected password file.
3. Register the scheme and list the remote directory.
4. Prove root confinement, outside-root symlink rejection and dangling-link handling.
5. Prove remote `stat` and `lstat` semantics.
6. Read a host-created file and write/read back a guest-created file.
7. Exercise absolute and relative rename independently, with read-back and source-removal assertions.
8. Verify truncate, append ordering, unlink, mkdir and rmdir.
9. Preserve per-operation JSON and host/guest diagnostic evidence.

Host tests, cross-compilation, package publication, checksum verification or early guest boot do not substitute for this gate.

## TD-012 — cache hand-off

The miss in the active guest run is explained by a path-manifest version mismatch. Build Redox #50477156823 saved its 14,877,738,546-byte cache using the old broad manifest, while the then-current guest consumer used recipe-source/source-archive exclusions. The guest workflow now has its own compact SFTP cache manifest, emitted by `scripts/redox/emit-sftp-cache-paths.sh` and used identically for restore and save. It retains the prefix, container `/root` toolchain, host build tools and SFTP dependency target trees while excluding unrelated desktop package outputs, mutable sccache and the disk image. A one-time fallback restores the previous broad guest cache if available, then seeds the compact cache whenever the source/cache fingerprint is available, even if package compilation or guest acceptance fails, preserving completed intermediate toolchain work. The Build Redox cache remains a separate broad namespace. The compact archive size and a subsequent guest restore hit are not yet known. The previous broad cache also contained the private Cookbook package-signing key; the new manifests exclude it, the legacy migration removes it before use, and the guest workflow purges old broad cache namespaces. Initial purge [#50503235919](https://github.com/zharia/orun/actions/runs/50503235919) succeeded and found zero matching legacy cache entries; the active old guest run may still create one more, which the workflow-run migration will process on completion. The new cache-save condition and its Basic/Integration assertions passed in [#50503797362](https://github.com/zharia/orun/actions/runs/50503797362) and [#50503776745](https://github.com/zharia/orun/actions/runs/50503776745). Close TD-012 only after logs prove a successful compact save and a later actual restore hit.

## Cross-cutting open work

- **M0 / TD-001:** owner decision on licence and contribution governance.
- **M0 / TD-005:** owner/security review and explicit residual-risk disposition.
- **TD-013:** historical Actions caches included a private Cookbook package-signing key; purge old broad caches, verify deletion, and obtain owner/security disposition on trust-root rotation. Production repository key bootstrap must be authenticated and pinned.
- **M1 / TD-010:** complete package/container provenance, real collector evidence, runner identity and transitive Cookbook SBOM; clean supported local-host reproduction.
- **M2 / TD-002:** machine identity authority, key custody, lifecycle, clone/delegation and recovery decisions plus implementation.
- **M3 / TD-003:** state ownership, durable snapshots, integrity/versioning and interrupted restore recovery.
- **M4 / TD-004 / TD-007:** host compatibility/admission, authority-store primitive, monotonic epochs, durable migration journal, fencing and fault-injected recovery.
- **M5:** detachable terminal/GUI seats and device ownership independent of machine identity.
- **M6:** peer discovery, trust and policy-controlled decentralised placement.
- **M7:** live-migration feasibility report, consistency envelope and explicit go/no-go gate.

The canonical sequencing is in [Roadmap](ROADMAP.md), capability gates in [Milestones](plan/MILESTONES.md), workstream boundaries in [Workstreams](WORKSTREAMS.md), and unresolved debt in the [technical-debt register](technical-debt/REGISTER.md).
