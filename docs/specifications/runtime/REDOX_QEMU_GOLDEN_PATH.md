# Redox OS on QEMU: first golden path

## Status

**Target specification — not yet demonstrated.** This document defines the first executable proof for Ọ̀run. It does not claim that the build, boot or operation has already succeeded.

## Objective

Produce a reproducible, usable Redox OS instance running under QEMU on the initial x86-64 development platform.

The golden path is the running operating system. It is not the Nix shell, a successful compilation, a generated disk image, a QEMU process that remains open, a bootloader display, or a kernel that has only begun initialisation.

The first proof is deliberately narrower than the complete Ọ̀run proposition. Machine identity, durable state ownership, recovery and migration are subsequent capabilities built on top of a working guest.

## Build-environment decision

Use the upstream Redox rootless Podman build as the initial candidate path. Redox's official documentation recommends Podman to reduce build-environment variation; its native-build support matrix classifies Nix as experimental and warns that native builds are not guaranteed to succeed. Ọ̀run's Nix flake is therefore an optional development shell, not the assumed Redox build substrate.

The upstream documented sequence is to prepare the Podman environment, configure the Redox build (the upstream guide recommends beginning with `REPO_BINARY=1`), run `make all`, and launch the resulting `build/x86_64/desktop/harddrive.img` with `make qemu`. The no-GUI variant is `make qemu gpu=no`. Final image assembly uses FUSE outside the Podman container, so host FUSE support must be validated.

References: [Redox Podman build](https://github.com/redox-os/book/blob/master/src/podman-build.md), [Redox native build support matrix](https://github.com/redox-os/book/blob/master/src/building-redox.md), [Redox troubleshooting and debug methods](https://github.com/redox-os/book/blob/master/src/troubleshooting.md).

These commands describe upstream guidance, not a completed Ọ̀run run. Before claiming reproducibility, pin the Redox build-system revision and record submodule/recipe provenance, container and toolchain inputs, host requirements and the exact invocation. Do not silently build from a moving upstream branch.

## Golden-path sequence

1. **Prepare** — establish a clean, documented development environment with pinned or otherwise explicitly recorded tool versions and dependencies.
2. **Obtain/build** — acquire or build a Redox OS x86-64 image from a declared, traceable source and record its provenance.
3. **Launch** — start the image using a documented QEMU machine configuration.
4. **Reach userspace** — demonstrate that Redox has completed boot sufficiently to provide a usable operating environment.
5. **Operate** — interact with the guest through a documented console or terminal; execute guest commands and inspect the resulting output.
6. **Exercise basic system function** — demonstrate at minimum command execution, filesystem access, and a guest-side write/read operation where the selected image and environment support it.
7. **Record evidence** — preserve the exact source revision, image identity or checksum, tool versions, QEMU command/configuration, serial/console output, exit status and known limitations.

SFTP may be used as an auxiliary development or file-transfer path if it is supported by the selected Redox image. It is not a prerequisite for declaring the operating-system golden path successful, and it is not Ọ̀run's permanent control protocol.

## Definition of done

The golden path is complete only when all of the following are demonstrated from a clean, documented setup:

- The declared Redox x86-64 image is reproducibly obtained or built.
- QEMU launches the guest using documented configuration.
- The guest reaches a functioning Redox userspace, rather than stopping at firmware, bootloader, kernel-start or early-init output.
- A human or automated operator can access a guest console/terminal.
- At least one ordinary guest command executes and returns an observable result.
- Basic filesystem operation is demonstrated; where writable storage is configured, a file can be written and read back inside the guest.
- The evidence bundle identifies the exact inputs and records failures without misclassifying a still-running step as a completed failure.
- A second person can follow the instructions on a clean supported environment without relying on undocumented local state.

A graphical desktop is not required for this first gate. A headless or terminal-first Redox instance is acceptable if it meets the operational criteria above.

## Evidence record

Each successful run should record:

| Field | Required evidence |
|---|---|
| Source | Redox repository/source revision and build recipe or image origin |
| Artifact | Image filename, format, size and cryptographic checksum |
| Toolchain | Podman version, container image identity, Redox toolchain provenance, compiler/build tools and QEMU version; Nix/Nixpkgs revision where used |
| Host | Host OS, architecture and relevant virtualisation constraints |
| Launch | Exact QEMU arguments or checked-in launcher configuration |
| Boot | Complete relevant serial/console log, with timestamps where available |
| Operation | Commands executed and their outputs |
| Storage | Backing device/image details and guest-side read/write result |
| Result | Exit status, pass/fail criteria and deviations |

Do not fabricate missing evidence. Mark unavailable fields explicitly and distinguish an observed result from an inference.

## Failure handling

- Preserve the complete build and boot logs for failed runs.
- Record the command, working directory, environment and artifact checksum associated with each failure.
- Distinguish build failure, QEMU launch failure, guest boot failure, userspace failure and operator-access failure.
- Do not declare a job failed solely because an orchestration layer stopped reporting progress while a final process may still be running. Confirm process/job state and collect its terminal result.
- Keep diagnostics bounded and reproducible; avoid requiring operators to execute large, repetitive test suites to establish a basic boot result.

## Boundaries

This milestone does not prove:

- an Ọ̀run machine identity or identity continuity;
- durable state semantics across guest shutdown;
- snapshot consistency or recovery;
- transfer to another host;
- detachable GUI seats;
- decentralised placement;
- live migration.

Those are separate capabilities with their own specifications and acceptance gates. A running Redox guest is necessary, not sufficient, for the complete Ọ̀run system.

## Current implementation status

No successful golden-path run is claimed by this specification. The build recipe, image provenance, QEMU invocation, console path and operational evidence remain to be validated and recorded in the repository.
