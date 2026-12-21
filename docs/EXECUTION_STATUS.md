# Execution status

**As of:** 2026-12-19 18:48 UTC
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


## WS-10 guided setup UX — 2026-12-21

The daemon's original hand-authored TOML workflow was inadequate for normal users. The guided profile manager is now implemented as a second binary in the existing SFTP package: `orun-sftp`.

### Delivered in this workstream

- In-process SSH host-key discovery in `orun-sftp-libssh2::scan_host_key`. It performs the SSH handshake with the existing libssh2 transport, returns the OpenSSH public-key line, algorithm and `SHA256:` fingerprint, and does not invoke `ssh-keyscan`.
- `orun-sftp setup`: guided endpoint/profile entry, bounded DNS/TCP/SSH discovery, optional comparison with an independently supplied fingerprint, explicit `TRUST` confirmation when no independent fingerprint is supplied, hidden password entry (ECHO and ECHONL disabled), confirmation, authenticated SFTP test, remote-root directory-type and listing checks, then persistence.
- `orun-sftp list` and `orun-sftp test <profile>`.
- `orun-sftp start`: execs the daemon in the foreground; Ctrl-C stops the service. It refuses a start when `/scheme/sftp` is already registered.
- `orun-sftp status` checks scheme registration; `orun-sftp logs` shows the last 40 daemon-log lines.
- `orun-sftp remove <profile>`: exact `REMOVE` confirmation, path-constrained credential removal, staged secret rename, atomic config update and rollback of the secret if config persistence fails.
- Daemon and manager now consume one shared `DaemonConfig`/`ProfileConfig` schema in `crates/orun-sftp-daemon/src/lib.rs`; strict unknown-field rejection and port/timeout defaults cannot drift between binaries. Manager-generated config is round-tripped through that shared schema before persistence. Credential storage is owner-only, non-symlink, same-directory temporary write plus atomic rename; the config and secret are separate. Failed config persistence removes the newly created secret.
- The Cookbook recipe source pin is refreshed to the manager implementation at `b809ad142e7de6f04817e664d5612687a4382991`; the package patch itself is maintained in this branch.

### CI findings and corrections

The first CI attempt exposed:
1. a stale Cookbook source pin that would have omitted the new manager from the guest package; corrected by refreshing `patches/redox/0002-orun-sftp-daemon-package.patch`;
2. incorrectly escaped Rust newline character literals in the hidden-input/secret-trimming path; the compiler caught both, and the literals were corrected in `b809ad142e7de6f04817e664d5612687a4382991`.

The earlier Basic run [#50880244422](https://github.com/zharia/orun/actions/runs/50880244422) passed shell hygiene, formatting and focused tests, but it preceded the final newline-literal correction. The current Basic run [#50880515210](https://github.com/zharia/orun/actions/runs/50880515210) passed on package-pin commit `91742bda82723fcf8b253c74527b95bfaae15128`. WS-10 host run [#50880515190](https://github.com/zharia/orun/actions/runs/50880515190) passed adapter, patch validation, OpenSSH protocol integration and Redox adapter cross-compilation, then stopped at the formatting gate because nightly `rustfmt` was not installed. After adding the component, run [#50880726233](https://github.com/zharia/orun/actions/runs/50880726233) exposed actual rustfmt differences in the new host-key discovery imports/tests; those were corrected in `0596b49` and `e06739d`. The Cookbook source pin was advanced to `e06739d` in `d7001f9`. Host run [#50881110634](https://github.com/zharia/orun/actions/runs/50881110634) also found rustfmt drift in the profile-manager and daemon files; those formatting corrections were applied, and the duplicated daemon/manager config structs were consolidated into a single shared schema. The package pin now targets `0080772dab38b660c79ebb716070876b183c3916`. Current Basic [#50881629253](https://github.com/zharia/orun/actions/runs/50881629253) and WS-10 host acceptance [#50881629243](https://github.com/zharia/orun/actions/runs/50881629243) are running against the shared-schema revision.

### Remaining acceptance work

- Confirm the current host workflow passes daemon manager unit tests, OpenSSH host-key discovery integration, standalone rustfmt checks and Redox adapter cross-compilation.
- Exercise the complete manager in a real Redox guest using the accepted image and controlled OpenSSH endpoint; do not rebuild the OS image merely for this user-space package.
- Add background service supervision, PID-based stop/restart and stronger process lifecycle recovery. Scheme-registration duplicate protection, status and log-tail are implemented; current `start` is intentionally foreground-only.
- Add robust profile update/replacement and a graphical Settings surface that reuses the same profile-management logic. The guest verifier now also exercises the actual `orun-sftp setup`, `list`, `test`, `remove`, `status`, `logs` and `start` entry points against the controlled OpenSSH server, including duplicate-start rejection; this new end-to-end guest path awaits dispatch/acceptance.
- Test cancellation, fingerprint mismatch, wrong password, unavailable endpoint, changed host key, non-directory remote root, persistence failures and removal recovery in automated tests/guest acceptance.

**Current state: implementation partial; not yet guest-accepted or ready to call complete.** The user-facing path no longer requires hand-editing TOML, manual secret-file creation or terminal `ssh-keyscan`, but full product acceptance remains open.
