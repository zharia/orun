# ADR-0004: Restart-based migration before live migration

- Status: Proposed
- Date: 2026-12-17

## Context

Ọ̀run requires machine continuity across compatible hosts, but transparent live migration introduces memory, device, network and consistency problems before persistent state and identity authority are defined.

## Proposed decision

The first supported migration mode is restart-based: validate target compatibility and reserve resources; quiesce source and commit a consistent state generation; transfer and verify an authenticated snapshot; fence the source; commit authority to the target; restore and activate one target runtime.

Live migration, open-socket continuity, device passthrough migration and cross-architecture state translation are deferred.

## Alternatives

Live migration as the first mode was rejected because it multiplies correctness and security requirements. Copying a disk image and starting it without authority transfer was rejected because it permits cloning and split-brain execution.

## Consequences

The control plane needs a durable migration journal, idempotent phases, a commit point, target verification and enforceable fencing. After commit, the old source must never resume with its stale epoch.

## Risks and validation

The fencing primitive and authority store remain open. Failure injection at every phase must prove that no two runtimes can commit authoritative state.