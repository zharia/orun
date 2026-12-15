# Redox OS on QEMU: first golden path

## Status

**Target specification — not yet demonstrated.** This document defines the first executable proof for Ọ̀run. It does not claim that the build, boot or operation has already succeeded.

## Objective

Produce a reproducible, usable Redox OS instance running under QEMU on the initial x86-64 development platform.

The golden path is the running operating system. It is not the Nix shell, a successful compilation, a generated disk image, a QEMU process that remains open, a bootloader display, or a kernel that has only begun initialisation.

The first proof is deliberately narrower than the complete Ọ̀run proposition. Machine identity, durable state ownership, recovery and migration are subsequent capabilities built on top of a working guest.

## Build-environment decision

Use the upstream Redox rootless Podman build as the initial candidate path. Redox's official documentation recommends Podman to reduce build-environment variation; its native-build support matrix classifies Nix as experimental and warns that native builds are not guaranteed to succeed. Ọ̀run's Nix flake is therefore an optional development shell, not the assumed Redox build substrate.

The upstream documented sequence is to prepare the Podman environment, configure the Redox build, run `make all`, and launch the resulting `build/x86_64/desktop/harddrive.img` with `make qemu`. Ọ̀run initially tried `REPO_BINARY=1`, but hosted CI received a Cloudflare challenge instead of the binary repository signing-key TOML. Ọ̀run now sets `REPO_BINARY=0`, causing Cookbook packages to be built from source recipes and avoiding that binary repository. Ọ̀run sets `PREFIX_BINARY=0` because the hosted runner received HTTP 403 from Redox's prebuilt compiler-prefix endpoint; it builds GCC/binutils/LLVM from the pinned source and reuses the dated upstream Rust toolchain with `PREFIX_USE_UPSTREAM_RUST_COMPILER=1`. The no-GUI variant is `make qemu gpu=no`. Final image assembly uses FUSE outside the Podman container, so host FUSE support must be validated.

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

## Ọ̀run automation status

The repository now contains a pinned-source build path with incremental hosted-runner caching:
- `config/redox.env` records the official Redox OS mirror and exact build-system revision `099f7e44f8a2c97f491c6de1acb9621e9c9db035`.
- `scripts/redox/prepare.sh` checks rootless Podman and host FUSE, obtains that exact revision, applies the repository-owned reversible GNU `config.sub` mirror patch, and creates a minimal build configuration without running the upstream bootstrap script.
- `scripts/redox/build.sh` invokes `make all` and records logs, image checksum and basic provenance beneath `.orun/evidence/`. When the cached `redox-base` OCI image is restored, it runs `make container_touch` first so upstream `build/container.tag` does not remove and rebuild the restored container.
- `scripts/redox/preflight.sh` validates host prerequisites, checkout identity and image presence.
- `scripts/redox/run.sh` launches the guest headlessly with a serial console attached to the operator's terminal.
- `scripts/ci/basic.sh` and `scripts/ci/integration.sh --ci` validate the automation contract in hosted CI. Hosted CI deliberately does not perform the long build or interactive guest boot.

The first Build Redox run failed because the upstream `clang-install.tar.gz` download from `static.redox-os.org/toolchain/` returned HTTP 403. The source-built prefix fallback passed that stage on the next run. That run then failed while synchronising binary repository keys: `static.redox-os.org/pkg/id_ed25519.pub.toml` returned a Cloudflare challenge HTML page, which Cookbook attempted to parse as TOML. The build now disables binary packages (`REPO_BINARY=0`) and uses source recipes. The source-only package path was exercised by hosted CI. It progressed through the compiler prefix and into the gettext recipe, then failed because upstream `GNU_CONFIG_GET` fetched `config.sub` from `gitlab.redox-os.org` and received HTTP 403. Ọ̀run now applies a reversible patch to the pinned build-system checkout so this helper fetches `config.sub` from an immutable GitHub mirror commit. The selected Redox build-system commit remains pinned; the patch is applied only after verifying that commit and removed before validating a cached checkout on the next run. The latest compatibility-patched build has not yet been rerun in CI. The cache implementation and container-reuse path have passed Basic Testing, but actual cache restoration, image reuse and a successful Redox image build remain unverified until the manual Build Redox workflow runs. The Redox source revision is pinned, but this is not yet a hermetic build: the upstream container base uses the mutable `debian:trixie` tag and binary cookbook packages are disabled because the hosted runner cannot retrieve the repository signing-key metadata through Cloudflare. The GitHub mirror commit is unsigned. These limitations must be resolved or explicitly accepted before describing the build as fully reproducible.

## Current implementation status

**No successful golden-path run is claimed.** The automation is committed, but rootless Podman/FUSE host validation, the actual image build, QEMU boot, functioning userspace, command execution, filesystem read/write and the complete evidence bundle remain outstanding. M1 remains open.
