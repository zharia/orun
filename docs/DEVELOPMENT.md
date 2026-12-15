# Development environment

## Redox build environment

Ọ̀run uses the upstream Redox **rootless Podman build** as its initial build path. Redox recommends Podman to reduce build-environment variation; its native-build guide marks Nix experimental. The Ọ̀run Nix flake is optional development tooling, not the Redox build substrate.

- [Redox: Building Redox with Podman](https://github.com/redox-os/book/blob/master/src/podman-build.md)
- [Redox: Native Build and support matrix](https://github.com/redox-os/book/blob/master/src/building-redox.md)
- [Redox: Configuration settings](https://github.com/redox-os/book/blob/master/src/configuration-settings.md)
- [Redox: Troubleshooting and debug methods](https://github.com/redox-os/book/blob/master/src/troubleshooting.md)

### Pinned source

The checked-in `config/redox.env` records:
- Official Redox OS GitHub mirror: `https://github.com/redox-os/redox.git`
- Build-system commit: `099f7e44f8a2c97f491c6de1acb9621e9c9db035`
- Target: `x86_64`, `desktop`
- Binary package repository: enabled for the initial faster build.

This is a pinned snapshot of the official Redox OS mirror, not a claim that every transitive package, container layer or remote binary package is hermetic. The Redox build recipes and container definition at that revision remain the authority for the build. The commit is unsigned in the GitHub mirror; the SHA pins content but does not itself authenticate the publisher. Review and update the pin deliberately, never by silently following a moving branch.

### Host prerequisites

On a supported Linux host:
- rootless Podman, with `podman info` reporting `Rootless: true`;
- `fuse-overlayfs` and `slirp4netns` for the upstream rootless Podman setup;
- host Rust compiler and Cargo, plus `pkg-config`;
- FUSE 3 development files visible as `pkg-config --exists fuse3`, `/dev/fuse`, and `fusermount3` or `fusermount` for image assembly;
- Git and GNU Make;
- QEMU `qemu-system-x86_64` for running the guest.

The scripts do not install system packages or invoke the upstream bootstrap script. This avoids silently changing the host or running a moving bootstrap script. Install and configure these prerequisites through the host distribution's package manager.

### Prepare, build and run

From the Ọ̀run repository root:

```sh
bash scripts/redox/prepare.sh
bash scripts/redox/build.sh
bash scripts/redox/preflight.sh
bash scripts/redox/run.sh
```

- `prepare.sh` checks rootless Podman and host FUSE, fetches the pinned source, checks out the exact commit, and creates a minimal Redox `.config` only when one does not already exist.
- `build.sh` invokes upstream `make all` with explicit x86-64 desktop and Podman settings. It records the build log, image checksum, source revision and tool versions beneath `.orun/evidence/`.
- `preflight.sh` verifies the pinned checkout, rootless Podman, FUSE, QEMU and image artifact.
- `run.sh` launches the image headlessly with a serial console attached to the terminal, records the interactive transcript (including typed guest commands) and stores the QEMU command, image checksum and exit status; use Ctrl-C to stop QEMU.

The Redox build can take a substantial time and consume significant disk space. The scripts preserve the existing checkout and user `.config`; they do not run `make pull`, `make clean`, `make distclean`, or overwrite an existing configuration. The initial build uses `REPO_BINARY=1`, so recipe packages may be obtained from Redox's binary package repository; this is a pragmatic bootstrap choice, not a source-only reproducible build.

The upstream build system uses host FUSE when assembling the final disk image. If host FUSE is unavailable, preparation fails early rather than claiming the image build can proceed.

### Evidence and current status

A successful build produces `build/x86_64/desktop/harddrive.img` inside the pinned Redox checkout under `.cache/redox/`. Build and run evidence are written to `.orun/evidence/<UTC timestamp>/`. A build record contains `build.log`, `image.sha256` and `run.env`; a QEMU session contains `console.log` and `run.env`.

Hosted CI validates shell syntax and the automation contract only. It does not run the long Redox build or interactive QEMU session. A successful build is not a successful boot; M1 remains incomplete until Redox reaches functioning userspace, a usable console is demonstrated, ordinary guest commands execute and basic filesystem operation is evidenced.

## Nix development shell

Ọ̀run retains a Nix flake as an optional common development-tool environment.

Enter the shell with:

    nix develop

The shell currently provides common Rust tooling, QEMU, Git, GitHub CLI and build utilities. Podman remains a host-managed dependency.

Generate and commit `flake.lock` only after reviewing the chosen Nixpkgs revision and the resulting lock data. CI should use the committed lock file rather than silently floating dependencies.
