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

## First executable proof

The first runtime target is a usable Redox OS instance running under QEMU on x86-64. The operational definition, definition of done and evidence requirements are specified in [the Redox/QEMU golden-path specification](../specifications/runtime/REDOX_QEMU_GOLDEN_PATH.md). This operating-system proof precedes the implementation of Ọ̀run identity, persistence and migration semantics.

## Views to develop
Lifecycle state machine; threat model and trust boundaries; state taxonomy and snapshot consistency; host compatibility and admission; control-plane/data-plane separation; seat attachment; migration transaction and recovery sequence.
