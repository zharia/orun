# State taxonomy and persistence specification

- Status: Draft for architecture review

## State classes

| Class | Owner | Durability | Transfer rule |
|---|---|---|---|
| Authoritative persistent | Logical machine | Durable, versioned | Integrity-check and transfer or reconstruct |
| Volatile runtime | Runtime instance | Lost at runtime termination unless checkpointed | Not assumed portable |
| Derived | Declared source of truth | Rebuildable | May be omitted only with a reconstruction procedure |
| Host-bound | Host/resource binding | Host-local | Re-provision or explicitly map; never silently copy |
| Secret/authority material | Machine authority or principal | Protected durable storage | Separate key-transfer policy; excluded from ordinary snapshots by default |
| Audit/operation metadata | Control plane/machine journal | Durable and append-only where feasible | Required for recovery decisions |

## Authoritative state

The machine owns authoritative persistent state regardless of which host stores or executes it. A host may provide physical storage but does not become logical owner. Authoritative state includes durable machine filesystem data, machine configuration, lifecycle journal, state-format version, identity binding and policy required for reconstruction.

A successful write acknowledgement MUST mean the documented durability boundary has been met. Buffered or host-local durability MUST be reported as such.

## Volatile state

CPU registers, RAM pages, transient process state, device queues, open descriptors, timers and live network connections are volatile unless a future live-migration specification defines capture and restore. The initial contract is stop/snapshot/restore and does not promise continuity of sockets, timers or device handles.

## Derived and host-bound state

Caches, indexes and generated metadata are derived only when their source of truth and deterministic/bounded reconstruction procedure are documented. Host device paths, hardware serials, local addresses, host credentials, TPM handles and local resource handles are host-bound unless explicitly virtualised by a portable contract.

Host-bound state MUST be declared with compatibility requirements and a re-provisioning procedure. Missing bindings fail closed or require explicit degraded-mode approval.

## Persistence invariants

1. Every authoritative generation has a monotonic version/epoch.
2. A committed generation is immutable from a snapshot's perspective.
3. Writes and lifecycle transitions have defined commit points.
4. Recovery selects a complete committed generation, never arbitrary partial generations.
5. Integrity is verified before restore.
6. Anti-rollback policy applies to identity, authority and security metadata.
7. Failed snapshot/transfer cannot corrupt the last committed source generation.
8. State-format upgrades are explicit, versioned and recoverable from a verified pre-upgrade snapshot.
9. Host replacement does not change Machine ID.
10. Secrets are not exported merely because they are present in a disk image.

## Versioning

Persistent state carries a format identifier/version. Readers reject unknown mandatory fields and unsupported major versions. Minor versions add optional fields only under documented compatibility rules. Conversion defines source/target versions, semantics, failure recovery, downgrade policy and test fixtures.

## Conformance

Kill runtimes around commit boundaries; corrupt blocks/manifests; remove derived caches; replace hosts; scan snapshots/logs for secrets; attempt stale-generation restore; and interrupt format upgrades.