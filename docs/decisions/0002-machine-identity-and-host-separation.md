# ADR-0002: Machine identity is independent of host identity

- Status: Accepted
- Date: 2026-12-15

## Context
The defining proposition is that a computer can persist as its physical execution system changes. If identity derives from a host identifier, host replacement changes the machine's identity.

## Decision
Treat the logical machine and its identity as distinct from the host and each runtime instance. A machine may have successive runtime instances on different compatible hosts. Identity format, cryptographic construction, key custody and cloning protections remain to be specified before implementation.

## Alternatives
Host-derived identity was rejected because it binds the machine to its current substrate. Runtime-process identity was rejected because restart would create a new machine. A cryptographic construction is deferred until threat model and recovery requirements are defined.

## Consequences
APIs, persistence formats and control-plane operations must preserve this distinction. Migration tests must prove identity continuity. Concurrent clones and split-brain authority become explicit security problems.

## Security and validation
Stable identity must not permit unauthorised cloning, replay or takeover. Future tests must prove continuity across restart and compatible-host transfer, and reject unauthorised duplicate authority.
