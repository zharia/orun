# Execution status

**As of:** 2026-12-19 00:47 UTC  
**Canonical branch:** `main`  
**Observed HEAD:** `27d5a84c6b97a12194d641ff6d2d61983de2f21e`

This file is the concise, current execution record. Milestone completion is evidence-based; a successful source build, host test, cross-compile or workflow configuration check is not a substitute for live guest acceptance.

## Current state

| Work item | State | Evidence / completion boundary |
|---|---|---|
| M0 — governance and security baseline | **Blocked on owner review** | ADR-0005 proposes Apache-2.0 with DCO; no licence is selected or implied. The threat model is a review draft. The owner/security reviewer must disposition critical residual risks, especially authority/fencing, identity-key custody and recovery, malicious-host confidentiality, and supply-chain trust roots. |
| M1 — Redox/QEMU golden path | **Build in progress; guest acceptance pending** | Build run [#50415412713](https://github.com/zharia/orun/actions/runs/50415412713) is running from commit `94dea51956e05aba9b556487ced065f27e8fbabf`. Its cache-restore step reported a miss, so this is a cold build; the image-build step is active. No image or boot/persistence acceptance is yet evidenced. |
| WS-10 — Redox SFTP client scheme | **Host acceptance green; live guest acceptance pending** | Host/adapter workflow [#50416027134](https://github.com/zharia/orun/actions/runs/50416027134) passed. The consolidated guest workflow must still prove package installation, host-key rejection and authentication, scheme registration, confinement, read/write, rename, truncate, append ordering, unlink, mkdir and rmdir on the ABI-compatible guest. |
| Redox build-cache correction | **Implemented; compact-cache validation pending** | Commit `7c7f477` invalidates only cached `build/fstools` when the workspace-boundary patch hash changes. The 11.8 GB cache archive from #50349038770 exceeded GitHub's default 10 GB repository cache allowance; the subsequent cache miss is consistent with quota eviction. The current cache policy removes the base OCI tar, final disk image, host Cargo registry/git caches and mutable sccache from the cache payload. Build Redox is now the sole cache writer; WS-10 workflows restore the canonical cache with a broad compatible prefix and no longer create duplicate full-cache entries. New policy build [#50418977306](https://github.com/zharia/orun/actions/runs/50418977306) is pending behind the active cold build. Actual post-change cache size is not yet measured.
| Public website browser acceptance | **Browser gate implemented; first run found/fixed a nav-state defect; rerun active** | Pages run [#50419376475](https://github.com/zharia/orun/actions/runs/50419376475) passed the browser gate and deployed. The seven screenshots were inspected; desktop/mobile hierarchy, typography, contrast and responsive composition are coherent. The browser test exposed a navigation `aria-expanded` initialisation defect, fixed by binding the initial DOM as well as Astro-swapped pages. Photo credits have since been verified for the homepage hero (Taylor Vick), security operations (imgix) and Why-page parallax (Maxim Tolchinskiy). The expanded nine-screenshot suite and refreshed site are running in [#50420063008](https://github.com/zharia/orun/actions/runs/50420063008); its artifact review and deployment remain pending.
| Basic / engineering / integration checks | **Latest validation pending** | At the latest observed code state, Basic Testing [#50420180435](https://github.com/zharia/orun/actions/runs/50420180435) and Engineering Acceptance [#50420180419](https://github.com/zharia/orun/actions/runs/50420180419) passed. Integration Testing [#50420063248](https://github.com/zharia/orun/actions/runs/50420063248) passed. Earlier Engineering and Integration checks on the website source and cache-correction commits passed; cancelled runs were superseded by newer commits. |

## Build findings and corrective actions

1. The previous 210-minute build [#50349038770](https://github.com/zharia/orun/actions/runs/50349038770) failed at the upstream `installer-gui` Cargo workspace boundary. The Redox host-tools patch now creates a standalone workspace boundary for the excluded GUI crate as well as the installer and RedoxFS crates.
2. A restored build cache can retain the old `build/fstools` Make target even after its recipe patch changes. The current `prepare.sh` hashes the workspace patch and invalidates only that target when its marker is absent or stale. The marker is written only after a successful complete image build. Basic CI checks the patch and invalidation contract.
3. Build #50415412713 did **not** restore a cache. Inspection of #50349038770's cache-upload log shows an 11,815,989,905-byte archive. This exceeds GitHub's default 10 GB repository cache allowance and explains the likely eviction/cache-thrashing cycle. The revised cache payload excludes `.cache/redox-base.oci.tar`, the final disk image, host `~/.cargo/registry` and `~/.cargo/git`, and mutable sccache. The SFTP guest workflow no longer writes a second full cache; it restores the canonical Build Redox cache using the broad `redox-build-Linux-` prefix. A size-report step now records the largest cache directories before the next save. The reduced payload size must be verified in run #50418977306 before calling the cache issue resolved.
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

The public roadmap now reflects the actual Redox build and SFTP guest status rather than the stale previous-build narrative. The Pages workflow has been strengthened with a pinned Playwright/Chromium smoke suite. It exercises desktop/mobile layouts, navigation disclosure and focus, Astro route transitions, accordion accessibility state, reduced-motion fallbacks, actual homepage/industry image loads and browser runtime errors. It retains desktop/mobile screenshots as a run artifact and blocks deployment on failed assertions. The first browser gate passed and deployed in [#50419376475](https://github.com/zharia/orun/actions/runs/50419376475); its screenshots were inspected. The photo-credit and expanded nine-screenshot update is running in [#50420063008](https://github.com/zharia/orun/actions/runs/50420063008).


## Cache quota correction — 2026-12-19

The prior cache save reported 11,815,989,905 bytes. GitHub's default Actions cache storage is 10 GB per repository and evicts least-recently-used entries when the configured limit is exceeded; the cache miss on the next build is consistent with that policy. The workflow now caches only the reusable Redox source/build tree, excluding the OCI base archive, final disk image, host Cargo registries and mutable sccache. Build Redox is the only cache writer; the two WS-10 guest workflows restore from its broad prefix. The next build reports per-directory sizes so the remaining payload can be reduced if it still exceeds the configured quota. No billing/storage-limit increase was made.


## Verified website photography

The three incomplete photo-credit records have been resolved in `docs/design/WEBSITE.md` and the rendered pages. The homepage hero now credits Taylor Vick, the security operations hero credits the imgix Unsplash contributor account shown on the source page, and the Why-page parallax image now uses a verified power-grid photograph by Maxim Tolchinskiy. The updated browser suite checks visible credits and actual parallax image loading; deployment is pending in Pages run #50420063008.
