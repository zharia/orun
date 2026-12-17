# Machine migration specification

- Status: Draft for architecture review
- Initial mode: Restart-based migration

## Scope

Migration transfers execution responsibility for one logical machine from a source host to a compatible target. The initial contract is restart-based: quiesce, commit persistent state, transfer a verified snapshot, fence the source and start a new runtime. It does not promise continuity of memory, sockets, timers or device handles.

## Invariants

1. Machine ID remains unchanged.
2. At most one runtime holds authoritative execution authority.
3. Source remains authoritative until durable authority-transfer commit.
4. Target cannot execute authoritatively before state verification and a fresh fencing epoch.
5. After commit, source's prior epoch is fenced and cannot commit.
6. Compatibility and authority are checked before source is irreversibly relinquished.
7. Every step is idempotent or recoverable from a durable journal.
8. Ambiguous outcome stops both sides from acquiring new authority until reconciliation.

## Transaction phases

| Phase | Source | Target | Durable record |
|---|---|---|---|
| Requested | Running or Stopped | Unassigned | Migration ID, principal, source/target |
| Prepared | Running or Stopped | Reserved, non-authoritative | Compatibility result, reservation |
| Quiesced | Frozen or Stopped | Reserved | Final source generation |
| Transferring | Fenced from new writes | Receiving immutable state | Manifest and progress |
| Verified | Fenced | State verified, quarantined | Target verification |
| Committed | Old epoch revoked | New epoch issued | Authority epoch and commit marker |
| Activated | Non-authoritative | Runtime may start | Runtime ID and activation result |
| Completed | Released | Running or Stopped | Terminal result and audit |

## Protocol

1. Authenticate requester and migrate scope.
2. Authenticate source and target hosts.
3. Evaluate target compatibility and reserve resources.
4. Allocate Migration ID and durable journal.
5. Quiesce source, drain writes and commit a final generation.
6. Capture and transfer an authenticated snapshot.
7. Verify target content, format, identity and host bindings.
8. Fence source using a monotonic epoch or equivalent.
9. Atomically commit the new authority epoch and target assignment.
10. Activate target and verify health.
11. Release source resources and mark complete.

The authority transfer MUST be atomic from the control-plane perspective. If the store cannot provide atomic compare-and-swap or equivalent fencing, automated migration MUST remain disabled.

## Recovery and split-brain prevention

Recovery reads the durable journal and authority epoch and determines whether commit was crossed. Before commit, source may resume only after target is proven non-authoritative. After commit, only target may activate; if target recovery fails, the machine remains stopped while a new recovery is authorised. A lease timeout alone is insufficient: stale source writes must be rejected by fencing.

## Failure modes and tests

Inject failure at every phase: source crash, interrupted/corrupt transfer, target loss before/after commit, partition, stale source return, replayed request, late incompatibility and key loss. Prove no two runtimes can commit; pre-commit rollback preserves source authority; post-commit recovery never revives the old source; retries are idempotent.

## Deferred

Live migration, continuous memory transfer, device passthrough migration, network connection continuity and cross-architecture state translation are deferred.