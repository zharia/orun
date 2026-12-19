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
| WS-10 live Redox guest | **Open — hermetic package update and filesystem acceptance running** | Guest [#50518735015](https://github.com/zharia/orun/actions/runs/50518735015) runs against the checksum-verified accepted image. The verifier temporarily disables the image's Cloudflare-protected default repository, tests the locally served signed WS-10 repository, updates only `orun-sftp-daemon` in the existing guest package database using pkgutils cURL, verifies installed BLAKE3 against signed repository metadata, then restores the default repository before host-key and filesystem tests. Basic Testing [#50518735014](https://github.com/zharia/orun/actions/runs/50518735014) passed. Guest package update and live filesystem matrix are still running; no OS image rebuild. |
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
- confirms the accepted image already contains `orun-sftp-daemon`;
- configures the locally served, signed WS-10 repository and moves the image's Cloudflare-protected `50_redox` source out of pkgutils' active repository directory for the duration of the test;
- runs `pkg test`, then `pkg --curl --yes update orun-sftp-daemon` against the existing guest package database (Redox pkgutils operates on the guest root; changing the shell working directory does not create an isolated sysroot);
- rejects explicit transaction errors even when pkg-cli returns zero;
- compares the installed package database BLAKE3 with the signed repository package TOML;
- verifies package registration and the installed binary, then restores the default repository configuration before transport/security/filesystem acceptance.

This avoids the Cloudflare challenge without weakening signature verification or changing the accepted OS image. It updates only the target SFTP package; the verifier does not remove the daemon or attempt a desktop dependency cascade. Guest [#50518735015](https://github.com/zharia/orun/actions/runs/50518735015) is executing this revised path. Basic Testing [#50518735014](https://github.com/zharia/orun/actions/runs/50518735014) passed, including the updated static assertions. The package update, wrong-host-key rejection, authenticated scheme registration and full live guest filesystem matrix remain unverified until the guest workflow completes. The accepted OS image has not been rebuilt.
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
