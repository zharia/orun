# Redox OS on QEMU: first golden path

## Status

**Image build demonstrated; guest boot and operation remain unverified.** The first successful x86-64 desktop image was produced by Build Redox run [#5](https://github.com/zharia/orun/actions/runs/49675683886), from Ọ̀run commit `2a175e4e9e1158906590c59c9c3c8c2a4b914fa6`.

Build evidence records:
- Redox source: `https://github.com/redox-os/redox.git`
- Pinned revision: `099f7e44f8a2c97f491c6de1acb9621e9c9db035`
- Target: `x86_64/desktop`
- Build duration: 9,699 seconds (2 h 41 min 39 s)
- Exit status: 0
- Disk image size: 681,574,400 bytes (650 MiB)
- Disk image SHA-256: `8e7ebfc937c078d73be42a8cd8d2708fca8422a5848cf95c3ba4d8b73b7fa2a3`
- Container image reused: `false` (this was a cold-cache build)

The build generated the disk image and completed final filesystem installation. It did not launch QEMU. The image artifact is retained for seven days and the evidence artifact for fourteen days.

## Objective

Produce a reproducible, usable Redox OS instance running under QEMU on the initial x86-64 development platform.

The golden path is the running operating system. It is not the Nix shell, a successful compilation, a generated disk image, a QEMU process that remains open, a bootloader display, or a kernel that has only begun initialisation.

The first proof is deliberately narrower than the complete Ọ̀run proposition. Machine identity, durable state ownership, recovery and migration are subsequent capabilities built on top of a working guest.

## Build-environment decision

Use the upstream Redox rootless Podman build as the initial candidate path. Redox's official documentation recommends Podman to reduce build-environment variation; its native-build support matrix classifies Nix as experimental and warns that native builds are not guaranteed to succeed. Ọ̀run's Nix flake is therefore an optional development shell, not the assumed Redox build substrate.

The upstream documented sequence is to prepare the Podman environment, configure the Redox build, run `make all`, and launch the resulting `build/x86_64/desktop/harddrive.img` with `make qemu`. Ọ̀run initially tried `REPO_BINARY=1`, but hosted CI received a Cloudflare challenge instead of the binary repository signing-key TOML. Ọ̀run now sets `REPO_BINARY=0`, causing Cookbook packages to be built from source recipes and avoiding that binary repository. Ọ̀run sets `PREFIX_BINARY=0` because the hosted runner received HTTP 403 from Redox's prebuilt compiler-prefix endpoint; it builds GCC/binutils/LLVM from the pinned source and reuses the dated upstream Rust toolchain with `PREFIX_USE_UPSTREAM_RUST_COMPILER=1`. The no-GUI variant is `make qemu gpu=no`. Final image assembly uses FUSE outside the Podman container, so host FUSE support must be validated.

References: [Redox Podman build](https://github.com/redox-os/book/blob/master/src/podman-build.md), [Redox native build support matrix](https://github.com/redox-os/book/blob/master/src/building-redox.md), [Redox troubleshooting and debug methods](https://github.com/redox-os/book/blob/master/src/troubleshooting.md).

The pinned build's third-party GNU config workaround replaces the inaccessible GitLab raw endpoint with a commit-pinned GitHub mirror. The successful build proceeded through source package compilation and final image assembly without the earlier GitLab 403.

## Golden-path sequence

1. **Prepare** — establish a clean, documented development environment with pinned or otherwise explicitly recorded tool versions and dependencies.
2. **Obtain/build** — acquire or build a Redox OS x86-64 image from a declared, traceable source and record its provenance.
3. **Launch** — start the image using a documented QEMU machine configuration.
4. **Reach userspace** — demonstrate that Redox has completed boot sufficiently to provide a usable operating environment.
5. **Operate** — interact with the guest through a documented console or terminal; execute guest commands and inspect the resulting output.
6. **Exercise basic system function** — demonstrate at minimum command execution, filesystem access, and a guest-side write/read operation.
7. **Restart persistence** — write a file to the guest filesystem, sync it, restart QEMU using the same disk image, and read the file back.
8. **Record evidence** — preserve the exact source revision, image identity or checksum, tool versions, QEMU command/configuration, serial/console output, exit status and known limitations.

The automated follow-on workflow `Redox Boot Verification` downloads the image from the successful build run, boots it headlessly, logs in through the serial console, runs ordinary guest commands, writes and reads a marker file, syncs the filesystem, restarts QEMU, and verifies that the file remains. It is a separate workflow so the expensive source build is not repeated. It runs automatically after future successful main-branch builds and can be manually dispatched against an existing build run ID; the current successful image is run #49675683886. A successful workflow run, not merely a successful build, is required to claim the boot gate. The verifier writes `run.env` before boot and refreshes it after each stage, including on failure; it records the image checksum, QEMU version/command, per-boot status and duration, failure reason, and final result. A failed guest attempt therefore leaves machine-readable evidence alongside the serial transcripts rather than disappearing without a structured result. It invokes `qemu-system-x86_64` directly with the x86-64/desktop firmware, NVMe, CPU, memory, user-mode e1000 network device, VGA framebuffer, no-op HDA audio backend and serial-console settings from the pinned Redox `mk/qemu.mk`. QEMU's display output is disabled, but the virtual framebuffer and audio devices remain present so headless verification does not manufacture display/audio-device failures in guest services. It deliberately does not call `make qemu`: that target can re-enter the Redox compiler-prefix dependency graph and attempt to download prebuilt Clang even though the disk image is already built. The login shell prompt is colourised and is not the historical `>>>` prompt; the verifier now recognises the actual `user: <path># Redox OS on QEMU: first golden path

## Status

**Image build demonstrated; guest boot and operation remain unverified.** The first successful x86-64 desktop image was produced by Build Redox run [#5](https://github.com/zharia/orun/actions/runs/49675683886), from Ọ̀run commit `2a175e4e9e1158906590c59c9c3c8c2a4b914fa6`.

Build evidence records:
- Redox source: `https://github.com/redox-os/redox.git`
- Pinned revision: `099f7e44f8a2c97f491c6de1acb9621e9c9db035`
- Target: `x86_64/desktop`
- Build duration: 9,699 seconds (2 h 41 min 39 s)
- Exit status: 0
- Disk image size: 681,574,400 bytes (650 MiB)
- Disk image SHA-256: `8e7ebfc937c078d73be42a8cd8d2708fca8422a5848cf95c3ba4d8b73b7fa2a3`
- Container image reused: `false` (this was a cold-cache build)

The build generated the disk image and completed final filesystem installation. It did not launch QEMU. The image artifact is retained for seven days and the evidence artifact for fourteen days.

## Objective

Produce a reproducible, usable Redox OS instance running under QEMU on the initial x86-64 development platform.

The golden path is the running operating system. It is not the Nix shell, a successful compilation, a generated disk image, a QEMU process that remains open, a bootloader display, or a kernel that has only begun initialisation.

The first proof is deliberately narrower than the complete Ọ̀run proposition. Machine identity, durable state ownership, recovery and migration are subsequent capabilities built on top of a working guest.

## Build-environment decision

Use the upstream Redox rootless Podman build as the initial candidate path. Redox's official documentation recommends Podman to reduce build-environment variation; its native-build support matrix classifies Nix as experimental and warns that native builds are not guaranteed to succeed. Ọ̀run's Nix flake is therefore an optional development shell, not the assumed Redox build substrate.

The upstream documented sequence is to prepare the Podman environment, configure the Redox build, run `make all`, and launch the resulting `build/x86_64/desktop/harddrive.img` with `make qemu`. Ọ̀run initially tried `REPO_BINARY=1`, but hosted CI received a Cloudflare challenge instead of the binary repository signing-key TOML. Ọ̀run now sets `REPO_BINARY=0`, causing Cookbook packages to be built from source recipes and avoiding that binary repository. Ọ̀run sets `PREFIX_BINARY=0` because the hosted runner received HTTP 403 from Redox's prebuilt compiler-prefix endpoint; it builds GCC/binutils/LLVM from the pinned source and reuses the dated upstream Rust toolchain with `PREFIX_USE_UPSTREAM_RUST_COMPILER=1`. The no-GUI variant is `make qemu gpu=no`. Final image assembly uses FUSE outside the Podman container, so host FUSE support must be validated.

References: [Redox Podman build](https://github.com/redox-os/book/blob/master/src/podman-build.md), [Redox native build support matrix](https://github.com/redox-os/book/blob/master/src/building-redox.md), [Redox troubleshooting and debug methods](https://github.com/redox-os/book/blob/master/src/troubleshooting.md).

The pinned build's third-party GNU config workaround replaces the inaccessible GitLab raw endpoint with a commit-pinned GitHub mirror. The successful build proceeded through source package compilation and final image assembly without the earlier GitLab 403.

## Golden-path sequence

1. **Prepare** — establish a clean, documented development environment with pinned or otherwise explicitly recorded tool versions and dependencies.
2. **Obtain/build** — acquire or build a Redox OS x86-64 image from a declared, traceable source and record its provenance.
3. **Launch** — start the image using a documented QEMU machine configuration.
4. **Reach userspace** — demonstrate that Redox has completed boot sufficiently to provide a usable operating environment.
5. **Operate** — interact with the guest through a documented console or terminal; execute guest commands and inspect the resulting output.
6. **Exercise basic system function** — demonstrate at minimum command execution, filesystem access, and a guest-side write/read operation.
7. **Restart persistence** — write a file to the guest filesystem, sync it, restart QEMU using the same disk image, and read the file back.
8. **Record evidence** — preserve the exact source revision, image identity or checksum, tool versions, QEMU command/configuration, serial/console output, exit status and known limitations.

The automated follow-on workflow `Redox Boot Verification` downloads the image from the successful build run, boots it headlessly, logs in through the serial console, runs ordinary guest commands, writes and reads a marker file, syncs the filesystem, restarts QEMU, and verifies that the file remains. It is a separate workflow so the expensive source build is not repeated. It runs automatically after future successful main-branch builds and can be manually dispatched against an existing build run ID; the current successful image is run #49675683886. A successful workflow run, not merely a successful build, is required to claim the boot gate. The verifier writes `run.env` before boot and refreshes it after each stage, including on failure; it records the image checksum, QEMU version/command, per-boot status and duration, failure reason, and final result. A failed guest attempt therefore leaves machine-readable evidence alongside the serial transcripts rather than disappearing without a structured result.  prompt while tolerating ANSI colour sequences.

SFTP may be used as an auxiliary development or file-transfer path if it is supported by the selected Redox image. It is not a prerequisite for declaring the operating-system golden path successful, and it is not Ọ̀run's permanent control protocol.

## Definition of done

The golden path is complete only when all of the following are demonstrated from a clean, documented setup:

- The declared Redox x86-64 image is reproducibly obtained or built.
- QEMU launches the guest using documented configuration.
- The guest reaches a functioning Redox userspace, rather than stopping at firmware, bootloader, kernel-start or early-init output.
- A human or automated operator can access a guest console/terminal.
- At least one ordinary guest command executes and returns an observable result.
- Basic filesystem operation is demonstrated; a file can be written and read back inside the guest.
- A file written to the guest filesystem survives a QEMU restart using the same disk image.
- The evidence bundle identifies the exact inputs and records failures without misclassifying a still-running step as a completed failure.
- A second person can follow the instructions on a clean supported environment without relying on undocumented local state.

A graphical desktop is not required for this first gate. A headless or terminal-first guest is sufficient, provided userspace and ordinary command execution are demonstrated.
