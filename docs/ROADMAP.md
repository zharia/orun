# Roadmap

This is a capability roadmap, not a calendar promise. A phase advances only when its exit criteria are demonstrated and the evidence is recorded.

**Current baseline:** the Redox x86-64 image and QEMU userspace/restart-persistence golden path are accepted in hosted CI. The existing image is the required baseline for guest acceptance. Building a new Redox OS image is manual-only and requires an explicit task-specific reason; routine source, package, documentation, cache and guest-test work MUST NOT rebuild it.

## Current delivery state — 2026-12-19

- **M0 — Project definition:** open. The proposed Apache-2.0/DCO contribution model and threat-model residual risks require explicit owner/security decisions. Agents must not infer approval.
- **M1 — Running Redox OS golden path:** hosted CI accepted. Build Redox [#50477156823](https://github.com/zharia/orun/actions/runs/50477156823) produced the published image; Boot Verification [#50483152360](https://github.com/zharia/orun/actions/runs/50483152360) proved userspace, filesystem write/read and restart persistence. Clean supported local-host reproduction and complete provenance capture remain open.
- **WS-10 — SFTP client scheme:** host implementation and acceptance passed in [#50499771925](https://github.com/zharia/orun/actions/runs/50499771925) and [#50500625576](https://github.com/zharia/orun/actions/runs/50500625576). Live guest acceptance remains open. Current guest run [#50498222175](https://github.com/zharia/orun/actions/runs/50498222175) is rebuilding the Redox prefix toolchain from a cold cache; it has not yet compiled the SFTP daemon or started the guest filesystem matrix. It predates the latest verifier/transport changes and cannot be final acceptance for current main.
- **TD-010 — Build provenance:** partially mitigated. The existing image checksum and core source/kernel/toolchain evidence are verified; package/container manifest, real collector output, provider-managed runner identity and complete transitive Cookbook SBOM remain open. Do not rebuild the existing image solely to regenerate metadata.
- **TD-012 — Cache hand-off:** a dedicated compact SFTP guest cache is now wired with a single emitted path manifest for restore/save, plus a one-time fallback to the previous broad guest cache. The old Build Redox cache has an incompatible path manifest. The compact archive size and a subsequent guest restore hit remain to be proven.
- **TD-013 — Package signing key and repository trust:** historical broad Actions caches included a private Cookbook signing key. Initial purge [#50503235919](https://github.com/zharia/orun/actions/runs/50503235919) found zero matching entries; the active old guest run may create one more, which the workflow-run migration will compact and purge. Owner/security review must decide whether the embedded trust root needs rotation. Production package repositories require authenticated, pinned key bootstrap rather than same-origin HTTP/TOFU. See [issue #8](https://github.com/zharia/orun/issues/8).
- **Website:** browser QA, screenshot inspection and Pages deployment accepted in [#50420799641](https://github.com/zharia/orun/actions/runs/50420799641).

## Milestones

### M0 — Project definition, governance and security baseline
- [x] Establish charter, repository structure, policies, ontology and planning scaffold.
- [x] Record initial architecture decisions and threat model as review documents.
- [ ] Owner approves or rejects the proposed licence/contribution model (ADR-0005 recommends Apache-2.0 and DCO).
- [ ] Owner/security review the threat model and explicitly accept, reject or assign residual risks.

**Exit:** scope, governance and architecture constraints are reviewed and approved. A draft is not approval.

### M1 — Running Redox OS golden path
- [x] Pin Redox source, kernel ABI, build container and package snapshot inputs.
- [x] Build and publish the Redox x86-64 desktop image.
- [x] Verify image checksum and kernel provenance before guest use.
- [x] Boot the published image under QEMU and reach usable userspace.
- [x] Demonstrate ordinary guest commands, filesystem write/read and persistence across QEMU restart.
- [ ] Independently reproduce the documented procedure from a clean supported local-host environment.
- [ ] Complete the residual build-provenance work in TD-010.

**Exit:** a clean supported setup produces a usable Redox guest under QEMU, with filesystem persistence and recorded provenance. Hosted CI acceptance has passed; local-host reproduction and full provenance capture remain open. See [the golden-path specification](specifications/runtime/REDOX_QEMU_GOLDEN_PATH.md).

### M2 — Machine identity and lifecycle
- [ ] Approve machine identity authority, key custody, rotation, revocation and recovery semantics.
- [ ] Define clone, delegation and ownership transfer semantics.
- [ ] Implement machine identity separately from host identity and runtime instance.
- [ ] Implement create/start/stop/inspect/destroy lifecycle operations.
- [ ] Prove identity continuity across runtime restart.

**Exit:** machine identity and lifecycle invariants survive restart and are tested.

### M3 — Persistence and recovery
- [ ] Review state taxonomy and ownership boundaries.
- [ ] Implement versioned durable snapshots and integrity verification.
- [ ] Define crash-consistent snapshot/restore and interrupted-write recovery.
- [ ] Demonstrate restore on a compatible host.
- [ ] Fault-inject partial snapshots, stale state and interrupted restore.

**Exit:** authoritative state is recoverable with integrity evidence and defined failure semantics.

### M4 — Secure restart-based migration
- [ ] Approve host trust, compatibility, admission and authorisation rules.
- [ ] Define the authority-store/CAS primitive and migration transaction.
- [ ] Implement monotonic epochs, durable journal and fencing.
- [ ] Transfer a stopped/snapshotted machine to a second compatible host.
- [ ] Prove identity continuity and prevent split-brain authority.
- [ ] Fault-inject malicious, stale, incompatible and interrupted transfers.

**Exit:** restart-based migration works within an explicit compatibility envelope, with recovery and fencing evidence.

### M5 — Detachable seats and devices
- [ ] Define terminal/GUI seat ownership independently of machine identity.
- [ ] Implement terminal attach/detach.
- [ ] Define GUI and device ownership/transfer semantics.
- [ ] Demonstrate seat reconnection without changing machine identity.

**Exit:** interaction endpoints can come and go while the machine remains itself.

### M6 — Decentralised placement
- [ ] Define discovery, peer identity and trust.
- [ ] Specify policy-controlled resource placement without mandatory central control.
- [ ] Implement the supported placement envelope.
- [ ] Test unavailable, stale, malicious and incompatible peers.

**Exit:** decentralised placement has explicit policy and trust guarantees.

### M7 — Live-migration research gate
- [ ] Produce a feasibility report and consistency model.
- [ ] Define the supported state/device/host compatibility envelope.
- [ ] Quantify downtime, state-transfer and recovery constraints.
- [ ] Record an explicit go/no-go decision before implementation.

**Exit:** feasibility and limits are documented and an explicit implementation decision is recorded.

## Cross-cutting technical debt

- **TD-001:** licence and governance approval — owner decision.
- **TD-005:** threat-model review and residual-risk disposition — owner/security decision.
- **TD-010:** complete build provenance and transitive source SBOM — partially mitigated.
- **TD-011:** live Redox guest SFTP filesystem/security acceptance — open.
- **TD-012:** corrected-manifest cache seed, measured size and subsequent restore hit — open.

See the [technical-debt register](technical-debt/REGISTER.md), [workstreams](WORKSTREAMS.md), and [canonical execution status](EXECUTION_STATUS.md) for detailed evidence. Specifications define requirements; they do not close implementation milestones.
