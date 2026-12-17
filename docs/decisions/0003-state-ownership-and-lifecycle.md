# ADR-0003: Machine-owned persistent state and explicit lifecycle authority

- Status: Proposed
- Date: 2026-12-17

## Context

Machine identity must outlive host and runtime replacement. Without explicit state ownership and lifecycle authority, persistent data, volatile runtime state and host-local resources become conflated. Recovery and migration then risk data loss or two authoritative runtimes.

## Proposed decision

1. The logical machine owns authoritative persistent state.
2. A runtime instance owns volatile execution state only while holding the current execution epoch.
3. Derived state is disposable only when its source of truth and reconstruction procedure are documented.
4. Host-bound state remains with the host unless explicitly re-provisioned or mapped.
5. Lifecycle transitions are durable, authorised and idempotent.
6. At most one runtime may commit authoritative state.
7. Failed or ambiguous transitions enter Failed or Recovering; they do not silently become Stopped or Running.

## Alternatives

Host-owned state was rejected because host replacement would change machine ownership. Runtime-owned persistent state was rejected because process termination would destroy durable machine state. Implicit best-effort lifecycle transitions were rejected because they cannot support reliable recovery.

## Consequences

Persistent formats, snapshots, storage APIs and lifecycle control carry Machine ID, state generation, operation ID and execution epoch. Host-specific resources require explicit compatibility and re-provisioning rules.

## Risks and validation

Authority/fencing and key custody remain open. Tests must inject failure at every transition boundary and prove single-writer authority, state integrity and identity continuity.