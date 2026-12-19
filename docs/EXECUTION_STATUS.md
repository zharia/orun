# Execution status

**As of:** 2026-12-19 00:25 UTC  
**Canonical branch:** `main`  
**Observed HEAD:** `5c3739756db30104acd1ba9edaa2c2aa5452df96`

This file is the concise, current execution record. Milestone completion is evidence-based; a successful source build, host test, cross-compile or workflow configuration check is not a substitute for live guest acceptance.

## Current state

| Work item | State | Evidence / completion boundary |
|---|---|---|
| M0 — governance and security baseline | **Blocked on owner review** | ADR-0005 proposes Apache-2.0 with DCO; no licence is selected or implied. The threat model is a review draft. The owner/security reviewer must disposition critical residual risks, especially authority/fencing, identity-key custody and recovery, malicious-host confidentiality, and supply-chain trust roots. |
| M1 — Redox/QEMU golden path | **Build in progress; guest acceptance pending** | Build run [#50415412713](https://github.com/zharia/orun/actions/runs/50415412713) is running from commit `94dea51956e05aba9b556487ced065f27e8fbabf`. Its cache-restore step reported a miss, so this is a cold build; the image-build step is active. No image or boot/persistence acceptance is yet evidenced. |
| WS-10 — Redox SFTP client scheme | **Host acceptance green; live guest acceptance pending** | Host/adapter workflow [#50416027134](https://github.com/zharia/orun/actions/runs/50416027134) passed. The consolidated guest workflow must still prove package installation, host-key rejection and authentication, scheme registration, confinement, read/write, rename, truncate, append ordering, unlink, mkdir and rmdir on the ABI-compatible guest. |
| Public website browser acceptance | **Implemented; Pages workflow queued** | Commit `7c7f4772ef9b69c35077242f05d9f44964d0b873` invalidates only cached `build/fstools` when the workspace-boundary patch hash changes, preserving the host Cargo target cache and toolchain. Build run [#50416027051](https://github.com/zharia/orun/actions/runs/50416027051) is pending behind #50415412713. |
| Redox build-cache correction | **Implemented; follow-up build queued** | At observed HEAD, Basic Testing [#50416180695](https://github.com/zharia/orun/actions/runs/50416180695) and Engineering Acceptance [#50416180676](https://github.com/zharia/orun/actions/runs/50416180676) passed. On the cache-correction commit, Basic [#50416027044](https://github.com/zharia/orun/actions/runs/50416027044), Integration [#50416027082](https://github.com/zharia/orun/actions/runs/50416027082), Engineering [#50416027151](https://github.com/zharia/orun/actions/runs/50416027151), and WS-10 host acceptance [#50416027134](https://github.com/zharia/orun/actions/runs/50416027134) passed. |

| Basic / engineering / integration checks | **Green on the relevant code commits; latest checks running** | At observed HEAD, Engineering Acceptance [#50418547743](https://github.com/zharia/orun/actions/runs/50418547743) is running and Basic Testing [#50418547763](https://github.com/zharia/orun/actions/runs/50418547763) is pending. Integration Testing [#50418540641](https://github.com/zharia/orun/actions/runs/50418540641) is queued. The immediately preceding source checks passed except where superseded/cancelled by newer commits. |
| Public website browser acceptance | **Implemented; Pages workflow queued** | Pages run [#50418508556](https://github.com/zharia/orun/actions/runs/50418508556) is queued to run Astro check/build, Chromium responsive/interaction/reduced-motion/image-loading tests, upload seven screenshots and deploy only if browser acceptance passes. The prior website deployment [#50044183198](https://github.com/zharia/orun/actions/runs/50044183198) passed before this new gate existed. |

## Build findings and corrective actions

1. The previous 210-minute build [#50349038770](https://github.com/zharia/orun/actions/runs/50349038770) failed at the upstream `installer-gui` Cargo workspace boundary. The Redox host-tools patch now creates a standalone workspace boundary for the excluded GUI crate as well as the installer and RedoxFS crates.
2. A restored build cache can retain the old `build/fstools` Make target even after its recipe patch changes. The current `prepare.sh` hashes the workspace patch and invalidates only that target when its marker is absent or stale. The marker is written only after a successful complete image build. Basic CI checks the patch and invalidation contract.
3. Build #50415412713 did **not** restore a cache (the restore log says no cache was found for either the exact key or restore prefix). It is therefore rebuilding cold. The cache save step is configured to preserve the resulting build tree for subsequent runs. The separately queued #50416027051 includes the cache-invalidation correction; do not submit another full build while these two runs are unresolved.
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

The public roadmap now reflects the actual Redox build and SFTP guest status rather than the stale previous-build narrative. The Pages workflow has been strengthened with a pinned Playwright/Chromium smoke suite. It exercises desktop/mobile layouts, navigation disclosure and focus, Astro route transitions, accordion accessibility state, reduced-motion fallbacks, actual homepage/industry image loads and browser runtime errors. It retains desktop/mobile screenshots as a run artifact and blocks deployment on failed assertions. The first run is queued as [#50418508556](https://github.com/zharia/orun/actions/runs/50418508556); screenshot inspection and the final deployment result remain pending.
