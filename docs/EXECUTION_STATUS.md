# Execution status

**As of:** 2026-12-19 16:36 UTC  
**Branch:** `main`  
**Governing rule:** reuse the accepted Redox image. Do not rebuild it without an explicit OS-image change and a manual Build Redox dispatch with a task-specific reason.

## Acceptance summary

| Area | State | Evidence / remaining work |
|---|---|---|
| Redox x86-64 desktop image | **Accepted** | Build Redox [#50477156823](https://github.com/zharia/orun/actions/runs/50477156823); SHA-256 `701dfc4e53060287d5362902577bb581e6349c2ba3c5d9dad54e40ee741da374`; kernel `24b4775f12f23b2fe3b86c31085fa1cc8edec52a`. |
| QEMU userspace and persistence | **Accepted** | Boot Verification [#50483152360](https://github.com/zharia/orun/actions/runs/50483152360). |
| Website build, browser QA and deployment | **Accepted** | Pages [#50420799641](https://github.com/zharia/orun/actions/runs/50420799641). |
| WS-10 host adapter / libssh2 | **Accepted** | Host acceptance [#50503235869](https://github.com/zharia/orun/actions/runs/50503235869); host OpenSSH, adapter, package patch and Redox target checks passed. |
| WS-10 live Redox guest | **Open — verifier corrected, rerun pending** | Guest [#50509361411](https://github.com/zharia/orun/actions/runs/50509361411) restored the compact cache, built/published the SFTP package and passed host transport acceptance. It failed before installation because the verifier expected the daemon binary to be absent. Build evidence proves the accepted image already contains `orun-sftp-daemon`; the verifier now removes that image-provided package in the disposable guest, verifies removal, and reinstalls it from the test repository. The full guest security/filesystem matrix has not yet started. |
| Compact guest cache (TD-012) | **Migrated and restored; exact-key hit pending** | Migration [#50509069762](https://github.com/zharia/orun/actions/runs/50509069762) saved a ~2.9 GB compressed compact cache, removed signing-key files and purged one legacy broad cache. Guest [#50509361411](https://github.com/zharia/orun/actions/runs/50509361411) restored it successfully by migration restore key; uncompressed restored tree was ~7.8 GB. This was a restore-key match, not an exact-key cache hit. |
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

**Important image fact:** the Build Redox log records `orun-sftp-daemon` in the image package manifest and shows it extracted into the desktop image. Therefore a pre-install assertion that `/usr/bin/orun-sftp-daemon` is absent is invalid for this accepted image. The guest verifier now removes the image-provided package at runtime in its disposable QEMU guest, verifies it is no longer installed, then installs the package from the test repository. This validates package retrieval/installation without changing or rebuilding the canonical image.

## WS-10 — live guest acceptance

The latest compact-cache guest run [#50509361411](https://github.com/zharia/orun/actions/runs/50509361411) passed:

1. compact cache restore and cache provenance validation;
2. package/dependency build and signed repository publication;
3. patched libssh2 source-flag verification;
4. host OpenSSH transport contract;
5. repository serving and SSH packet-capture setup.

It failed at the verifier's initial `ls /usr/bin/orun-sftp-daemon` assertion. The console proved the binary was present, and Build Redox evidence independently proves the image intentionally contains the package. No package removal/reinstall, guest SSH handshake, scheme registration or filesystem operation was reached.

The verifier correction on current `main` now:
- confirms the image package database lists `orun-sftp-daemon`;
- configures and tests the remote repository;
- runs `pkg --yes remove orun-sftp-daemon`;
- verifies the package is absent from `pkg list` and the binary is gone;
- runs `pkg --yes install orun-sftp-daemon` from the test repository;
- confirms package metadata and executable presence before continuing.

Fresh guest run [#50511873855](https://github.com/zharia/orun/actions/runs/50511873855) is now running on commit `60bc82fc`; its compact-cache restore passed and prerequisite installation is in progress. Basic [#50511873887](https://github.com/zharia/orun/actions/runs/50511873887) and Integration [#50511873932](https://github.com/zharia/orun/actions/runs/50511873932) passed on the same commit. This run must pass the package lifecycle, wrong-host-key rejection, valid authentication, scheme registration/listing, root confinement, symlink and dangling-link behaviour, stat/lstat, host-to-guest read, guest write/read-back, absolute and relative rename, truncate, append ordering, unlink, mkdir and rmdir. Preserve per-operation JSON and host/guest diagnostics. WS-10 remains open until this complete live matrix passes.

## TD-012 — compact cache

The old guest run [#50498222175](https://github.com/zharia/orun/actions/runs/50498222175) completed package compilation and wrote the legacy broad cache. Migration [#50509069762](https://github.com/zharia/orun/actions/runs/50509069762):
- restored that cache (~5.1 GB compressed);
- removed `.cache/redox/build/id_ed25519.toml` and its public counterpart;
- validated the required compact-cache paths and provenance;
- saved the compact cache under `ws10-redox-sftp-Linux-migrated-50498222175`;
- purged one legacy broad cache entry;
- dispatched the current guest acceptance.

Guest [#50509361411](https://github.com/zharia/orun/actions/runs/50509361411) restored that compact cache (~2.9 GB compressed; ~7.8 GB uncompressed) successfully through the migration restore key. Because it was a restore-key match, the action's exact `cache-hit` output was false. A later exact-key restore is still required before closing TD-012.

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
