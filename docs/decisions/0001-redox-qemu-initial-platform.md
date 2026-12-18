# ADR-0001: Redox OS and QEMU x86-64 as the initial platform

- Status: Accepted
- Date: 2026-12-15

## Context
Ọ̀run needs a concrete, reproducible implementation path exercising a real operating system and machine lifecycle without prematurely solving every host, device and architecture problem.

## Decision
Use Redox OS as the initial guest operating-system foundation and QEMU on x86-64 as the first execution substrate. Establish unattended, terminal-first boot before prioritising a graphical desktop. Use Nix flakes as optional development-environment documentation and input pinning. Nix is not the Redox build substrate or a prerequisite for the supported image build; the initial Redox build uses the upstream rootless Podman workflow with explicitly pinned source and recorded toolchain inputs.

## Alternatives
Building a new kernel was rejected for the initial phase because it distracts from machine identity and mobility. Broad multi-hypervisor support and GUI-first development are deferred until one reliable golden path exists.

## Consequences
The first compatibility envelope is narrow. QEMU and x86-64 details must not leak into abstract machine identity. Redox integration belongs behind documented boundaries.

## Security and failure
A local QEMU process is not automatically a secure remote host. Host trust, guest isolation, image provenance and state protection need separate specifications.

## Validation
A clean development environment must follow the documented boot procedure and obtain a usable guest with reproducible diagnostics.
