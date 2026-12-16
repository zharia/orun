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
- Binary cookbook package repository: disabled (`REPO_BINARY=0`) because the hosted runner receives a Cloudflare challenge instead of the repository's signing-key TOML. Cookbook packages are built from their source recipes; this avoids the binary repository endpoint.
- Redox prebuilt compiler prefix: disabled (`PREFIX_BINARY=0`) because the hosted runner received HTTP 403 from `static.redox-os.org/toolchain/`. GCC/binutils/LLVM are therefore built from the pinned source tree; the upstream dated Rust compiler is downloaded (`PREFIX_USE_UPSTREAM_RUST_COMPILER=1`).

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
# After a successful build, verify console operation and persistence:
bash scripts/redox/verify-boot.sh
```

- `prepare.sh` checks rootless Podman and host FUSE, fetches the pinned source, checks out the exact commit, and creates a minimal Redox `.config` only when one does not already exist.
- `build.sh` invokes upstream `make all` with explicit x86-64 desktop and Podman settings. It builds the compiler prefix from the pinned source rather than relying on the inaccessible Redox toolchain download endpoint. It also builds cookbook packages from source (`REPO_BINARY=0`) to avoid the Cloudflare-protected binary package repository, which returned an HTML challenge instead of its signing-key TOML. It records the build log, image checksum, source revision and tool versions beneath `.orun/evidence/`.
- `preflight.sh` verifies the pinned checkout, rootless Podman, FUSE, QEMU and image artifact.
- `run.sh` launches the image headlessly with a serial console attached to the terminal, records the interactive transcript (including typed guest commands) and stores the QEMU command, image checksum and exit status; use Ctrl-C to stop QEMU.

### Download and run the latest Redox image locally

For a local CachyOS/Arch Linux x86-64 QEMU node, install `github-cli`, `jq`, `git`, `make`, `qemu-desktop` and `edk2-ovmf`, authenticate `gh`, then run:

```sh
bash scripts/redox/boot-latest.sh --download-only
bash scripts/redox/boot-latest.sh
# Explicitly archive the existing guest disk and install a newer build:
bash scripts/redox/boot-latest.sh --update-image
```

The launcher retrieves the latest successful `main`-branch image artifact, checks its build configuration and SHA-256 evidence, checks out the matching pinned Redox QEMU definitions, and boots with 2048 MiB RAM, four virtual CPUs, UEFI, standard VGA and E1000 user-mode NAT networking. The disk persists at `.cache/redox-runtime/build/x86_64/desktop/harddrive.img`; no host directories are shared. See `docs/specifications/runtime/LOCAL_REDOX_QEMU_NODE.md` for the full procedure and limitations.

### GitHub Actions Redox build

The dedicated **Build Redox** workflow is available under GitHub Actions → Build Redox → Run workflow. It is deliberately manual because compiling Redox is resource-intensive and must not run on every commit.

The workflow:
- uses an Ubuntu 24.04 hosted runner;
- installs rootless Podman, host Rust/Cargo, FUSE and the required build utilities;
- runs the same pinned `scripts/redox/build.sh` entrypoint used locally;
- uploads the timestamped build evidence even when the build fails;
- uploads `harddrive.img` as a separate, short-retention artifact when the `upload_image` input is enabled.

The image artifact can be downloaded from the completed workflow run and used for subsequent local QEMU testing.

### Incremental GitHub Actions build cache

The manual Build Redox workflow restores a compatible cache before preparing the pinned checkout. It caches the complete Redox checkout (including intermediate compiler, package and image build outputs), Cargo registry and Git downloads, and an OCI archive of the reusable `redox-base` Podman image. The cache key is scoped to the runner OS and hashes the checked-in Redox configuration, Redox build scripts and workflow; each workflow attempt writes a fresh key, while restore-prefix matching reuses the newest compatible earlier cache. This deliberately permits a failed build to preserve completed intermediate work for its next attempt.

The container image archive is loaded into rootless Podman before the build and exported again even when the build fails, provided the image exists. When that image is restored, `build.sh` invokes upstream `make container_touch` before `make all`; this validates the restored image and creates the expected container marker, preventing upstream `build/container.tag` from deleting and rebuilding the image. The workflow summary records the matched GitHub cache key (or a cold-cache miss) and whether the Redox base container image was reused. Cache restoration is an optimisation only: the pinned source checkout is still validated by `prepare.sh`, and upstream Make dependencies decide which build steps need rebuilding. A configuration change naturally selects a new cache family. GitHub Actions cache storage is quota/eviction managed, so a cache miss remains a supported cold-start path; caches are not treated as build evidence or as a substitute for the pinned source revision.
 The first hosted run failed because `static.redox-os.org/toolchain/.../clang-install.tar.gz` returned HTTP 403. The source-built prefix workaround passed that stage, but the next run failed when the binary package repository returned a Cloudflare challenge page for `pkg/id_ed25519.pub.toml`. The build now disables binary cookbook packages and builds them from source, in addition to using the source-built compiler prefix and dated upstream Rust toolchain. A subsequent source-only build reached the gettext recipe but failed when upstream `GNU_CONFIG_GET` attempted to download `config.sub` from `gitlab.redox-os.org` and received HTTP 403. Ọ̀run now applies a narrowly scoped, reversible compatibility patch to the pinned Redox build source: it retrieves `config.sub` from a pinned GitHub mirror commit instead. The patch is removed before each checkout validation and reapplied after the exact Redox revision is checked out. This changes neither the selected Redox commit nor the guest source packages. This increases build time and disk use; hosted-runner capacity, FUSE availability and build duration may still constrain execution; a failed hosted build is diagnostic evidence, not proof that the pinned Redox source is intrinsically unbuildable. The separate **Redox Boot Verification** workflow downloads the image from a successful build run and performs a headless QEMU login, ordinary guest commands, filesystem write/read, sync, QEMU restart and persistence read-back. It is deliberately separate so verification does not repeat the expensive Redox source build. M1 remains incomplete until this workflow passes and its evidence is reviewed.

### Evidence and current status

A successful build produces `build/x86_64/desktop/harddrive.img` inside the pinned Redox checkout under `.cache/redox/`. Build and run evidence are written to `.orun/evidence/<UTC timestamp>/`. A build record contains `build.log`, `image.sha256` and `run.env`; a QEMU session contains `console.log` and `run.env`.

Hosted Basic Testing validates shell syntax and focused automation invariants. The Integration Testing harness validates the boot-verification scripts and provenance contract; it does not itself boot Redox. Build Redox performs the actual image build only when manually dispatched, and Redox Boot Verification tests the resulting image in a separate QEMU job. A successful image build is not a successful boot; M1 remains incomplete until the boot-verification evidence demonstrates functioning userspace, usable console access, ordinary guest commands, filesystem operation and persistence across restart.

## Nix development shell

Ọ̀run retains a Nix flake as an optional common development-tool environment.

Enter the shell with:

    nix develop

The shell currently provides common Rust tooling, QEMU, Git, GitHub CLI and build utilities. Podman remains a host-managed dependency.

Generate and commit `flake.lock` only after reviewing the chosen Nixpkgs revision and the resulting lock data. CI should use the committed lock file rather than silently floating dependencies.
