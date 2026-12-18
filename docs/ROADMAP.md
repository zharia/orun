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
- [ ] Pin/record the upstream container image digest and remaining transitive toolchain/package provenance; the build is not yet fully hermetic.
- [ ] Optionally validate the Nix development shell and commit its lock file; do not make native Nix Redox builds a prerequisite.
- [x] Build a Redox x86-64 desktop disk image from the pinned source revision.
- [x] Launch Redox under QEMU using the documented local configuration (user-reported).
- [x] Demonstrate functioning Redox userspace and ordinary guest operation (user-reported).
- [x] Demonstrate guest filesystem write/read and file persistence across a QEMU restart (user-reported).
- [ ] Capture a reproducible boot evidence bundle with exact host/QEMU configuration and failure diagnostics.
- [ ] Independently reproduce the complete golden path through the automated QEMU boot-verification workflow.
- [ ] Validate the procedure from a clean supported host environment.
- [ ] Document SFTP only as optional auxiliary tooling if supported.
Exit: a clean supported setup produces a running, operable Redox OS instance under QEMU, including a demonstrated filesystem write/read across restart. A build, image, QEMU process or early boot message alone does not pass. See [the golden-path specification](specifications/runtime/REDOX_QEMU_GOLDEN_PATH.md).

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
