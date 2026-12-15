# Development environment

Ọ̀run uses Nix flakes to make common development tools explicit and reproducible.

Enter the shell with:

    nix develop

Inspect tool availability:

    nix develop --command bash -lc 'rustc --version; cargo --version; qemu-system-x86_64 --version'

The initial shell provides common Rust tooling, QEMU, Git, GitHub CLI and build utilities. It is not yet a complete or verified Redox build environment.

Generate and commit flake.lock using nix flake lock or nix develop on a Nix installation with flake support. Review lock-file changes deliberately. CI should use the committed lock file rather than silently floating dependencies.

Exact Redox image build, boot arguments, disk layout and QEMU invocation remain to be validated and documented. QEMU being present in the shell does not mean guest build integration is complete.
