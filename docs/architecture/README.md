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

## Constraints
- Machine identity is not a host identifier.
- Runtime instances are replaceable; persistent state has explicit ownership.
- Host-specific resources and state are declared, not presumed portable.
- Seats attach to machines but do not constitute them.
- Transfer requires compatibility checks, authenticated authority and recovery semantics.
- Local operation must not require a remote central service.

## Current execution evidence

The current milestone, build, guest-acceptance and governance status is tracked in [Execution status](../EXECUTION_STATUS.md). The Redox source/container/snapshot and artifact evidence contract is defined in [Build provenance](../specifications/runtime/BUILD_PROVENANCE.md). Historical run references in specifications are diagnostic chronology; consult that record for the active run IDs.

## First executable proof

The first runtime target is a usable Redox OS instance running under QEMU on x86-64. The operational definition, definition of done and evidence requirements are specified in [the Redox/QEMU golden-path specification](../specifications/runtime/REDOX_QEMU_GOLDEN_PATH.md). This operating-system proof precedes the implementation of Ọ̀run identity, persistence and migration semantics.

## Views to develop
Lifecycle state machine; threat model and trust boundaries; state taxonomy and snapshot consistency; host compatibility and admission; control-plane/data-plane separation; seat attachment; migration transaction and recovery sequence.


## Decision and assurance records

- [Architecture Decision Records](../decisions/README.md) — accepted and proposed architectural decisions.
- [ADR-0001: Redox OS and QEMU initial platform](../decisions/0001-redox-qemu-initial-platform.md).
- [ADR-0002: Machine identity and host separation](../decisions/0002-machine-identity-and-host-separation.md).
- [Initial security threat model](../specifications/security/THREAT_MODEL.md) — assets, adversaries, trust boundaries, threat register, required controls and open decisions.

The threat model remains a draft pending owner/security review and explicit residual-risk acceptance. Its inclusion here is an index, not an approval claim.
