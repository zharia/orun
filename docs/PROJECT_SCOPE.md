# Project scope and objectives

## Vision
Make the computer an enduring computational entity rather than a fixed physical object. Its identity, state and purpose can persist while execution moves between compatible physical hosts. The host supplies resources; it does not define the computer.

## Mission
Design and implement an open, secure, decentralised platform for creating, operating, preserving, recovering and migrating virtual computers.

## Core objectives
1. Define durable machine identity independent of any one host.
2. Separate machine identity and policy from host-specific execution.
3. Specify persistent, volatile, derived and host-bound state.
4. Boot and operate a useful Redox-based machine reproducibly.
5. Support unattended operation and attachable user interfaces (seats).
6. Provide secure machine backup, recovery and restart-based transfer.
7. Establish compatibility contracts for hosts, architectures, devices and state formats.
8. Progress toward live migration only when correctness and security are demonstrated.
9. Support decentralised discovery and placement without requiring a central control plane for local operation.
10. Make the system observable, testable and operable.

## In scope
Machine identity and lifecycle; host registration and resource admission; Redox integration; QEMU execution; state boundaries and snapshots; recovery and transfer; host compatibility; secure control plane; terminal and GUI seats; required networking, storage and device abstractions; Nix-based reproducible development; documentation and operational tooling.

## Out of scope initially
Replacing Redox or building a new kernel; building a hyperscaler; treating containers alone as a complete computer; arbitrary cross-hardware live migration; mandatory central control; premature multi-hypervisor support; prioritising a GUI before reliable unattended operation.

## Initial golden path
1. Reproducibly build or obtain the declared Redox guest image.
2. Boot it under QEMU on x86-64.
3. Operate it unattended with reliable terminal-first access.
4. Establish explicit machine identity and persistent storage.
5. Stop, restart and recover without losing authoritative state.
6. Transfer to a second compatible host using controlled restart-based migration.
7. Attach and detach a GUI seat without changing machine identity.
8. Investigate further architectures, including RISC-V, and live migration only after prior invariants hold.

SFTP is an initial operational and development path, not the definition of the product or its permanent control protocol.

## Making the world better
Computing remains tied to expensive, geographically concentrated and provider-controlled hardware. Host failure, provider lock-in and service discontinuation can strand users' computational environments. Ọ̀run aims to:
- increase user sovereignty over computational environments and data;
- make exit from a hardware vendor or cloud provider practical;
- improve resilience through recovery and relocation as first-class capabilities;
- extend software-environment longevity beyond individual machines;
- enable use of compatible, under-utilised or locally available compute;
- favour open interfaces and reduce proprietary lock-in;
- support local-first operation and reduce unnecessary dependence on remote platforms.

These are intended benefits, not achieved outcomes. Security, energy use, compatibility, network availability and operational complexity constrain them. Measure actual effects and state limitations candidly.

## Success criteria
The core proposition is demonstrated when an identified machine can be created, run, stopped, recovered and moved to a second compatible host while retaining its identity and required persistent state, with documented security and compatibility boundaries.

## Licensing and governance
The project-wide licence and governance model remain undecided. Resolve these before accepting external code contributions or distributing binaries. Record the choice in an ADR and audit third-party licence compatibility.
