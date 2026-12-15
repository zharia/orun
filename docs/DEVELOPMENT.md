# Development environment

## Redox build environment

Ọ̀run's first Redox build should follow the upstream Redox **rootless Podman build** unless validation establishes a concrete reason not to.

Redox's official build guide recommends Podman because it reduces build-environment variation. Its native-build guide explicitly marks Nix as experimental and warns that native builds are not guaranteed to succeed. Do not treat the current Ọ̀run Nix flake as a validated Redox build environment.

- [Redox: Building Redox with Podman](https://github.com/redox-os/book/blob/master/src/podman-build.md)
- [Redox: Native Build and support matrix](https://github.com/redox-os/book/blob/master/src/building-redox.md)
- [Redox: Troubleshooting and debug methods](https://github.com/redox-os/book/blob/master/src/troubleshooting.md)

The upstream Podman workflow, at the time this document was reviewed, is:

1. Install and configure rootless Podman on the host.
2. Obtain the official Redox build-system repository and inspect its bootstrap script before execution.
3. Use the upstream Podman bootstrap workflow to prepare the build environment.
4. Configure the build (upstream recommends starting with `REPO_BINARY=1`).
5. Build the system with `make all`.
6. Launch the resulting x86-64 desktop image with `make qemu`; `make qemu gpu=no` is the documented no-GUI variant.
7. Capture boot output and demonstrate actual guest operation.

The usual upstream output is `build/x86_64/desktop/harddrive.img`. The final image assembly uses FUSE outside the Podman container, so host FUSE support and permissions remain relevant.

These are upstream instructions, not yet a verified Ọ̀run procedure. Before calling the golden path reproducible, Ọ̀run must pin the Redox build-system revision, record submodule and recipe provenance, record the container image/toolchain inputs, validate host requirements, and demonstrate the exact build and run sequence. Avoid an unreviewed moving `master` checkout or automatic `make pull` in a supposedly reproducible run.

## Nix development shell

Ọ̀run retains a Nix flake as an optional common development-tool environment.

Enter the shell with:

    nix develop

Inspect available tools with:

    nix develop --command bash -lc 'rustc --version; cargo --version; qemu-system-x86_64 --version'

The shell currently provides common Rust tooling, QEMU, Git, GitHub CLI and build utilities. It is a convenience shell, not the Redox build container, and has not been validated as a complete Redox build environment. Podman remains a host-managed dependency unless and until a supported integration is deliberately added.

Generate and commit `flake.lock` only after reviewing the chosen Nixpkgs revision and the resulting lock data. CI should use the committed lock file rather than silently floating dependencies.

## Validation status

- Nix shell: scaffold exists; not yet validated in this project.
- Redox Podman build: upstream-recommended route; not yet executed by Ọ̀run.
- Redox image and QEMU invocation: not yet validated by Ọ̀run.
- Running guest and operational evidence: not yet demonstrated.

Do not infer a successful guest boot from the presence of QEMU, Podman, a build image or a development shell.
