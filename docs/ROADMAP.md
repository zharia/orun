# Roadmap

This is a capability roadmap, not a calendar promise. A phase advances when its exit criteria are evidenced.

## Phase 0 — Project definition
- [x] Establish charter, repository structure, policies and planning scaffold.
- [x] Accept the initial Redox/QEMU platform and machine/host identity separation decisions (ADR-0001 and ADR-0002).
- [x] Draft the initial threat model, trust boundaries, security invariants and conformance requirements; owner/security review and residual-risk acceptance remain pending.
- [ ] Select licence and contribution governance (ADR-0005 recommends Apache-2.0 and DCO; owner approval required).
Exit: scope, governance and architecture constraints are reviewed and approved; no licence or security approval is implied by a draft.

## Phase 1 — Running Redox OS golden path
- [x] Validate rootless Podman and host FUSE prerequisites in the successful hosted build workflow.
- [x] Pin the Redox build-system source revision and record the selected official mirror.
- [x] Pin the Debian build-container base image digest and immutable package snapshot; signature/hash verification remains enabled.
- [ ] Complete actual nested-checkout package inventory capture, transitive Cookbook source SBOM and hosted-runner provenance; the current published image's evidence artifact is missing its package manifest.
- [ ] Optionally validate the Nix development shell and commit its lock file; do not make native Nix Redox builds a prerequisite.
- [x] Build a Redox x86-64 desktop disk image from the pinned source revision.
- [x] Launch Redox under QEMU using the documented local configuration (user-reported).
- [x] Demonstrate functioning Redox userspace and ordinary guest operation (user-reported).
- [x] Demonstrate guest filesystem write/read and file persistence across a QEMU restart (user-reported).
- [x] Capture a reproducible boot evidence bundle with exact host/QEMU configuration and failure diagnostics.
- [x] Independently reproduce the complete golden path through the automated QEMU boot-verification workflow.
- [ ] Validate the procedure from a clean supported host environment (hosted CI proves the pinned QEMU path; a separately provisioned local-host reproduction remains outstanding).
- [x] Implement the native Redox SFTP scheme and libssh2 client package; host acceptance is green and live guest acceptance is tracked under WS-10.
Exit: a clean supported setup produces a running, operable Redox OS instance under QEMU, including filesystem write/read across restart. **Hosted CI acceptance has passed** against the published image; clean independently provisioned host reproduction and complete build-provenance capture remain open. A build, image, QEMU process or early boot message alone does not pass. See [the golden-path specification](specifications/runtime/REDOX_QEMU_GOLDEN_PATH.md).

## Current technical acceptance state (2026-12-19)

