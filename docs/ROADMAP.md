# Roadmap

This is a capability roadmap, not a calendar promise. A phase advances when its exit criteria are evidenced.

## Phase 0 — Project definition

- [x] Establish charter, repository structure, policies and planning scaffold.
- [x] Draft architecture baseline and initial threat model.
- [ ] Select project licence and approve contribution governance.
- [ ] Review and accept machine identity, state ownership and lifecycle ADRs.
Exit: scope, governance and architecture constraints are approved and reviewable.

## Phase 1 — Running Redox OS golden path

- [x] Pin the Redox build-system revision and record image provenance.
- [x] Reproducibly obtain a Redox x86-64 image.
- [x] Launch Redox under QEMU using documented configuration.
- [x] Demonstrate boot into functioning userspace.
- [x] Demonstrate usable console access and ordinary guest commands.
- [x] Demonstrate write/read and persistence across QEMU restart.
- [x] Capture a reproducible evidence bundle and failure diagnostics.
- [ ] Continue compatibility and operational regression coverage.
Exit: a clean supported setup produces a running, operable Redox OS instance under QEMU. Evidence is recorded in the Redox Boot Verification workflow and golden-path specification.

## Phase 2 — Machine identity and lifecycle

- [x] Draft machine model, identity, ownership and lifecycle contracts.
- [x] Separate host identity from machine identity.
- [x] Define persistent, volatile, derived and host-bound state.
- [ ] Approve identity authority/key custody and lifecycle ADRs.
- [ ] Implement create, start, stop, inspect and retire.
- [ ] Add lifecycle and persistence regression tests.
Exit: identity and lifecycle survive runtime restart and are tested.

## Phase 3 — Persistence and recovery

- [x] Draft snapshot/restore semantics and consistency boundaries.
- [x] Draft restart-based migration and fencing contract.
- [ ] Select and implement durable snapshot storage and integrity verification.
- [ ] Demonstrate restore on a compatible host.
- [ ] Test interrupted writes, partial snapshots and recovery.
Exit: authoritative state is restorable with integrity evidence.

## Phase 4 — Secure host transfer

- [x] Draft host compatibility and admission contract.
- [ ] Define host trust, admission, authorisation and key lifecycle.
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
- [ ] Evaluate additional architectures.
- [ ] Research live-migration feasibility and consistency constraints.
- [ ] Implement only within a stated, tested compatibility envelope.
Exit: decentralised operation and any live-migration capability have explicit guarantees and measured limits.

Security review, reproducible builds, testing, documentation, performance baselines and recovery planning are cross-cutting gates.