# Machine lifecycle specification

- Status: Draft for architecture review

## States

| State | Meaning |
|---|---|
| Created | Identity and initial metadata exist; no usable runtime |
| Provisioning | Initial storage/configuration is being created and validated |
| Stopped | No active runtime; authoritative persistent state is committed |
| Starting | Host admitted; state restore and runtime establishment in progress |
| Running | Exactly one runtime holds the current execution lease |
| Quiescing | New work stopped; outstanding writes/operations are drained |
| Snapshotting | Consistent snapshot boundary held |
| Transferring | Verified state is being handed to a compatible target |
| Recovering | Durable operation records are reconciled and one authority established |
| Failed | Operation/runtime failed; recovery or operator action required |
| Retired | Terminal state; ordinary start/restore/migration prohibited |

## Legal transitions

- Created → Provisioning → Stopped
- Provisioning → Failed
- Stopped → Starting → Running
- Starting → Failed
- Running → Quiescing → Stopped
- Running → Quiescing → Snapshotting → Running or Stopped
- Stopped → Snapshotting → Stopped
- Stopped or Quiescing → Transferring → Recovering → Stopped or Running
- Running → Failed
- Failed → Recovering → Stopped or Running
- Any non-Retired state → Retired, with explicit authorisation and retention policy

No other transition is legal unless added by a reviewed specification revision.

## Transition protocol

Every transition MUST authenticate the principal and scope, verify current state/preconditions, allocate an idempotent operation ID, persist intent before irreversible side effects, execute, persist result/new state atomically or through a recoverable journal, emit an audit event and return the durable operation result. Repeated requests with the same operation ID return the same result or an explicit in-progress state.

## Failure semantics

A timeout is not proof that a remote host/runtime stopped. If durability is uncertain, enter Failed or Recovering, not Stopped. If authority transfer is uncertain, do not start a new runtime until epoch/lease reconciliation. A failed snapshot preserves the previous committed state. Before migration commit, source may resume only after target is fenced. After commit, only target may activate; otherwise remain stopped and recover. Retired is terminal.

## Inspection

Lifecycle inspection exposes Machine ID, state, operation ID, state version, active Runtime ID and Host ID, execution epoch, last transition time and recovery reason. Secrets and sensitive payloads are not exposed.

## Conformance tests

Test every legal transition, reject illegal transitions, replay operation IDs, interrupt every multi-step operation at each durable boundary, simulate host loss and prove no failure path permits two authoritative runtimes.