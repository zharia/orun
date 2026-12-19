# Execution status

**As of:** 2026-12-19 17:33 UTC  
**Branch:** `main`  
**Governing rule:** reuse the accepted Redox image. Do not rebuild it without an explicit OS-image change and a manual Build Redox dispatch with a task-specific reason.

## Acceptance summary

| Area | State | Evidence / remaining work |
|---|---|---|
| Redox x86-64 desktop image | **Accepted** | Build Redox [#50477156823](https://github.com/zharia/orun/actions/runs/50477156823); SHA-256 `701dfc4e53060287d5362902577bb581e6349c2ba3c5d9dad54e40ee741da374`; kernel `24b4775f12f23b2fe3b86c31085fa1cc8edec52a`. |
| QEMU userspace and persistence | **Accepted** | Boot Verification [#50483152360](https://github.com/zharia/orun/actions/runs/50483152360). |
| Website build, browser QA and deployment | **Accepted** | Pages [#50420799641](https://github.com/zharia/orun/actions/runs/50420799641). |
| WS-10 host adapter / libssh2 | **Accepted** | Host acceptance [#50503235869](https://github.com/zharia/orun/actions/runs/50503235869); host OpenSSH, adapter, package patch and Redox target checks passed. |
| WS-10 live Redox guest | **Open — isolated package installation running** | Guest [#50517633491](https://github.com/zharia/orun/actions/runs/50517633491) is running against the accepted image after compact-cache restoration. The verifier installs the package into a clean `/tmp` sysroot with pkgutils cURL, verifies repository BLAKE3 against installed package state and checks the installed binary. Basic [#50517683629](https://github.com/zharia/orun/actions/runs/50517683629) and Integration [#50517683581](https://github.com/zharia/orun/actions/runs/50517683581) passed. The guest package-install and full SFTP filesystem gates remain open. |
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

**Important image fact:** the Build Redox log records `orun-sftp-daemon` in the image package manifest and shows it extracted into the desktop image. The package is part of the accepted image's dependency graph. Do not uninstall it in the disposable guest: pinned pkgutils resolves reverse dependencies and may plan to remove a large part of the desktop. The verifier now installs the daemon into a clean disposable sysroot under `/tmp` using pkgutils' cURL backend, then compares the isolated package-state BLAKE3 with the signed repository metadata. This tests repository delivery without uninstalling, updating or otherwise mutating the canonical image's daemon or dependency graph.

## WS-10 — live guest acceptance

The previous guest [#50513377799](https://github.com/zharia/orun/actions/runs/50513377799) passed compact-cache restore, accepted-image verification, package build/publication, libssh2 source-flag verification and host OpenSSH transport acceptance. It failed during package archive retrieval: Ureq fetched repository metadata but failed on the archive request; pinned pkg-cli returned zero despite aborting. This led to the cURL-backed isolated sysroot installation test.

The current verifier:
- confirms the accepted image already contains the daemon package;
- configures and tests the signed test repository;
- creates a clean disposable sysroot under `/tmp/orun-sftp-package-install` with the correct Redox target;
- runs `pkg --curl --yes install orun-sftp-daemon` inside that sysroot, leaving the image's dependency graph untouched;
- rejects explicit transaction errors even when pkg-cli returns zero;
- compares the isolated installed package BLAKE3 with the signed repository package TOML;
- verifies package registration and the installed binary.

Guest rerun [#50517633491](https://github.com/zharia/orun/actions/runs/50517633491) restored the compact cache, verified/downloaded the accepted existing image and is building/publishing the SFTP package (13 of 30 job steps completed; no failures). Basic Testing [#50517683629](https://github.com/zharia/orun/actions/runs/50517683629) and Integration Testing [#50517683581](https://github.com/zharia/orun/actions/runs/50517683581) passed. The isolated package installation, wrong-host-key rejection, authenticated scheme registration and full filesystem matrix remain unverified. The accepted OS image has not been rebuilt.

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
