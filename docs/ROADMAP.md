# Roadmap

This is a capability roadmap, not a calendar promise. A phase advances when its exit criteria are evidenced.

## Phase 0 — Project definition
- [x] Establish charter, repository structure, policies and planning scaffold.
- [ ] Select licence and contribution governance.
- [ ] Approve architecture baseline and initial threat model.
Exit: scope, governance and architecture constraints are reviewable.

## Phase 1 — Reproducible machine boot
- [ ] Validate Nix development and build environment.
- [ ] Pin Redox/QEMU toolchain and image provenance.
- [ ] Boot Redox under QEMU on x86-64.
- [ ] Establish unattended terminal access and SFTP development path.
- [ ] Capture logs and reproducible diagnostics.
Exit: fresh setup can boot a usable guest using documented steps.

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
