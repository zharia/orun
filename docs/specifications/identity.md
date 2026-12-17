# Machine identity and ownership specification

- Status: Draft for architecture review
- Related decision: ADR-0002

## Identity classes

An implementation MUST distinguish Machine ID, Principal ID, Host ID, Runtime ID, Snapshot ID, Migration ID and Seat ID. They MUST NOT be interchangeable. In particular, Host ID and Runtime ID MUST NOT be used as Machine ID.

## Identity lifecycle

Machine ID is allocated once during authorised machine creation and remains stable until retirement. It is globally unique within its declared namespace. Creation MUST be durably recorded before the machine can become Stopped or Running.

A restored machine retains its Machine ID. A snapshot is not a new machine. Cloning requires an explicit authorised operation that creates a distinct identity, or the copy remains quarantined and non-authoritative. Two runtimes MUST NOT share active authority.

Retirement leaves a tombstone sufficient to prevent accidental reuse and support audit.

## Ownership and delegation

Ownership is a policy relationship between a machine and one or more principals. It is not inferred from host administrator status, login session, storage possession or network location. The model MUST support an owner/controller, scoped operators, expiry/revocation of delegation and audit attribution. The initial implementation MAY use one owner principal, but MUST keep owner identity separate from Machine ID.

## Machine authority

Machine authority is the strongly authenticated capability to authorise identity-bound transitions. It is distinct from ownership metadata and host authentication. Before production implementation, an accepted ADR MUST define key generation, binding, custody, signing format, rotation, revocation, recovery, clone handling and offline/delegation semantics. Use reviewed cryptographic libraries and standard protocols; do not invent cryptography.

## Execution leases and fencing

A machine has at most one authoritative active runtime. Every activation obtains a monotonically increasing execution epoch or equivalent fencing token bound to Machine ID and runtime/host assignment. A stale epoch MUST be unable to commit authoritative state after a newer epoch is issued.

A lease timeout alone is not proof that an old runtime stopped. If a host cannot be fenced or reliably revoked, automatic failover MUST remain disabled or require explicit operator recovery.

## Threats and controls

| Threat | Required control |
|---|---|
| Host impersonates a machine | Machine authority independent of Host ID |
| Copied image booted as clone | Explicit new identity or quarantined copy |
| Replayed operation | Nonce, expiry, operation ID and epoch |
| Concurrent runtimes | Single-writer lease and fencing |
| Stolen credential | Scoped delegation, revocation and audit |
| Lost key | Documented recovery; no silent identity reset |

## Conformance

Test identity stability across restart/migration; reject clone authority without explicit clone; reject stale epochs; enforce principal scope and revocation; attribute every identity-bound transition; and route key loss through documented recovery.

## Open decisions

Identifier format, cryptographic suite, custody, recovery authority, multi-owner policy, attestation and lease service remain unresolved.