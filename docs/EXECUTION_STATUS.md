# Execution status

**As of:** 2026-12-19 14:38 UTC
**Branch:** `main`
**Latest source changes:** Redox image reuse, guest cache manifest alignment, SFTP transport failure semantics, guest verifier expansion and documentation reconciliation.
**Governing rule:** do not build or rebuild the Redox OS image unless a task explicitly requires an OS-image change and a manual Build Redox dispatch supplies a task-specific reason.

## Acceptance summary

| Area | Status | Evidence / remaining work |
|---|---|---|
| Redox x86_64 desktop image | **Accepted** | Build Redox [#50477156823](https://github.com/zharia/orun/actions/runs/50477156823); image SHA-256 `701dfc4e53060287d5362902577bb581e6349c2ba3c5d9dad54e40ee741da374`. |
| QEMU userspace and persistence | **Accepted** | Boot Verification [#50483152360](https://github.com/zharia/orun/actions/runs/50483152360): login, ordinary commands, filesystem write/read, shutdown/restart and persistence read-back on the same image. |
| Website build, browser QA and deployment | **Accepted** | Pages [#50420799641](https://github.com/zharia/orun/actions/runs/50420799641); browser checks passed, ten screenshots inspected and deployed site verified. |
| WS-10 host adapter / libssh2 | **Accepted** | [#50485393006](https://github.com/zharia/orun/actions/runs/50485393006) passed; expanded transport failure/short-write, lockfile and cross-compile checks passed again in [#50499771925](https://github.com/zharia/orun/actions/runs/50499771925). |
| WS-10 live Redox guest | **In progress — cold toolchain bootstrap** | Guest run [#50498222175](https://github.com/zharia/orun/actions/runs/50498222175) passed prerequisite installation, source validation, compatible-image resolution/download, checksum/kernel verification, pinned checkout preparation and committed-lockfile checks. Its cache restore explicitly missed. The package-build step is rebuilding the Redox prefix toolchain from source and current logs show `binutils-gdb`/`binutils-install`; SFTP package compilation and the guest filesystem matrix have not started. Actual package source is triggering commit `36d9cd2d841172e0212ddd759547da1033a8d130`. |
| Redox source/build cache | **Manifest mismatch diagnosed; corrected-manifest seed pending** | Build Redox #50477156823 saved a 14,877,738,546-byte cache under the old manifest, which included recipe sources/archives. The current guest manifest excludes those paths; GitHub cache versioning includes the path manifest, so the old cache cannot be restored by the current consumer. Producer and guest manifests now align. The active guest is rebuilding the prefix toolchain and can seed a matching cache after package compilation. Measure the corrected archive and prove a subsequent restore hit; the historic 14.9 GB size remains a quota risk, not a proven cause of this miss. |
| Build provenance TD-010 | **Partially complete** | Existing image checksum and core provenance are verified. Its artifact lacks package/container manifest and capture-status files. Collector and regression fixture are corrected; real-container manifest output remains unverified. |
| M0 governance/licensing | **Blocked on owner decision** | Proposed licence/governance and security residual-risk dispositions require explicit approval; no approval is inferred. |
| S03–S06 platform capabilities | **Planned, not implemented** | Machine identity, authoritative state, host admission and migration remain subsequent roadmap phases, not falsely marked complete. |

## Published Redox image — canonical reusable baseline

- Producer run: [Build Redox #50477156823](https://github.com/zharia/orun/actions/runs/50477156823).
- Kernel source revision: `24b4775f12f23b2fe3b86c31085fa1cc8edec52a`.
- Redox source revision: `099f7e44f8a2c97f491c6de1acb9621e9c9db035`.
- Image SHA-256: `701dfc4e53060287d5362902577bb581e6349c2ba3c5d9dad54e40ee741da374`.
- Independent boot/persistence proof: [#50483152360](https://github.com/zharia/orun/actions/runs/50483152360).

This image remains the baseline for all current guest acceptance. No rebuild is required for WS-10, cache recovery, provenance documentation, CI changes or package changes. A new image is permitted only for an expressly required OS-image change and an explicit manual dispatch with a reason. The build script independently refuses to run without `ORUN_BUILD_REASON`.

## WS-10 guest acceptance

Host adapter and libssh2 acceptance passed in [#50485393006](https://github.com/zharia/orun/actions/runs/50485393006).

The earlier guest attempt [#50482122384](https://github.com/zharia/orun/actions/runs/50482122384) timed out during toolchain/package bootstrap before the guest matrix. The sentinel rerun [#50484386552](https://github.com/zharia/orun/actions/runs/50484386552) was cancelled after roughly two hours compiling the package's LLVM prerequisite; the guest filesystem matrix never started. Its workflow definition has now been corrected to:
- inspect actual commands and libraries before invoking APT, instead of treating every package absent from dpkg as missing;
- install only missing prerequisites with bounded APT operations;
- cancel a stale guest run when a newer explicit sentinel run supersedes it;
- reuse the published disk image and verify its checksum/kernel ABI;
- compile only the SFTP package and recursive dependencies, never the full OS image;
- record the cache provenance fingerprint before saving a compact source/build cache, and save only after successful package compilation.

Guest run [#50498222175](https://github.com/zharia/orun/actions/runs/50498222175) has passed image verification and is in the SFTP package/dependency build step under the 300-minute timeout. Its cache restore and diagnostic steps completed, but the cache-hit key and restored footprint are not yet confirmed from completed logs. The guest matrix is not accepted until all operations pass in an unmodified Redox guest: package installation/startup, wrong-host-key rejection, valid authentication, scheme registration/listing, confinement and symlink behaviour, host/guest read-write, absolute/relative rename, truncate/append ordering, unlink, mkdir and rmdir.

## Cache manifest and guest retry correction — 2026-12-19 14:12 UTC

The cache investigation found a concrete versioning defect, not merely a cache-key prefix problem. GitHub Actions computes cache compatibility from both the key and the declared path manifest. The restore steps retained the container `/root` toolchain home and excluded only mutable sccache, while the save steps excluded the entire `build/podman` directory. The guest restore/save manifests therefore differed from the producer manifest. The static CI guard correctly exposed this mismatch.

The producer restore/save and guest restore/save manifests are now aligned exactly. Both exclude mutable sccache, pinned recipe source trees/archives and the separately published disk image, while retaining the reusable container `/root` toolchain home. The guest workflow may seed its own compact cache only after the SFTP package build succeeds; subsequent guest runs restore its guest-specific key first and then fall back to the producer namespace. The previous full guest run was cancelled during LLVM package-toolchain compilation before the guest matrix, so it is not acceptance evidence. Fresh retry [#50498222175](https://github.com/zharia/orun/actions/runs/50498222175) has passed prerequisite installation, source validation, image resolution/download, checksum and kernel ABI verification, pinned checkout preparation and lockfile checks. Package/dependency compilation is underway; no guest matrix result is available yet. No OS image build was invoked or is required for this correction.

## Source/build cache diagnosis and correction

The previous Build Redox run restored 14,877,738,546 bytes and saved 14,878,510,430 bytes. Its cache diagnostics measured 41 GiB uncompressed, including a 7.9 GiB `.cache/redox/build/podman` persistent container `/root` toolchain home. This directory contains rustup, Rust toolchains and Cargo state and must remain cached; it is not the Podman graphroot. The previous cache manifest excluded only mutable sccache and recipe sources were still included in that historic archive. The guest consumer then reported `Cache not found`; it had to bootstrap package toolchain dependencies again.

The cache miss had two related causes: the producer's restore and save steps had diverged, and the guest consumer's path manifest did not match the producer. GitHub cache versioning includes the path manifest, so a matching key prefix cannot overcome different include/exclude paths. The historical 14.8 GB archive retained the large container `/root` toolchain home and duplicated recipe source checkouts; it is not evidence that the OCI graphroot is cached.

The producer restore/save and guest restore/save now use the identical compact manifest, excluding:
- pinned recipe source checkouts and source archives;
- mutable sccache contents while retaining the container `/root` toolchain home;
- the final disk image, which remains a separate immutable artifact.

Build Redox seeds the shared cache when an explicitly authorised image build occurs; a successful WS-10 package build can also seed its own compact cache key. Both cache paths are independent of the Redox disk image and neither guest package compilation nor cache maintenance invokes the OS image build. The compact archive size and a subsequent consumer cache hit remain unverified.

## Build provenance TD-010

The existing image's SHA-256, Redox source revision, kernel revision and core toolchain provenance are available. The original image artifact did not include `capture-status.txt`, `recipe-and-lockfile-sha256.txt` or `container-manifest.txt`; root-owned nested Git worktrees caused the earlier collector to stop prematurely. The collector now uses exact-path Git safe-directory configuration, records explicit capture status and requires a non-empty package inventory before a future image can be published. A synthetic nested-checkout fixture is covered by Basic CI.

The actual corrected collector has not yet been exercised inside a successful image build. The existing image will not be rebuilt solely to regenerate missing metadata. Provider-managed runner identity and a complete transitive Cookbook source SBOM remain residual provenance limitations.

## Governance and future phases

M0 remains open until the project owner explicitly approves the licence/governance model and the security owner dispositions the documented residual risks. Engineering automation cannot substitute for those decisions.

S03–S06 remain roadmap work: durable machine identity and authority, persistent-state ownership/recovery, host compatibility/admission, and migration transactions/fencing. Their specifications and threat model are design inputs, not implementation evidence.

## CI review — 2026-12-19 14:23 UTC

- Basic Testing [#50498375172](https://github.com/zharia/orun/actions/runs/50498375172) and Engineering acceptance [#50498375179](https://github.com/zharia/orun/actions/runs/50498375179) passed on `a0428b92`.
- Integration Testing [#50498222239](https://github.com/zharia/orun/actions/runs/50498222239) passed on `36d9cd2d`.
- An earlier Basic Testing run [#50498073363](https://github.com/zharia/orun/actions/runs/50498073363) failed because its commit landed before the SFTP package revision pin was added; the failure was the source-revision guard, not a compile/test failure. The follow-up fix [#50498157748](https://github.com/zharia/orun/actions/runs/50498157748) passed, and current Basic Testing is green.
- The current guest run [#50498222175](https://github.com/zharia/orun/actions/runs/50498222175) has passed all setup/image/lockfile steps and remains in package/dependency compilation. Its full job log is not yet available while the job is running. The guest matrix and cache-hit/size evidence remain unverified.

## Latest CI before this update

- Basic Testing [#50485286483](https://github.com/zharia/orun/actions/runs/50485286483) passed.
- Integration Testing [#50485286388](https://github.com/zharia/orun/actions/runs/50485286388) passed.
- Engineering Acceptance [#50485439768](https://github.com/zharia/orun/actions/runs/50485439768) passed.
- WS-10 host acceptance [#50485393006](https://github.com/zharia/orun/actions/runs/50485393006) passed.

The cache/prerequisite corrections made after those runs are awaiting their own CI and guest acceptance evidence.


## Latest CI and WS-10 run — 2026-12-19 14:15 UTC

- Basic Testing [#50497489839](https://github.com/zharia/orun/actions/runs/50497489839) and Integration Testing [#50497489822](https://github.com/zharia/orun/actions/runs/50497489822) passed after the 300-minute guest timeout and cache-save ordering changes.
- Engineering Acceptance [#50497386712](https://github.com/zharia/orun/actions/runs/50497386712) passed.
- Guest run [#50497549173](https://github.com/zharia/orun/actions/runs/50497549173) was superseded during fallback source-pin hardening. Current run [#50498222175](https://github.com/zharia/orun/actions/runs/50498222175) uses the triggering commit as package source, has verified the existing image and is compiling the SFTP package and recursive dependencies under the 300-minute cold-bootstrap allowance. This is not an OS image build.
- The guest workflow records its cache fingerprint before saving the cache and only saves after a successful package build. The actual cache hit/save size and full guest matrix remain unverified.


## SFTP package source-pin audit — 2026-12-19 14:21 UTC

The patch's default recipe revision `aec70ccd502ced71013f61e60908070c23ea4d38` predated later changes to the daemon, core, libssh2 transport and Redox scheme adapter. The guest workflow already overwrites that default with the triggering `GITHUB_SHA` before package compilation, so actual guest runs use the current checkout. The fallback pin is now `80eeb933b012da3b895daaa9ef08df70f36d5747`; all 14 SFTP package files, including tests, match the current package tree exactly. Basic CI fetches the fallback commit and fails if any SFTP source, test, manifest, lockfile or example configuration differs from the current tree.

Basic Testing [#50498157748](https://github.com/zharia/orun/actions/runs/50498157748) and Integration Testing [#50498157722](https://github.com/zharia/orun/actions/runs/50498157722) passed with this guard. WS-10 host acceptance [#50498058946](https://github.com/zharia/orun/actions/runs/50498058946) passed. The first package run [#50497549173](https://github.com/zharia/orun/actions/runs/50497549173) was superseded during this hardening change, not because its workflow-selected source was stale. Current guest run [#50498222175](https://github.com/zharia/orun/actions/runs/50498222175) uses its triggering commit as the actual package source and the existing published image. No Redox OS rebuild was performed or required.


## Guest verifier coverage hardening — 2026-12-19 14:31 UTC

The earlier rename test used a conditional fallback: it attempted relative rename only if absolute rename failed. That did not prove both required forms. The verifier now creates independent remote files and executes absolute and relative rename separately, checks both read-backs, and the host-side harness verifies both target files and source removal. Guest result artifacts also record the exact `package_source_revision` alongside the Redox image/source identity. Basic Testing [#50499205883](https://github.com/zharia/orun/actions/runs/50499205883) and Integration Testing [#50499205855](https://github.com/zharia/orun/actions/runs/50499205855) passed with these guards. Current guest run [#50498222175](https://github.com/zharia/orun/actions/runs/50498222175) began before this verifier update; it is compiling the package and may seed the reusable cache. A subsequent sentinel run must exercise the updated absolute/relative matrix before WS-10 can be accepted.


## WS-10 cold-cache diagnosis — 2026-12-19 14:33 UTC

The active guest run [#50498222175](https://github.com/zharia/orun/actions/runs/50498222175) explicitly logged `Cache not found` for all three restore prefixes. The earlier Build Redox cache producer [#50477156823](https://github.com/zharia/orun/actions/runs/50477156823) successfully uploaded 14,877,738,546 bytes (about 14.9 GB), despite the repository's 10 GB cache allowance. The matching path manifests were therefore not sufficient to make this oversized entry available to the guest; quota eviction is the likely cause.

The guest's package-build step is not yet compiling Ọ̀run's SFTP daemon. It is rebuilding the Redox prefix toolchain, currently `host:binutils-gdb` for `binutils-install`, because `make r.orun-sftp-daemon,--with-package-deps` depends on the prefix. This is a cold-cache/toolchain-bootstrap cost, not an SFTP source failure. The guest continues to use the existing checksum-verified image from #50477156823; no OS image build has occurred. The guest filesystem matrix has not started.

TD-012 is now specifically a cache-size/retention problem: design a guest-specific cache that retains `.cache/redox/build/podman`, the installed `prefix/x86_64-unknown-redox` toolchain, host build tools and only the SFTP package dependency target outputs. Exclude unrelated desktop package target trees. Verify the resulting archive is below quota and a subsequent guest run restores it before closing TD-012.


## WS-10 host contract refresh — 2026-12-19 14:38 UTC

The libssh2 host contract was strengthened to prove that short writes are returned rather than replayed and ambiguous connection failures are not retried, preserving the no-replay rule for possibly-partial non-idempotent writes. The specification now accurately describes the initial single-session lifecycle: terminal session loss leaves handles unusable and recovery requires daemon restart; in-process reconnect generations are deferred. Guest verification now explicitly checks remote `stat` and `lstat` behaviour in addition to the filesystem mutation matrix.

WS-10 host acceptance [#50499771925](https://github.com/zharia/orun/actions/runs/50499771925) passed the host OpenSSH protocol contract, scheme adapter integration, pinned Cookbook patch validation, Redox-target cross-compilation, daemon configuration/secret tests and resolved lockfile publication. Basic Testing [#50499823415](https://github.com/zharia/orun/actions/runs/50499823415) and Engineering Acceptance [#50499823447](https://github.com/zharia/orun/actions/runs/50499823447) passed on main commit `034d6ad5`. A transient Basic failure [#50499734101](https://github.com/zharia/orun/actions/runs/50499734101) caught the fallback package source pin lagging the new compiled-source revision; the pin was refreshed to `80eeb933b012da3b895daaa9ef08df70f36d5747`, and the current guard now passes.

The active guest run [#50498222175](https://github.com/zharia/orun/actions/runs/50498222175) predates those transport/verifier changes and remains in the cold prefix toolchain build. It is useful as a cache seed if it completes, but it is not final acceptance for the latest verifier; a subsequent guest run must exercise the current main revision and the expanded stat/lstat, rename, short-write and ambiguous-failure contract.
