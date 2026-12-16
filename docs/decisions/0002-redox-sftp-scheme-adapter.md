# ADR-0002: Native Redox scheme adapter for SFTP

- Status: Accepted for the initial client-only implementation; guest runtime acceptance pending
- Date: 2026-12-16
- Workstream: WS-10

## Context

The SFTP client must expose remote files through Redox's own userspace filesystem mechanism. Linux FUSE and a conventional POSIX mount syscall are not the correct abstraction.

The RedoxFS reference implementation at commit `581378a4d6f4e2750478c1d010a65cdaca24cf03` implements a userspace filesystem with `redox-scheme::scheme::SchemeSync`. It creates a `Socket`, implements filesystem operations, and calls `register_sync_scheme` to register the named scheme into the current namespace. Its Cargo.lock resolves `redox-scheme 0.12.0`, `redox_syscall 0.9.5`, and `libredox 0.1.25`.

The current upstream Redox kernel source uses the scheme-v2 request/completion ABI. The RedoxFS implementation is a concrete reference for adapting filesystem operations to that ABI.

However, Ọ̀run's pinned Redox source recipe does not yet establish a reproducible kernel revision: `recipes/core/kernel/recipe.toml` fetches the kernel from the GitLab repository without a commit pin. Thus the top-level Redox revision alone cannot prove which kernel/scheme ABI the image build actually uses.

## Decision

1. Implement SFTP as a userspace scheme named `sftp`, accessible at `/scheme/sftp/<profile>/<remote-path>`.
2. Use the upstream `redox-scheme` provider interface (`SchemeSync` initially) rather than implementing raw kernel scheme-v2 packet handling directly.
3. Keep one scheme daemon and dispatch the first path component to a configured remote profile. Each profile owns its SSH connection/session pool and remote-root policy.
4. Use the pure-Rust Russh client (russh 0.66.1) with russh-sftp 4.0.0, Tokio's current-thread runtime and the ring crypto backend. These versions are exact-pinned in the transport crate and cross-compiled for x86_64-unknown-redox.
5. Verify the server using an explicitly pinned OpenSSH public-key line. Unknown keys and certificates are rejected; no trust-on-first-use fallback is permitted.
6. Use password authentication from a runtime secret file owned by the daemon user and mode 0600 or stricter. Do not place passwords in TOML, process arguments or environment variables.
7. Keep the SFTP backend behind the transport-independent RemoteFileSystem contract.
8. Do not provide an SFTP server, inbound listener, or local filesystem export.

## Evidence

- RedoxFS reference implementation: [scheme adapter](https://github.com/redox-os/redoxfs/blob/581378a4d6f4e2750478c1d010a65cdaca24cf03/src/mount/redox/scheme.rs) and [registration/lifecycle](https://github.com/redox-os/redoxfs/blob/581378a4d6f4e2750478c1d010a65cdaca24cf03/src/mount/redox/mod.rs).
- RedoxFS Cargo.lock resolves `redox-scheme 0.12.0`, `redox_syscall 0.9.5`, and `libredox 0.1.25`.
- The pinned Ọ̀run Redox recipe's kernel source is floating: `recipes/core/kernel/recipe.toml` specifies the GitLab repository but no commit.
- The Redox cookbook's `russh` recipe is WIP, shallow-cloned without a commit pin, and builds both SFTP client and server examples.
- The inspected russh client example accepts every server host key (`check_server_key` returns true); the example is not a safe trust implementation. Its Tokio networking/runtime compatibility with Redox is unproven, and `russh-sftp` is a dev-dependency in the inspected manifest rather than a normal library dependency.

## Consequences

- Scheme registration is namespace-based. The deliverable is a named scheme, not a Linux-style mount syscall or FUSE mount.
- The adapter is testable independently of SSH through a fake RemoteFileSystem backend.
- The selected synchronous adapter performs bounded network requests serially. A slow peer can stall other SFTP scheme operations while a request is in progress; this is an explicit initial limitation.
- The Russh backend uses one authenticated SSH/SFTP session per profile. Private-key authentication, connection pooling and automatic reconnect are not implemented.
- Remote fsync is reported as unsupported unless the server advertises fsync@openssh.com v1.
- Canonical remote-root checks are implemented, but SFTP path resolution followed by a separate mutation cannot eliminate server-side symlink/rename races. The remote account should be chrooted to the configured profile root.
- The exact kernel commit used by the Redox build is still not recorded by the upstream recipe. Target compilation and guest runtime testing are required before claiming stable kernel ABI compatibility.
- SFTP remains optional and does not affect the ordinary Redox boot golden path.

## Validation status and remaining acceptance gates

Completed:
- Implemented and host-tested the native SchemeSync adapter against pinned redox-scheme 0.12.0 / redox_syscall 0.9.5.
- Implemented the Russh SFTP backend and tested it against a chrooted OpenSSH server, including file/directory operations, root confinement, wrong-host-key rejection and invalid-password rejection.
- Cross-compiled the adapter, Russh backend and daemon for x86_64-unknown-redox.
- Added a guest image package and a QEMU integration harness.

Outstanding:
- Pin and record the exact kernel commit used by the Redox image build.
- Build the SFTP-enabled desktop image and verify the daemon/package is present in the guest.
- Demonstrate that /scheme/sftp/<profile>/ is registered and that ordinary Redox filesystem operations reach a live remote SFTP server.
- Verify secret-file permissions and guest networking in the actual Redox guest.
- Preserve a guest-level evidence bundle for the live SFTP read/write/list/rename/remove and outside-root symlink tests.
