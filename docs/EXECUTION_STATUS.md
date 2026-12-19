# Execution status

**As of:** 2026-12-20
**Branch:** `main`
**Governing rule:** reuse the accepted Redox image. Do not rebuild it without an explicit OS-image change and a manual Build Redox dispatch with a task-specific reason.

## Acceptance summary

| Area | State | Evidence / remaining work |
|---|---|---|
| Redox x86-64 desktop image | **Accepted** | Build Redox [#50477156823](https://github.com/zharia/orun/actions/runs/50477156823); SHA-256 `701dfc4e53060287d5362902577bb581e6349c2ba3c5d9dad54e40ee741da374`; kernel `24b4775f12f23b2fe3b86c31085fa1cc8edec52a`. |
| QEMU userspace and persistence | **Accepted** | Boot Verification [#50483152360](https://github.com/zharia/orun/actions/runs/50483152360). |
| Website build, browser QA and deployment | **Accepted** | Pages [#50420799641](https://github.com/zharia/orun/actions/runs/50420799641). |
| WS-10 host adapter / libssh2 | **Accepted** | Host acceptance [#50503235869](https://github.com/zharia/orun/actions/runs/50503235869) and refreshed acceptance [#50520901349](https://github.com/zharia/orun/actions/runs/50520901349); host OpenSSH contract, adapter cross-compilation for Redox and daemon configuration/secret tests passed. |
| WS-10 live Redox guest | **Accepted** | Full guest acceptance [#50527179252](https://github.com/zharia/orun/actions/runs/50527179252): 22/22 guest checks passed; accepted image reused, no OS rebuild. |
| Compact guest cache (TD-012) | **Stable-key and OCI-container caching implemented; exact-key proof pending** | Exact-key `cache-hit=true` still requires a save run followed by a consuming run. No OS image rebuild. |
| Signing-key cache mitigation (TD-013) | **Legacy cache purge completed; owner disposition open** | Historical copies may remain exposed; owner/security review must decide trust-root rotation. |
| Build provenance (TD-010) | **Partially complete** | Complete package/container manifest, provider runner identity and transitive Cookbook SBOM remain open. |
| M0 governance/licensing | **Owner decision required** | Licence/contribution model and residual security-risk disposition remain unapproved. |
| M2–M7 | **Planned, not implemented** | Identity, persistence/recovery, secure migration, detachable seats, decentralised placement and live-migration research remain later phases. |

## Canonical image baseline

- Producer: [Build Redox #50477156823](https://github.com/zharia/orun/actions/runs/50477156823).
- Redox source: `099f7e44f8a2c97f491c6de1acb9621e9c9db035`.
- Kernel source: `24b4775f12f23b2fe3b86c31085fa1cc8edec52a`.
- SHA-256: `701dfc4e53060287d5362902577bb581e6349c2ba3c5d9dad54e40ee741da374`.
- Boot/persistence proof: [#50483152360](https://github.com/zharia/orun/actions/runs/50483152360).

## M8 — incremental Redox branding

**State:** host-side L1/L2 candidate staging and pinned L3 source patching are implemented; no branded image has been composed or accepted.

The deterministic L1 asset bundle and allowlisted L2 overlay run entirely on the host in disposable directories. The L2 composer validates manifest structure, safe relative paths, every path component, hashes, duplicate destinations and restrictive modes. It records intended ownership without changing host ownership. The published L1/L2 candidate artifact was independently inspected; its manifest binds the exact L1 manifest and all three staged payloads passed hash/mode verification. It explicitly excludes an image and records that composition has not occurred.

The pinned OrbUtils package workflow [#50537851496](https://github.com/zharia/orun/actions/runs/50537851496) completed successfully and produced `stage.pkgar` (14,931,222 bytes; SHA-256 `1f73153e50d2eaf79a6ff1409d62a9918a4d3641cd0fb906f02626f857135feb`). It saved a cache seed; exact-key restoration on a subsequent run is not yet proven.

### Latest L2 path-confinement correction

The initial symlink-hardening implementation correctly rejected a symlinked L1 manifest but emitted a generic “not a regular file” diagnostic, causing one regression assertion to fail. The same failure propagated to Engineering acceptance because it runs the same suite. The implementation now distinguishes final-component symlinks explicitly. A follow-up audit found two additional root-boundary issues: resolving the bundle before checking it followed a supplied bundle-root symlink, and resolving the output before checking it could write through a supplied output-root symlink. Both are now rejected before resolution; dedicated tests cover both cases.

Evidence on the pre-correction revision:
- Basic Testing [#50553805049](https://github.com/zharia/orun/actions/runs/50553805049): 7 branding build tests ran; six passed and the symlinked-manifest diagnostic assertion failed. Patch hygiene, shell automation and earlier focused checks passed.
- Engineering acceptance [#50553805173](https://github.com/zharia/orun/actions/runs/50553805173): acceptance-framework suite failed on the same assertion; documentation-links passed.
- WS-10 host adapter acceptance [#50553775196](https://github.com/zharia/orun/actions/runs/50553775196): passed, including OpenSSH contract integration and Redox cross-compilation.

The fix and expanded regressions are committed on `main`:
- Composer: `0a83eab420133f7faf4a55f2c8dbd09d3898bf93`.
- Regression tests: `65f1b61fba267bf4a8dd9f9dbf55172f99c7e94b`.

Fresh Basic and Engineering acceptance runs on the corrected revision are required; do not treat the earlier failed runs as validation.

### Remaining M8 gates

1. Fresh Basic and Engineering acceptance after the L2 root-symlink correction.
2. Exact-key OrbUtils package cache restore; requires an authorised manual package-workflow dispatch. The available GitHub connection does not expose dispatch, and the manual authorisation boundary has not been weakened.
3. Compose the overlay only against a disposable Redox base image; then QEMU visual/functional acceptance, guest operational/security checks and rollback verification.

**Image preservation:** no full OS build was run and the accepted image remains unchanged at SHA-256 `701dfc4e53060287d5362902577bb581e6349c2ba3c5d9dad54e40ee741da374`.

## Cross-cutting open work

- M0 governance/licensing and residual security-risk disposition.
- TD-010 complete package/container provenance and transitive Cookbook SBOM.
- TD-012 exact-key cache-hit proof.
- TD-013 owner/security disposition on historical signing-key exposure and trust-root rotation.
- M2–M7 identity authority, durable state/recovery, secure migration, detachable seats, decentralised placement and live-migration feasibility.
