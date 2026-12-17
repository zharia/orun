# Machine model specification

- Status: Draft for architecture review
- Normative terms: MUST, MUST NOT, SHOULD and MAY have their RFC-style meanings.

## Purpose

Ọ̀run models a computer as an enduring logical entity rather than a host, process, hypervisor, disk image or device collection. This contract defines the entities and their ownership boundaries. It is a proposed implementation contract, not evidence that machine migration or durable identity is implemented.

## Terms

**Machine:** The durable logical computing entity. It consists of a stable Machine ID, ownership and authorisation policy, declared configuration and compatibility profile, authoritative persistent state, lifecycle metadata and zero or one authoritative active runtime.

**Machine ID:** Stable identity of the logical machine. It remains unchanged across stop, restart, restore and compatible-host migration. It is not derived from host ID, process ID, network address, storage serial or runtime ID.

**Host:** An execution substrate offering CPU, memory, storage, devices, networking, isolation and runtime capabilities. It has its own identity and trust status.

**Runtime instance:** One activation of a machine on one host. It has a unique Runtime ID, host binding, activation epoch and volatile state. A restart creates a new runtime instance, not a new machine.

**Persistent state:** Machine-owned durable information required to reconstruct the defined machine state after runtime termination.

**Seat:** An attachable user interaction endpoint, such as a terminal or graphical session. A seat may connect or disconnect without changing machine identity.

**Compatibility profile:** Versioned declaration of mandatory and optional host capabilities required to execute or restore the machine.

## Entity relationships

A machine may have successive runtime instances. Each runtime instance belongs to exactly one machine and one host. A host may execute multiple machines subject to admission and resource policy. A machine may have multiple authorised principals and seats. A snapshot is an immutable state capture, not a runtime or a new machine.

## Invariants

1. Machine identity is independent of host and runtime identity.
2. At most one runtime may hold the authoritative execution lease.
3. Persistent state is owned by the machine, not by the current host.
4. Host-bound resources are declared and never silently treated as portable.
5. Derived state may be discarded only when its source of truth and reconstruction procedure are defined.
6. A seat cannot create, transfer or revoke machine identity merely by attaching.
7. Restore and migration validate identity, authority, integrity and compatibility before execution.
8. Incompatible hosts are rejected before source authority is relinquished.
9. A retired identity is a tombstone and is not silently reused.

## Authority boundaries

The machine authority controls identity-bound transitions and the active execution lease. An owner principal controls policy and delegates scoped authority. A host controls its resources and admission decisions. A runtime controls volatile state while holding a valid lease. A seat controls only its own attachment and I/O channel. Possession of a disk image or knowledge of a Machine ID does not grant ownership.

## Failure model

Account for host loss, runtime crash during writes, storage corruption, interrupted snapshots/migration, replayed requests, duplicated images, concurrent clones, incompatible CPU/ABI/device/state formats, key compromise/loss, malicious hosts and network partitions.

## Conformance tests

Prove identity continuity across restart and host replacement; new Runtime ID on every activation; rejection of a second active runtime; seat attach/detach independence; explicit host-bound resource re-binding; fail-closed incompatible restore; and rejection of stale/duplicate authority.

## Open decisions

Identifier encoding, authority-key construction/custody, principal cardinality, key recovery, host attestation, fencing implementation, encryption-key recovery, portable device model and live migration remain open and are recorded in ADRs.