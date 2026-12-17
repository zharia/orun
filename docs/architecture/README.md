# Architecture

Normative interface behaviour belongs in docs/specifications/. Significant choices belong in docs/decisions/.

## Conceptual model

    Ọ̀run control and policy
              |
       Machine identity  <-->  Compatibility profile
              |
        Logical machine
              |
        Persistent state
              |
        Runtime instance
              |
      Execution substrate
              |
             Host

    Seats attach to a machine/runtime without owning machine identity.

This is a conceptual model, not an implementation diagram.

## Normative contracts

- [Machine model](../specifications/machine-model.md)
- [Identity and ownership](../specifications/identity.md)
- [Lifecycle](../specifications/lifecycle.md)
- [State and persistence](../specifications/state-and-persistence.md)
- [Host compatibility](../specifications/host-compatibility.md)
- [Snapshot and restore](../specifications/snapshot-restore.md)
- [Migration](../specifications/migration.md)
- [Initial threat model](../specifications/security/THREAT_MODEL.md)

## Constraints

- Machine identity is not a host identifier.
- Runtime instances are replaceable; persistent state has explicit ownership.
- Host-specific resources and state are declared, not presumed portable.
- Seats attach to machines but do not constitute them.
- Transfer requires compatibility checks, authenticated authority and recovery semantics.
- Local operation must not require a remote central service.

## First executable proof

The first runtime target is a usable Redox OS instance running under QEMU on x86-64. The operational definition and evidence requirements are in [the Redox/QEMU golden-path specification](../specifications/runtime/REDOX_QEMU_GOLDEN_PATH.md). This OS proof precedes implementation of Ọ̀run identity, persistence and migration semantics.

## Open design decisions

Identity-key construction and custody, principal cardinality, host attestation, fencing/lease implementation, portable device model, encryption-key recovery and live migration remain open. See the Proposed ADRs and relevant specifications.