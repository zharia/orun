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

Machine identity and lifecycle; host registration and resource admission; Redox integration; QEMU execution; state boundaries and snapshots; recovery and transfer; host compatibility; secure control plane; terminal and GUI seats; required networking, storage and device abstractions; reproducible development; documentation and operational tooling.

## Out of scope initially

Replacing Redox or building a new kernel; building a hyperscaler; treating containers alone as a complete computer; arbitrary cross-hardware live migration; mandatory central control; premature multi-hypervisor support; prioritising a GUI before reliable unattended operation.

## First golden path

The first golden path is complete only when a usable Redox OS x86-64 instance is running under QEMU. The guest must reach functioning userspace, provide an accessible console or terminal, execute ordinary guest commands and demonstrate basic filesystem operation. A successful build, image creation, QEMU process, bootloader display or early kernel output does not satisfy this gate.

The detailed definition of done and evidence requirements are in [the Redox/QEMU golden-path specification](specifications/runtime/REDOX_QEMU_GOLDEN_PATH.md).

## Machine model

Normative machine contracts are in [machine model](specifications/machine-model.md), [identity](specifications/identity.md), [lifecycle](specifications/lifecycle.md), [state and persistence](specifications/state-and-persistence.md), [host compatibility](specifications/host-compatibility.md), [snapshot/restore](specifications/snapshot-restore.md), [migration](specifications/migration.md) and the [initial threat model](specifications/security/THREAT_MODEL.md). These are drafts for review; they do not imply implementation.

## Licensing and governance

Project governance is described in GOVERNANCE.md and CONTRIBUTING.md. The project-wide licence remains undecided; proposed Apache-2.0/DCO terms are recorded in ADR-0005 pending repository-owner approval. Until accepted and a LICENSE file is present, no project-wide licence is claimed.

## Intended benefits and constraints

Ọ̀run aims to improve user sovereignty, portability, resilience, longevity, accessibility, open infrastructure and privacy. These are design goals, not achieved outcomes. Security, energy use, compatibility, network availability and operational complexity constrain them. Measure actual effects and state limitations candidly.