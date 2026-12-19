# Technical debt and unresolved engineering questions

This register includes deliberate deferrals and gaps. It is not a defect list for code that does not yet exist.

| ID | Item | Impact | Planned resolution | Status |
|---|---|---|---|---|
| TD-001 | Project licence and governance undecided | External contributions and redistribution ambiguous | ADR and licence review before external contributions | Open |
| TD-002 | Machine identity format and key custody undefined | Identity continuity/recovery cannot be safely implemented | Threat model and identity specification | Open |
| TD-003 | State boundaries not specified | Snapshot and migration correctness cannot be established | State taxonomy and persistence specification | Open |
| TD-004 | Host compatibility model undefined | Transfer target eligibility uncertain | Compatibility profile specification | Open |
| TD-005 | Threat model owner/security review and residual-risk acceptance pending | Security requirements are documented but not approved; unaccepted assumptions must not be treated as controls | Owner/security review the threat register, prioritise risks and explicitly accept, reject or assign residual risks | Draft complete; review pending |
| TD-006 | Independent Redox/QEMU boot and restart-persistence evidence pending | M1 remains incomplete; a source build or host test does not prove a reproducible clean-runner guest | Run the separate QEMU boot verifier against the exact image, inspect serial evidence, execute userspace and filesystem checks, then restart and verify persistence | In progress — installer-GUI workspace defect corrected; Build Redox #50415412713 is active after a cold-cache miss. The previous cache archive was 11.8 GB, above the default 10 GB allowance; cache path reduced and sole-writer policy implemented. Compact-cache validation #50418977306 is queued. No image/boot/persistence acceptance is yet evidenced. |
| TD-007 | Migration transaction and split-brain prevention undefined | Duplicate or lost authoritative state | Transfer protocol and failure-state model | Open |
| TD-008 | Nix is optional development tooling, not the Redox build substrate | Treating Nix as a required target toolchain would misrepresent the supported build path | Keep the upstream rootless Podman build as the supported Redox image path; retain Nix only as optional developer tooling | Accepted constraint; not outstanding debt |
| TD-009 | Unicode brand may not be supported by every tool | Inconsistent display/identifiers | Use Ọ̀run in prose and ASCII orun in technical identifiers | Accepted constraint |
| TD-010 | Redox build inputs are not yet fully hermetic | The build records the final redox-base image ID, Containerfile SHA-256, host OS and tool versions, but the upstream Debian tag is mutable and the installed apt package manifest/transitive provenance is not yet recorded | Pin or retain the upstream container digest and record the complete container package/toolchain manifest; evaluate a snapshot package source and mirror provenance | Open |
| TD-011 | Live Redox SFTP guest filesystem acceptance pending | Host tests do not prove the complete Redox-side filesystem contract | Against a provenance-verified ABI-compatible guest, pass installation, host-key rejection, authentication, registration, confinement, read/write, rename, truncate, append, unlink, mkdir and rmdir | In progress — kernel pin `24b4775f12f23b2fe3b86c31085fa1cc8edec52a` fixes the missing `Frenameat`/`Flinkat` ABI; adapter workaround removed. Host acceptance #50416027134 passed. The complete guest run awaits a newly built image; #50415412713 is active and compact-cache build #50418977306 is queued. |

Each entry should have evidence, impact, workstream, proposed resolution and status. Close only when the underlying risk is resolved, not merely documented.

## Current execution update — 2026-12-19

The extended image build [#50349038770](https://github.com/zharia/orun/actions/runs/50349038770) completed its 210-minute job without producing an image. This was a real source-build failure, not a timeout: the upstream `installer-gui` Cargo manifest is nested under the separately built `installer` package. The existing host-tools patch makes the parent installer an explicit Cargo workspace root, while the GUI package is deliberately excluded from that parent package. Cargo consequently refused to build `gui/Cargo.toml` because it detected the parent workspace but the GUI package was not a member. The ordinary installer package itself compiled successfully.

The correction extends `0003-fstools-cargo-workspace-boundary.patch` to give `installer/source/gui/Cargo.toml` its own explicit `[workspace]` boundary, matching the existing treatment of the installer and RedoxFS packages. Patch validation and Basic CI now guard this exact path. The build workflow's cache invalidation has also been narrowed: a change to Ọ̀run's Redox target configuration discards compiled outputs, while local recipe/kernel patches retain the large compatible build tree and rely on Cookbook's dependency fingerprints to rebuild affected packages. This preserves the reusable cache produced by #50349038770 instead of needlessly repeating the multi-hour toolchain build.

The run successfully exported the OCI base container and saved its run-scoped cache (the cache archive completed at 100%; the earlier sccache archive failure belongs to #50344650215, not this run). It uploaded build diagnostics but no disk-image artifact. Both automatic post-build workflows were therefore correctly skipped because the build conclusion was failure; no QEMU boot or guest SFTP acceptance occurred. The next image build must pass before either acceptance gate can execute.

### Cached host-tool invalidation — 2026-12-19

A restored Redox build cache can contain an existing `build/fstools` directory. Merely patching `mk/fstools.mk` does not force GNU Make to rerun that directory target, because the makefile is not itself a prerequisite of the target. `prepare.sh` now compares the SHA-256 of the workspace-boundary patch with a build-cache marker and removes only `build/fstools` when the marker is absent or stale; the host Cargo target cache (`build/fstools-target`), compiler/toolchain, OCI image and other Redox build outputs remain reusable. `build.sh` records the patch hash in build evidence and writes the marker only after a successful complete image build. This ensures the new GUI `[workspace]` declaration is actually applied on the resumed build and prevents an unsuccessful build from falsely certifying the cache.


## Execution update — 2026-12-19 00:25 UTC

See [canonical execution status](../EXECUTION_STATUS.md). The current cold image build has a cache miss rather than a code/preflight failure; the workspace patch and narrow cache invalidation are guarded by Basic CI. Do not claim M1 or WS-10 complete until their separate live-guest workflows produce passing evidence. TD-010 (hermetic upstream container and transitive package provenance) remains a distinct reproducibility debt; it is not silently waived by the current build.


## Cache storage finding — 2026-12-19

The Build Redox cache upload in #50349038770 transmitted 11,815,989,905 bytes. GitHub's default repository cache allowance is 10 GB, so the subsequent cache miss in #50415412713 is consistent with automatic eviction. The cache path is now reduced by excluding the base OCI archive, final disk image, host Cargo registry/git directories and sccache. The WS-10 guest workflow no longer writes a duplicate full source/build cache and now restores from the canonical broad Build Redox prefix. The next Build Redox run reports uncompressed component sizes; the cache work remains open until the saved archive is actually restored by a subsequent run.


## Website QA and photo-credit closure — 2026-12-19

Pages run #50419376475 passed the browser gate and deployed successfully; its desktop/mobile screenshot set was inspected. The homepage, Why and security-operations photo credits are now verified and displayed adjacent to their imagery. The Why-page parallax image was replaced with a source-verified photograph, and the expanded browser suite checks image loading, credits, reduced-motion page fade and mobile navigation. The updated Pages run #50420063008 is queued for final verification and deployment. The manual screenshot review of the refreshed nine-image artifact remains pending.


Current website QA is tracked in [docs/design/WEBSITE.md](../design/WEBSITE.md): browser acceptance and first screenshot inspection passed in #50419376475; the verified-photo-credit refresh and nine-screenshot suite are running in #50420063008. TD-010 (hermetic container and transitive package provenance) remains separate and open.
