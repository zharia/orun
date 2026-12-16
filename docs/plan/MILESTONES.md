# Milestones

Milestones are capability gates. Dates are omitted until dependencies and uncertainty are understood.

| ID | Milestone | Workstreams | Completion gate |
|---|---|---|---|
| M0 | Project definition | WS-09, WS-07 | Scope, governance, ontology, threat model and architecture baseline approved |
| M1 | Running Redox OS golden path | WS-01, WS-03, WS-08 | Clean documented setup builds and launches a usable Redox x86-64 guest under QEMU; guest reaches functioning userspace, supports console/terminal command execution, demonstrates filesystem write/read and persistence across a QEMU restart; provenance and run evidence are recorded |
| M2 | Machine identity and lifecycle | WS-02, WS-03, WS-07 | Stable identity and lifecycle survive runtime restart; invariants tested |
| M3 | Persistent state and recovery | WS-04, WS-07, WS-08 | Consistent snapshot/restore with integrity verification and interruption tests |
| M4 | Secure restart-based migration | WS-03, WS-04, WS-05, WS-07 | Machine moves to second compatible host without identity or persistent-state loss |
| M5 | Detachable seats | WS-06, WS-02 | Terminal and initial GUI seats attach/detach without redefining identity |
| M6 | Decentralised placement | WS-05, WS-07, WS-08 | Peer discovery and policy-controlled placement without mandatory central control |
| M7 | Live-migration research gate | WS-03, WS-04, WS-05, WS-07 | Feasibility report, supported envelope and go/no-go decision |

## Governance
Each milestone requires scope, dependencies, acceptance criteria and evidence. Close it only when its gate is demonstrated. Split milestones that are too broad to validate. Link GitHub issues to milestones and workstreams. This file is the durable project index.
