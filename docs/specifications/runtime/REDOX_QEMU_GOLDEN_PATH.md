# Redox OS on QEMU: first golden path

## Status

**Passed independent CI acceptance.** Build Redox #50477156823 produced the provenance-checked image; Redox Boot Verification #50483152360 independently reached userspace, executed commands, wrote/read a filesystem marker, shut down QEMU, restarted the same disk image and read the marker back. The first successful x86-64 desktop image was produced by Build Redox run [#5](https://github.com/zharia/orun/actions/runs/49675683886), from Ọ̀run commit `2a175e4e9e1158906590c59c9c3c8c2a4b914fa6`. The operator subsequently confirmed that Redox boots locally, a file created in one session remains visible after a shutdown and restart, and the persistent guest disk is being reused. This is valid local acceptance evidence, but is not yet a portable evidence bundle or an independently reproduced CI result.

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

The automated follow-on workflow `Redox Boot Verification` downloads the image from a successful build run, boots it headlessly, logs in through the serial console, runs ordinary guest commands, writes and reads a marker file, syncs the filesystem, restarts QEMU, and verifies that the file remains. It is separate so the expensive source build is not repeated. The verifier invokes QEMU directly rather than re-entering the upstream `make qemu` dependency graph, checks that the image belongs to the pinned checkout, validates the build-evidence kernel revision against the local kernel pin, verifies the downloaded image digest against the build evidence, recognises both the root-style `user: <path>#` prompt and the actual non-root `user:~# Redox OS on QEMU: first golden path

## Status

**Passed independent CI acceptance.** Build Redox #50477156823 produced the provenance-checked image; Redox Boot Verification #50483152360 independently reached userspace, executed commands, wrote/read a filesystem marker, shut down QEMU, restarted the same disk image and read the marker back. The first successful x86-64 desktop image was produced by Build Redox run [#5](https://github.com/zharia/orun/actions/runs/49675683886), from Ọ̀run commit `2a175e4e9e1158906590c59c9c3c8c2a4b914fa6`. The operator subsequently confirmed that Redox boots locally, a file created in one session remains visible after a shutdown and restart, and the persistent guest disk is being reused. This is valid local acceptance evidence, but is not yet a portable evidence bundle or an independently reproduced CI result.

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

The automated follow-on workflow `Redox Boot Verification` downloads the image from a successful build run, boots it headlessly, logs in through the serial console, runs ordinary guest commands, writes and reads a marker file, syncs the filesystem, restarts QEMU, and verifies that the file remains. It is separate so the expensive source build is not repeated. The verifier invokes QEMU directly rather than re-entering the upstream `make qemu` dependency graph, checks that the image belongs to the pinned checkout, validates the build-evidence kernel revision against the local kernel pin, verifies the downloaded image digest against the build evidence,  prompt, and writes machine-readable evidence before and after each stage, including failures. The first independent CI attempt, [run #50341783847](https://github.com/zharia/orun/actions/runs/50341783847), reached the Redox UEFI bootloader but timed out because the bootloader was waiting at its interactive display-mode selector; the guest kernel and login prompt were never reached. The evidence artifact records the menu and timeout. The verifier now detects that menu, selects the default resolution with Enter, and then waits for the login prompt. A consolidated rerun is required; no automated boot success is claimed yet.

SFTP may be used as an auxiliary development or file-transfer path if it is supported by the selected Redox image. It is not a prerequisite for declaring the operating-system golden path successful, and it is not Ọ̀run's permanent control protocol.

## Definition of done

The golden path is complete only when all of the following are demonstrated from a clean, documented setup:

- The declared Redox x86-64 image is reproducibly obtained or built.
- QEMU launches the guest using documented configuration.
- The guest reaches a functioning Redox userspace, rather than stopping at firmware, bootloader, kernel-start or early-init output.
- A human or automated operator can access a guest console/terminal.
- At least one ordinary guest command executes and returns an observable result.
- Basic filesystem operation is demonstrated; a file can be written and read back inside the guest.
- A file written to the guest filesystem survives a QEMU restart using the same disk image. **Locally demonstrated; automated independent reproduction remains pending.**
- The evidence bundle identifies the exact inputs and records failures without misclassifying a still-running step as a completed failure.
- A second person can follow the instructions on a clean supported environment without relying on undocumented local state.

A graphical desktop is not required for this first gate. A headless or terminal-first guest is sufficient, provided userspace and ordinary command execution are demonstrated.



## Automated boot verification update — 2026-12-18

The first independent boot-verification run [#50341783847](https://github.com/zharia/orun/actions/runs/50341783847) reached the Redox UEFI bootloader but timed out at its interactive display-mode selector. The guest kernel and login prompt were not reached. The verifier has been corrected to detect the bootloader menu, select its default resolution, and report the actual failing stage. This is a harness correction, not evidence of a successful boot.

The WS-10 guest run also revealed that the previously published image was built with an older kernel ABI. The current image build [#50344650215](https://github.com/zharia/orun/actions/runs/50344650215) encountered a cache miss and is rebuilding the container/toolchain from a cold cache. Its already-running build step reached the original 30-minute limit without producing an image. The base container export succeeded, but cache save failed because sccache files were changing during archive creation. Follow-up build [#50349038770](https://github.com/zharia/orun/actions/runs/50349038770) found no compatible cache and is rebuilding cold under the 210-minute timeout. Future cache snapshots exclude sccache. The build script records the exact kernel revision in build evidence. The boot workflow is configured to run after a successful Redox image build; the independent boot/persistence gate remains open until it reaches userspace, executes commands and demonstrates restart persistence.

## Boot image selection correction — 2026-12-18

A subsequent boot attempt [#50352677228](https://github.com/zharia/orun/actions/runs/50352677228) failed before QEMU because the resolver selected historical image build [#49675683886](https://github.com/zharia/orun/actions/runs/49675683886) based on source configuration alone. The image's historical evidence did not contain `kernel_source_revision`; the later provenance check correctly rejected it. No guest boot was attempted.

The boot workflow now filters candidates by the exact source configuration, pinned kernel revision, successful build status and presence of unexpired image and evidence artifacts before downloading the disk image. Basic and Integration Testing guard the resolver. The corrected image build [#50349038770](https://github.com/zharia/orun/actions/runs/50349038770) is still running; automated boot/userspace/persistence acceptance remains pending.

## Current execution update — 2026-12-19

The extended image build [#50349038770](https://github.com/zharia/orun/actions/runs/50349038770) completed its 210-minute job without producing an image. This was a real source-build failure, not a timeout: the upstream `installer-gui` Cargo manifest is nested under the separately built `installer` package. The existing host-tools patch makes the parent installer an explicit Cargo workspace root, while the GUI package is deliberately excluded from that parent package. Cargo consequently refused to build `gui/Cargo.toml` because it detected the parent workspace but the GUI package was not a member. The ordinary installer package itself compiled successfully.

The correction extends `0003-fstools-cargo-workspace-boundary.patch` to give `installer/source/gui/Cargo.toml` its own explicit `[workspace]` boundary, matching the existing treatment of the installer and RedoxFS packages. Patch validation and Basic CI now guard this exact path. The build workflow's cache invalidation has also been narrowed: a change to Ọ̀run's Redox target configuration discards compiled outputs, while local recipe/kernel patches retain the large compatible build tree and rely on Cookbook's dependency fingerprints to rebuild affected packages. This preserves the reusable cache produced by #50349038770 instead of needlessly repeating the multi-hour toolchain build.

The run successfully exported the OCI base container and saved its run-scoped cache (the cache archive completed at 100%; the earlier sccache archive failure belongs to #50344650215, not this run). It uploaded build diagnostics but no disk-image artifact. Both automatic post-build workflows were therefore correctly skipped because the build conclusion was failure; no QEMU boot or guest SFTP acceptance occurred. The next image build must pass before either acceptance gate can execute.

### Cached host-tool invalidation — 2026-12-19

A restored Redox build cache can contain an existing `build/fstools` directory. Merely patching `mk/fstools.mk` does not force GNU Make to rerun that directory target, because the makefile is not itself a prerequisite of the target. `prepare.sh` now compares the SHA-256 of the workspace-boundary patch with a build-cache marker and removes only `build/fstools` when the marker is absent or stale; the host Cargo target cache (`build/fstools-target`), compiler/toolchain, OCI image and other Redox build outputs remain reusable. `build.sh` records the patch hash in build evidence and writes the marker only after a successful complete image build. This ensures the new GUI `[workspace]` declaration is actually applied on the resumed build and prevents an unsuccessful build from falsely certifying the cache.


## Current execution status — 2026-12-19 00:47 UTC

The historical run IDs above document diagnosis and prior attempts; the current live state is maintained in [docs/EXECUTION_STATUS.md](../../EXECUTION_STATUS.md). Build Redox [#50415412713](https://github.com/zharia/orun/actions/runs/50415412713) is active after a cold-cache miss. The installer-GUI workspace boundary is corrected. The prior cache archive was 11.8 GB, above GitHub's default 10 GB repository allowance; the compact cache policy excludes the base OCI archive, final disk image, host Cargo registries and sccache, and makes Build Redox the sole cache writer. Consolidated pinned-container/provenance build [#50423253019](https://github.com/zharia/orun/actions/runs/50423253019) is pending. Basic [#50423286778](https://github.com/zharia/orun/actions/runs/50423286778), Integration [#50423286815](https://github.com/zharia/orun/actions/runs/50423286815) and Engineering [#50422946080](https://github.com/zharia/orun/actions/runs/50422946080) passed. The QEMU boot/persistence and full SFTP guest gates remain open until a provenance-verified image exists.


## Independent CI acceptance — 2026-12-19

Build Redox [#50477156823](https://github.com/zharia/orun/actions/runs/50477156823) produced the pinned x86_64 desktop image. Its SHA-256 is `701dfc4e53060287d5362902577bb581e6349c2ba3c5d9dad54e40ee741da374`, its size is 681,574,400 bytes, and its kernel source revision is `24b4775f12f23b2fe3b86c31085fa1cc8edec52a`.

The first independent boot attempts reached the login shell but failed because the verifier accepted only a `#` prompt while the standard non-root Redox user shell presents `$`. The console evidence showed the guest had already logged in successfully. The verifier now accepts both prompt forms. Boot Verification [#50483152360](https://github.com/zharia/orun/actions/runs/50483152360) then passed both boots: login, `pwd`, `ls /`, marker write/read, sync, clean QEMU shutdown, restart using the same disk image and marker read-back. Machine-readable evidence records first boot 11.811 seconds, second boot 8.244 seconds, and `persistence_across_qemu_restart=passed`.

The rerun used the already published image artifact; it did not invoke Redox source compilation or the image-build workflow. The one-file sentinel `tests/redox/boot-verification-trigger` is the explicit mechanism for repeating this QEMU acceptance without rebuilding Redox.
