# ADR-0002: Native Redox scheme adapter for SFTP

- Status: Accepted for the client-only implementation; live guest SSH/SFTP interoperability pending
- Date: 2026-12-16
- Workstream: WS-10

## Context

The SFTP client must expose remote files through Redox's own userspace filesystem mechanism. Linux FUSE and a conventional POSIX mount syscall are not the correct abstraction.

The RedoxFS reference implementation at commit `581378a4d6f4e2750478c1d010a65cdaca24cf03` implements a userspace filesystem with `redox-scheme::scheme::SchemeSync`. It creates a `Socket`, implements filesystem operations, and calls `register_sync_scheme` to register the named scheme into the current namespace. Its Cargo.lock resolves `redox-scheme 0.12.0`, `redox_syscall 0.9.5`, and `libredox 0.1.25`.

The current upstream Redox kernel source uses the scheme-v2 request/completion ABI. The RedoxFS implementation is a concrete reference for adapting filesystem operations to that ABI.

The base image build evidence records the resolved kernel dependency as `redox_syscall 0.9.4` from kernel commit `260f55f076d2fe62c03ec30c1378ca7546336c73`. The WS-10 Redox patch set now pins `recipes/core/kernel/recipe.toml` to that exact commit, making subsequent source builds reproducible for the kernel component.

## Decision

1. Implement SFTP as a userspace scheme named `sftp`, accessible at `/scheme/sftp/<profile>/<remote-path>`.
2. Use the upstream `redox-scheme` provider interface (`SchemeSync` initially) rather than implementing raw kernel scheme-v2 packet handling directly.
3. Keep one scheme daemon and dispatch the first path component to a configured remote profile. Each profile owns its SSH connection/session pool and remote-root policy.
4. Use the pure-Rust Russh client (russh 0.66.1) with russh-sftp 4.0.0, Tokio's multi-thread runtime configured with one worker; connection and authentication orchestration is scheduled as a worker task alongside Russh's session task and the ring crypto backend. These versions are exact-pinned in the transport crate and cross-compiled for x86_64-unknown-redox.
5. Verify the server using an explicitly pinned OpenSSH public-key line. Unknown keys and certificates are rejected; no trust-on-first-use fallback is permitted.
6. Use password authentication from a runtime secret file owned by the daemon user and mode 0600 or stricter. Do not place passwords in TOML, process arguments or environment variables.
7. Keep the SFTP backend behind the transport-independent RemoteFileSystem contract.
8. Do not provide an SFTP server, inbound listener, or local filesystem export.

## Evidence

- RedoxFS reference implementation: [scheme adapter](https://github.com/redox-os/redoxfs/blob/581378a4d6f4e2750478c1d010a65cdaca24cf03/src/mount/redox/scheme.rs) and [registration/lifecycle](https://github.com/redox-os/redoxfs/blob/581378a4d6f4e2750478c1d010a65cdaca24cf03/src/mount/redox/mod.rs).
- RedoxFS Cargo.lock resolves `redox-scheme 0.12.0`, `redox_syscall 0.9.5`, and `libredox 0.1.25`.
- The base image build evidence (`redox-build-evidence-49675683886`) resolves the kernel dependency to `260f55f076d2fe62c03ec30c1378ca7546336c73` (`redox_syscall 0.9.4`); patch `0004-pin-kernel-source.patch` pins that exact revision in the cookbook recipe.
- The Redox cookbook's `russh` recipe is WIP, shallow-cloned without a commit pin, and builds both SFTP client and server examples.
- The inspected russh client example accepts every server host key (`check_server_key` returns true); the example is not a safe trust implementation. Its Tokio networking/runtime compatibility with Redox is unproven, and `russh-sftp` is a dev-dependency in the inspected manifest rather than a normal library dependency.

## Consequences

- Scheme registration is namespace-based. The deliverable is a named scheme, not a Linux-style mount syscall or FUSE mount.
- The adapter is testable independently of SSH through a fake RemoteFileSystem backend.
- The selected synchronous adapter performs bounded network requests serially. A slow peer can stall other SFTP scheme operations while a request is in progress; this is an explicit initial limitation.
- The Russh backend uses one authenticated SSH/SFTP session per profile. Private-key authentication, connection pooling and automatic reconnect are not implemented.
- Remote fsync is reported as unsupported unless the server advertises fsync@openssh.com v1.
- Canonical remote-root checks are implemented, but SFTP path resolution followed by a separate mutation cannot eliminate server-side symlink/rename races. The remote account should be chrooted to the configured profile root.
- The exact kernel commit used by the verified base image is recorded and pinned by patch `0004-pin-kernel-source.patch`. The scheme provider uses `redox-scheme 0.12.0` and user-space `redox_syscall 0.9.5`; target compilation and live guest runtime testing remain necessary for end-to-end compatibility.
- SFTP remains optional and does not affect the ordinary Redox boot golden path.

## Validation status and remaining acceptance gates

Completed:
- Implemented and host-tested the native SchemeSync adapter against pinned redox-scheme 0.12.0 / redox_syscall 0.9.5.
- Implemented the Russh SFTP backend and tested it against a chrooted OpenSSH server, including file/directory operations, root confinement, wrong-host-key rejection and invalid-password rejection.
- Cross-compiled the adapter, Russh backend and daemon for x86_64-unknown-redox.
- Recorded and pinned the exact kernel source commit from the base image build evidence.
- Added a guest image package and a QEMU integration harness.

Outstanding:
- Build the SFTP-enabled desktop image and verify the daemon/package is present in the guest.
- Demonstrate that /scheme/sftp/<profile>/ is registered and that ordinary Redox filesystem operations reach a live remote SFTP server.
- Verify secret-file permissions and guest networking in the actual Redox guest.
- Preserve a guest-level evidence bundle for the live SFTP read/write/list/rename/remove and outside-root symlink tests.