- Redox image creation is opt-in and manual-only. Routine CI, QEMU and WS-10 acceptance must consume the existing published image; see [the normative reuse policy](specifications/runtime/REDOX_IMAGE_REUSE_POLICY.md).
- Phase 1 hosted boot/userspace/restart-persistence acceptance is complete. TD-010 provenance is partial because the baseline image artifact lacks its container package manifest; the collector fixture passes, but real capture awaits a future explicitly authorised OS build.
- WS-10 host adapter/libssh2 acceptance passes. Live guest installation and filesystem/security acceptance remains in progress; the active 120-minute sentinel run is [#50484386552](https://github.com/zharia/orun/actions/runs/50484386552). It uses the published image and a restored source/build cache; no full OS build is permitted.
- Phases 2–6 are not implemented. Their detailed requirements are specified, but identity authority/key custody, durable state, compatibility admission, fencing/migration, seats and decentralised operation still require architecture decisions, implementation and conformance evidence. Do not mark a phase complete from its specification alone.
- M0 licence and security-risk dispositions remain owner decisions, not implementation tasks.

## Phase 2 — Machine identity and lifecycle
- [ ] Specify identity, ownership and lifecycle state machine.
- [ ] Separate host identity from machine identity.
- [ ] Define persistent, volatile, derived and host-bound state.
- [ ] Implement create, start, stop, inspect and destroy.
- [ ] Add lifecycle and persistence regression tests.
Exit: identity and lifecycle survive runtime restart and are tested.

## Phase 3 — Persistence and recovery
- [ ] Specify snapshot/restore semantics and consistency boundaries.
- [ ] Implement durable snapshots and integrity verification.
- [ ] Demonstrate restore on a compatible host.
- [ ] Test interrupted writes, partial snapshots and recovery.
Exit: authoritative state is restorable with integrity evidence.

## Phase 4 — Secure host transfer
- [ ] Define host trust, admission, authorisation and key lifecycle.
- [ ] Specify compatibility manifests and transfer protocol.
- [ ] Implement stop/snapshot/transfer/restore on a second host.
- [ ] Verify identity continuity and prevent split-brain authority.
- [ ] Test malicious, stale, interrupted and incompatible transfers.
Exit: restart-based migration works within an explicit compatibility envelope.

## Phase 5 — Seats and devices
- [ ] Define seat model independently of machine identity.
- [ ] Support terminal attach/detach.
- [ ] Specify GUI seat and device ownership.
- [ ] Demonstrate seat reconnection without identity change.
Exit: interfaces can come and go while the machine remains itself.

## Phase 6 — Decentralised operation and live-migration research
- [ ] Define discovery and placement model.
- [ ] Specify peer trust and policy-controlled resource sharing.
- [ ] Evaluate RISC-V and additional architectures.
- [ ] Research live-migration feasibility and consistency constraints.
- [ ] Implement only within a stated, tested compatibility envelope.
Exit: decentralised operation and any live-migration capability have explicit guarantees and measured limits.

Security review, reproducible builds, testing, documentation, performance baselines and recovery planning are cross-cutting gates.


## Historical execution record — 2026-12-18

- **Phase 0:** architecture decisions and threat-model draft are recorded and indexed. The licence/contribution decision and explicit owner/security disposition of critical residual risks remain approval gates; drafts are not approvals.
- **Phase 1:** local Redox userspace and restart persistence have been demonstrated by the operator. Independent CI evidence remains outstanding. The previous boot attempt reached the UEFI selector but did not reach the kernel; the verifier now selects the default mode. A later attempt failed before QEMU because the image resolver selected a legacy artifact without kernel provenance. The resolver now filters by source configuration, exact kernel revision, successful build status and unexpired artifacts before download.
- The ABI-compatible Redox image build is [#50349038770](https://github.com/zharia/orun/actions/runs/50349038770), running under the 210-minute timeout. The previous 30-minute build produced no image and failed to save its mutable sccache cache; future cache snapshots exclude sccache.
- **WS-10:** host-side libssh2/OpenSSH and Redox adapter acceptance are passing. Live guest filesystem acceptance remains gated on the compatible image and one complete guest run.

The milestone exit criteria remain unchanged. This status record is not a completion claim.

## Current execution update — 2026-12-19

The extended image build [#50349038770](https://github.com/zharia/orun/actions/runs/50349038770) completed its 210-minute job without producing an image. This was a real source-build failure, not a timeout: the upstream `installer-gui` Cargo manifest is nested under the separately built `installer` package. The existing host-tools patch makes the parent installer an explicit Cargo workspace root, while the GUI package is deliberately excluded from that parent package. Cargo consequently refused to build `gui/Cargo.toml` because it detected the parent workspace but the GUI package was not a member. The ordinary installer package itself compiled successfully.

The correction extends `0003-fstools-cargo-workspace-boundary.patch` to give `installer/source/gui/Cargo.toml` its own explicit `[workspace]` boundary, matching the existing treatment of the installer and RedoxFS packages. Patch validation and Basic CI now guard this exact path. The build workflow's cache invalidation has also been narrowed: a change to Ọ̀run's Redox target configuration discards compiled outputs, while local recipe/kernel patches retain the large compatible build tree and rely on Cookbook's dependency fingerprints to rebuild affected packages. This preserves the reusable cache produced by #50349038770 instead of needlessly repeating the multi-hour toolchain build.

The run successfully exported the OCI base container and saved its run-scoped cache (the cache archive completed at 100%; the earlier sccache archive failure belongs to #50344650215, not this run). It uploaded build diagnostics but no disk-image artifact. Both automatic post-build workflows were therefore correctly skipped because the build conclusion was failure; no QEMU boot or guest SFTP acceptance occurred. The next image build must pass before either acceptance gate can execute.


## Execution status — 2026-12-19 00:47 UTC

The authoritative status, current CI evidence and acceptance boundary are maintained in [Execution status](EXECUTION_STATUS.md).

- **M1:** Build Redox [#50415412713](https://github.com/zharia/orun/actions/runs/50415412713) is still active from a cold cache; the image has not yet been produced. The installer-GUI workspace defect is corrected. QEMU userspace and restart-persistence acceptance remain pending.
- **WS-10:** host/adapter acceptance [#50423252900](https://github.com/zharia/orun/actions/runs/50423252900) passed. Full live-guest acceptance remains gated on the new ABI-compatible image.
- **Cache:** the previous archive was 11.8 GB, above GitHub's default 10 GB repository allowance. The compact-cache policy excludes the OCI base archive, final disk image, host Cargo registries and sccache; Build Redox is the sole writer and WS-10 workflows restore from its broad prefix. Consolidated pinned-container/provenance validation build [#50423253019](https://github.com/zharia/orun/actions/runs/50423253019) is pending behind the active cold build; the new archive size has not yet been measured.
- **Website:** browser gate and first screenshot inspection passed; Pages [#50419376475](https://github.com/zharia/orun/actions/runs/50419376475) deployed successfully. The verified photo-credit refresh and expanded ten-screenshot browser suite passed in [#50420799641](https://github.com/zharia/orun/actions/runs/50420799641); the updated site is deployed and the final screenshots were inspected.
- **CI:** Basic [#50420180435](https://github.com/zharia/orun/actions/runs/50420180435), Engineering [#50420180419](https://github.com/zharia/orun/actions/runs/50420180419) and Integration [#50420063248](https://github.com/zharia/orun/actions/runs/50420063248) passed.

M0 remains blocked on explicit owner/security approval of the proposed Apache-2.0/DCO model and residual-risk dispositions. No licence or risk acceptance is inferred.


## Current execution record — 2026-12-19 11:50 UTC

- **Phase 0:** architecture and threat-model documentation are prepared. Licence selection and explicit owner/security disposition of residual risks remain open.
- **Phase 1:** independent CI acceptance passed. Build Redox [#50477156823](https://github.com/zharia/orun/actions/runs/50477156823) produced the pinned x86_64 image; Boot Verification [#50483152360](https://github.com/zharia/orun/actions/runs/50483152360) proved login, ordinary commands, filesystem write/read and persistence across QEMU restart. The verifier's prompt matcher now accepts Redox's actual non-root `$` prompt.
- **Build provenance:** the current image's checksum and core revision/toolchain evidence are verified, but its package manifest was absent because the old nested-Git collector aborted on root-owned worktrees. The collector is corrected and a synthetic fixture is in Basic CI. TD-010 remains open; no image rebuild is authorised merely to regenerate metadata.
- **Cache:** build run #50477156823 restored a 14,877,738,546-byte cache and saved a 14,878,510,430-byte archive, but WS-10 guest run #50482122384 reported a cache miss for every restore key. The 14.8 GB archive was not reliably retained/available to consumers; TD-012 tracks cache compaction. The producer now excludes pinned recipe source checkouts and reports source/target sizes, but a smaller retained archive and guest cache hit remain unverified until a future explicitly authorised image build. The disk image itself is a separate published artifact and is downloaded/checksum-verified.
- **WS-10:** host adapter/libssh2 acceptance [#50483214071](https://github.com/zharia/orun/actions/runs/50483214071) passed. Live guest acceptance [#50482122384](https://github.com/zharia/orun/actions/runs/50482122384) has verified the existing image and is building the signed SFTP package repository. It remains open until the guest filesystem/security matrix passes.
- **Rebuild constraint:** Build Redox is manual-only with a required task-specific reason. Boot verification can be explicitly rerun by changing only `tests/redox/boot-verification-trigger`; it consumes the published image and cannot rebuild Redox.
