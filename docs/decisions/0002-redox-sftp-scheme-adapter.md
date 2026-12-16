# ADR-0002: Native Redox scheme adapter for SFTP

- Status: Proposed
- Date: 2026-12-16
- Workstream: WS-10

## Context

The SFTP client must expose remote files through Redox's own userspace filesystem mechanism. Linux FUSE and a conventional POSIX mount syscall are not the correct abstraction.

The RedoxFS reference implementation at commit `581378a4d6f4e2750478c1d010a65cdaca24cf03` implements a userspace filesystem with `redox-scheme::scheme::SchemeSync`. It creates a `Socket`, implements filesystem operations, and calls `register_sync_scheme` to register the named scheme into the current namespace. Its Cargo.lock resolves `redox-scheme 0.12.0`, `redox_syscall 0.9.5`, and `libredox 0.1.25`.

The current upstream Redox kernel source uses the scheme-v2 request/completion ABI. The RedoxFS implementation is a concrete reference for adapting filesystem operations to that ABI.

However, Ọ̀run's pinned Redox source recipe does not yet establish a reproducible kernel revision: `recipes/core/kernel/recipe.toml` fetches the kernel from the GitLab repository without a commit pin. Thus the top-level Redox revision alone cannot prove which kernel/scheme ABI the image build actually uses.

## Decision proposed

1. Implement SFTP as a userspace scheme named `sftp`, accessible at `/scheme/sftp/<profile>/<remote-path>`.
2. Use the upstream `redox-scheme` provider interface (`SchemeSync` initially) rather than implementing raw kernel scheme-v2 packet handling directly.
3. Keep one scheme daemon and dispatch the first path component to a configured remote profile. Each profile owns its SSH connection/session pool and remote-root policy.
4. Keep the SSH/SFTP client behind an internal transport abstraction. Do not select `russh` or another transport until a minimal target build proves compatibility.
5. Do not provide an SFTP server, inbound listener, or local filesystem export.

## Evidence

- RedoxFS reference implementation: [scheme adapter](https://github.com/redox-os/redoxfs/blob/581378a4d6f4e2750478c1d010a65cdaca24cf03/src/mount/redox/scheme.rs) and [registration/lifecycle](https://github.com/redox-os/redoxfs/blob/581378a4d6f4e2750478c1d010a65cdaca24cf03/src/mount/redox/mod.rs).
- RedoxFS Cargo.lock resolves `redox-scheme 0.12.0`, `redox_syscall 0.9.5`, and `libredox 0.1.25`.
- The pinned Ọ̀run Redox recipe's kernel source is floating: `recipes/core/kernel/recipe.toml` specifies the GitLab repository but no commit.
- The Redox cookbook's `russh` recipe is WIP, shallow-cloned without a commit pin, and builds both SFTP client and server examples.
- The inspected russh client example accepts every server host key (`check_server_key` returns true); the example is not a safe trust implementation. Its Tokio networking/runtime compatibility with Redox is unproven, and `russh-sftp` is a dev-dependency in the inspected manifest rather than a normal library dependency.

## Consequences

- Scheme registration is namespace-based. The initial deliverable is a named scheme, not an assumed Linux-style mountpoint alias.
- The scheme adapter can be tested independently of SSH by using a fake SFTP backend.
- The transport decision remains open until target compatibility, crypto, host-key verification, TCP/DNS, entropy and async-runtime requirements are demonstrated.
- The kernel source and relevant scheme crates must be pinned as part of the reproducible Redox build before claiming a stable ABI.
- SFTP remains optional and must not affect the Redox golden path.

## Validation required before acceptance

- Pin and record the exact kernel commit used by the Redox image build.
- Build a minimal `redox-scheme` daemon for the actual Redox target and register `sftp` in the guest namespace.
- Demonstrate that `/scheme/sftp/<profile>/` is visible and that ordinary Redox filesystem operations reach the scheme.
- Cross-compile candidate SSH/SFTP transports and select one only after a successful authenticated client connection with strict host-key verification.
