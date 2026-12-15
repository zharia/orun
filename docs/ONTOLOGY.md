# Ọ̀run ontology

Use these terms consistently in code, specifications, issues and documentation.

| Term | Definition |
|---|---|
| Machine | The logical, enduring computational entity managed by Ọ̀run. Not a host, process or VM instance. |
| Machine identity | Stable identifier and identity material by which a machine is recognised; not derived solely from host identity. |
| Host | Physical or virtual system supplying execution resources. |
| Runtime instance | One execution of a machine on a host; replaceable without changing machine identity. |
| Execution substrate | Hypervisor, emulator, hardware and host facilities used to execute a runtime. Initial substrate: QEMU. |
| State | Information required to define or resume a machine. |
| Persistent state | Authoritative state expected to survive runtime and host-process termination. |
| Volatile state | Runtime state that may be lost on shutdown or restart. |
| Derived state | Reconstructible state computed from authoritative inputs. |
| Host-bound state | State tied to a particular host, device or non-portable resource. |
| Snapshot | Consistency-defined capture of declared machine state. |
| Restore | Reconstruction from a snapshot and required external state, with integrity and compatibility checks. |
| Migration | Transfer of machine execution and/or state to another host. |
| Live migration | Transfer while attempting to keep service interruption within a defined bound. |
| Seat | Attachable user interaction context, such as terminal or GUI. Not the machine itself. |
| Principal | Actor or security identity requesting an operation. |
| Capability | Explicitly granted authority for a bounded operation or resource. |
| Compatibility profile | Versioned constraints under which a machine state/runtime can operate on a host. |
| Control plane | Interfaces and services coordinating lifecycle, policy and placement. |

## Relationships
A machine has one stable machine identity and may have successive runtime instances. Each runtime executes on one host through an execution substrate. Machine state is classified by persistence and portability. A snapshot captures a declared consistency boundary; restore reconstructs from it. Migration is constrained by a compatibility profile. Seats attach to a machine but do not own its identity. Principals exercise capabilities through authorised operations.

## Naming conventions
Human-facing brand: Ọ̀run. Technical identifier: orun. Use machine, host and runtime precisely; do not use VM, instance, node, server or session as ambiguous synonyms. Add new domain terms here before they become pervasive.

## Open questions
Identity cryptographic construction and key custody; concurrent read-only replicas; configuration versus persistent-state boundary; seat ownership; formal distinction between host, peer and placement candidate.
