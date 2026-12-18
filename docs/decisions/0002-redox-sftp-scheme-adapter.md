# ADR-0002: Native Redox scheme adapter for SFTP

- Status: Accepted; libssh2 transport implemented; Redox daemon package built and installed in an unmodified guest; host OpenSSH validation passed; final live guest filesystem acceptance pending
- Date: 2026-12-16
- Workstream: WS-10

## Context

The SFTP client must expose remote files through Redox's own userspace filesystem mechanism. Linux FUSE and a conventional POSIX mount syscall are not the correct abstraction.

The RedoxFS reference implementation at commit `581378a4d6f4e2750478c1d010a65cdaca24cf03` implements a userspace filesystem with `redox-scheme::scheme::SchemeSync`. It creates a `Socket`, implements filesystem operations, and calls `register_sync_scheme` to register the named scheme into the current namespace. Its Cargo.lock resolves `redox-scheme 0.12.0`, `redox_syscall 0.9.5`, and `libredox 0.1.25`.

The current upstream Redox kernel source uses the scheme-v2 request/completion ABI. The RedoxFS implementation is a concrete reference for adapting filesystem operations to that ABI.

The base image build evidence records the resolved kernel dependency as `redox_syscall 0.9.4` from kernel commit `260f55f076d2fe62c03ec30c1378ca7546336c73`. The WS-10 Redox patch set pins `recipes/core/kernel/recipe.toml` to that exact commit, making subsequent source builds reproducible for the kernel component.

## Decision

1. Implement SFTP as a userspace scheme named `sftp`, accessible at `/scheme/sftp/<profile>/<remote-path>`.
2. Use the upstream `redox-scheme` provider interface (`SchemeSync` initially) rather than implementing raw kernel scheme-v2 packet handling directly.
3. Keep one scheme daemon and dispatch the first path component to a configured remote profile. Each profile owns its SSH connection/session pool and remote-root policy.
4. Use libssh2 through the Rust `ssh2` bindings as the SSH2/SFTP client. Prefer the existing Redox Cookbook `libssh2` package (currently pinned there to 1.10.0 and built against `openssl3`) over compiling a second vendored copy. Use the blocking API behind the existing synchronous `RemoteFileSystem` boundary; do not introduce Tokio or an async SSH runtime into the transport. The Rust binding must be configured to link the target's packaged libssh2 rather than silently building its own vendored copy.
5. Verify the server using an explicitly pinned OpenSSH public-key line. Unknown keys and certificates are rejected; no trust-on-first-use fallback is permitted.
6. Use password authentication from a runtime secret file owned by the daemon user and mode 0600 or stricter. Do not place passwords in TOML, process arguments or environment variables.
7. Keep the SFTP backend behind the transport-independent `RemoteFileSystem` contract.
8. Do not provide an SFTP server, inbound listener, or local filesystem export.

## Evidence

- RedoxFS reference implementation: [scheme adapter](https://github.com/redox-os/redoxfs/blob/581378a4d6f4e2750478c1d010a65cdaca24cf03/src/mount/redox/scheme.rs) and [registration/lifecycle](https://github.com/redox-os/redoxfs/blob/581378a4d6f4e2750478c1d010a65cdaca24cf03/src/mount/redox/mod.rs).
- RedoxFS Cargo.lock resolves `redox-scheme 0.12.0`, `redox_syscall 0.9.5`, and `libredox 0.1.25`.
- The base image build evidence (`redox-build-evidence-49675683886`) resolves the kernel dependency to `260f55f076d2fe62c03ec30c1378ca7546336c73` (`redox_syscall 0.9.4`); patch `0004-pin-kernel-source.patch` pins that exact revision in the cookbook recipe.
- The Redox Cookbook has a native `libssh2` package recipe at `recipes/libs/libssh2/recipe.toml`, pinned to libssh2 1.10.0 and depending on `openssl3`. This gives the daemon a system-provided SSH client library and avoids a second vendored copy.
- The Rust `ssh2` crate provides the blocking SSH2/SFTP API required by the existing synchronous backend contract. Its `libssh2-sys` dependency must be directed to the packaged library with `LIBSSH2_SYS_USE_PKG_CONFIG=1`; the default vendored build must not be allowed to silently select a separate OpenSSL/libssh2 stack.

## Consequences

- Scheme registration is namespace-based. The deliverable is a named scheme, not a Linux-style mount syscall or FUSE mount.
- The adapter is testable independently of SSH through a fake `RemoteFileSystem` backend.
- The selected synchronous adapter performs bounded network requests serially. A slow peer can stall other SFTP scheme operations while a request is in progress; this is an explicit initial limitation.
- The libssh2 backend is intended to use one authenticated SSH/SFTP session per profile. Private-key authentication, connection pooling and automatic reconnect are not part of the initial migration.
- Remote fsync is attempted through libssh2's SFTP fsync operation; unsupported servers return an unsupported error.
- Canonical remote-root checks are implemented, but SFTP path resolution followed by a separate mutation cannot eliminate server-side symlink/rename races. The remote account should be chrooted to the configured profile root.
- The exact kernel commit used by the verified base image is recorded and pinned by patch `0004-pin-kernel-source.patch`. The scheme provider uses `redox-scheme 0.12.0` and user-space `redox_syscall 0.9.5`; target compilation and live guest runtime testing remain necessary for end-to-end compatibility.
- SFTP remains optional and does not affect the ordinary Redox boot golden path.

## Validation status and remaining acceptance gates

Completed:
- Implemented and host-tested the native SchemeSync adapter against pinned `redox-scheme 0.12.0` / `redox_syscall 0.9.5`.
- The previous Russh SFTP backend passed host OpenSSH tests for file/directory operations, root confinement, wrong-host-key rejection and invalid-password rejection. This is historical evidence only; it does not validate libssh2.
- Implemented the blocking libssh2 backend behind `RemoteFileSystem`, with exact OpenSSH host-key blob pinning and password authentication.
- Ported the live OpenSSH filesystem contract tests to the libssh2 backend.
- Updated the Redox package recipe to link the Cookbook's system libssh2 and OpenSSL 3 packages, explicitly disabling vendored fallbacks.
- Recorded and pinned the exact kernel source commit from the base image build evidence.
- Added a guest image package and a QEMU integration harness.

Outstanding:
- Complete one consolidated live guest filesystem acceptance after the current host CI batch is green.
- Inspect the final guest evidence bundle, including post-operation daemon diagnostics, and close WS-10 only if every filesystem assertion passes.

Guest run [#50317077183](https://github.com/zharia/orun/actions/runs/50317077183) has already demonstrated package installation, wrong-host-key rejection, password authentication, SFTP initialisation, scheme registration, directory listing, outside-root symlink rejection, dangling-link handling and remote reads. Its first guest file creation failed because Redox/Ion packs mode `0644` into the low twelve bits of `openat` flags (`0x70201a4`); the scheme omitted those bits from its accepted mask and returned `EOPNOTSUPP` before backend OPEN/WRITE. The adapter, core options and libssh2 backend now preserve file and directory creation modes, with host regression coverage. The guest verifier captures the final daemon log and fails promptly when Ion returns to its prompt without the completion marker. Host CI must pass on the resulting source before one deliberate guest acceptance run. Historical Russh findings do not describe the production libssh2 implementation.
