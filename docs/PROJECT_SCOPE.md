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

## First golden path: a running Redox OS instance

The first golden path is complete only when a usable Redox OS x86-64 instance is running under QEMU. The guest must reach functioning userspace, provide an accessible console or terminal, execute ordinary guest commands and demonstrate basic filesystem operation. A successful build, image creation, QEMU process, bootloader display or early kernel output does not satisfy this gate.

The reproducible sequence is: prepare a clean development environment; obtain or build a provenance-recorded Redox image; launch it under documented QEMU configuration; reach userspace; operate the guest; and preserve the exact inputs, logs and operational evidence. A headless terminal-first guest is sufficient; a GUI is not required. SFTP is optional auxiliary tooling where supported, not the golden path itself.

The detailed definition of done and evidence schema are in [the Redox/QEMU golden-path specification](specifications/runtime/REDOX_QEMU_GOLDEN_PATH.md).

## Subsequent Ọ̀run capability path
1. Define and associate a durable machine identity independent of the QEMU process and host.
2. Define authoritative persistent state and distinguish it from volatile, derived and host-bound state.
3. Stop, restart and recover without losing authoritative state.
4. Transfer to a second compatible host using controlled restart-based migration.
5. Attach and detach terminal and GUI seats without changing machine identity.
6. Investigate further architectures, including RISC-V, and live migration only after prior invariants hold.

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
