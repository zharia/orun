# ADR-0006: Native Redox scheme adapter for SFTP

- Status: Accepted architecture; live guest filesystem acceptance remains open
- Date: 2026-12-16
- Workstream: WS-10
- Supersedes: none

## Context

The SFTP client must expose remote files through Redox's userspace filesystem mechanism. Linux FUSE and a conventional POSIX mount syscall are not the correct abstraction. The implementation must remain an optional outbound client and must not expose the guest's local filesystem or add an inbound SSH service.

The RedoxFS reference implementation at commit \`581378a4d6f4e2750478c1d010a65cdaca24cf03\` demonstrates the \`redox-scheme::scheme::SchemeSync\` provider interface and namespace registration. The implementation uses the upstream scheme provider rather than duplicating kernel scheme-v2 packet handling.

## Decision

1. Implement a userspace scheme named \`sftp\`, accessible at \`/scheme/sftp/<profile>/<remote-path>\`.
2. Use upstream \`redox-scheme\` and its \`SchemeSync\` interface.
3. Use one daemon and dispatch the first path component to a configured remote profile. Each profile owns its SSH/SFTP session and remote-root policy.
4. Use libssh2 through the Rust \`ssh2\` bindings. Link the Redox Cookbook's packaged libssh2 and OpenSSL 3 rather than silently compiling vendored copies. Keep the blocking API behind the existing synchronous \`RemoteFileSystem\` boundary.
5. Verify the server against an explicitly pinned OpenSSH public-key blob. Unknown keys and host certificates are rejected; trust-on-first-use is prohibited.
6. Read passwords from protected runtime secret files. Do not place credentials in TOML, command-line arguments or environment variables.
7. Keep the backend behind \`RemoteFileSystem\` so scheme semantics can be tested independently of SSH.
8. Do not provide an SFTP server, inbound listener, local filesystem export, FUSE mount or host-directory sharing.

## Security and operational constraints

- Remote paths are confined to the configured profile root; symlink escape and dangling-link behaviour are explicit test cases.
- The remote account should itself be chrooted or otherwise restricted to the profile root. Client-side canonical-path checks cannot eliminate every server-side symlink/rename race.
- The initial synchronous adapter serialises operations. A slow remote peer can delay other scheme requests; concurrency and connection pooling are deferred.
- Remote fsync is attempted where the server supports the SFTP extension; unsupported behaviour is reported rather than silently represented as durable.
- Private-key authentication, automatic reconnect and multiple concurrent sessions are outside the initial deliverable.
- SFTP remains optional and is not a prerequisite for ordinary Redox boot.

## Evidence and implementation

- RedoxFS reference: [scheme adapter](https://github.com/redox-os/redoxfs/blob/581378a4d6f4e2750478c1d010a65cdaca24cf03/src/mount/redox/scheme.rs) and [registration/lifecycle](https://github.com/redox-os/redoxfs/blob/581378a4d6f4e2750478c1d010a65cdaca24cf03/src/mount/redox/mod.rs).
- Production transport is libssh2 through the Rust \`ssh2\` bindings; the superseded Russh investigation is historical only.
- The daemon recipe uses the Cookbook's libssh2 1.10.0 and OpenSSL 3 packages, with system-library linkage forced by \`LIBSSH2_SYS_USE_PKG_CONFIG=1\`.
- Host OpenSSH interoperability, adapter tests, Cookbook patch validation, Redox-target compilation and daemon checks have passed in the consolidated host acceptance workflows.
- Live guest run [#50341183777](https://github.com/zharia/orun/actions/runs/50341183777) passed package installation, deliberate wrong-host-key rejection, TCP reachability, SSH authentication, SFTP initialisation, scheme registration, directory listing, symlink confinement, dangling-link handling, host-file reading and guest write/read-back. It failed at rename with \`EINVAL\`.
- Root cause: the image kernel \`260f55f076d2fe62c03ec30c1378ca7546336c73\` predates \`StdFsCallKind::Frenameat = 15\` and \`Flinkat = 16\`; the kernel rejected the standard call before userspace scheme dispatch. The kernel recipe is now pinned to \`24b4775f12f23b2fe3b86c31085fa1cc8edec52a\`, and the misplaced adapter-level translation workaround has been removed.
- The guest verifier now records per-operation results and continues through local and remote rename variants, truncate, append ordering, unlink, mkdir and rmdir even when one assertion fails.
- The image resolver now rejects legacy image artifacts unless their build evidence records the exact pinned kernel revision. The corrected image build is tracked in [#50344650215](https://github.com/zharia/orun/actions/runs/50344650215); the follow-up long-timeout build [#50349038770](https://github.com/zharia/orun/actions/runs/50349038770) found no compatible cache and is rebuilding from a cold start.

## Validation status and acceptance gate

**Architecture decision: accepted. Product acceptance: open.**

The workstream is not complete until one consolidated run against the provenance-verified kernel image demonstrates all of the following in an unmodified Redox guest:

- package installation and daemon startup;
- rejection of an incorrect host key and successful authenticated connection;
- scheme registration and directory listing;
- remote-root confinement and dangling-link handling;
- host-created file read and guest-created file write/read-back;
- absolute and relative rename with read-back;
- truncate and append with preserved write order;
- unlink, mkdir and rmdir, including post-operation absence checks.

All assertions must pass. The evidence artifact must retain the per-operation JSON and daemon diagnostics. A host-only test or a successful image build does not satisfy this gate.

## Current execution status — 2026-12-19 00:47 UTC

The historical run IDs above document diagnosis and prior attempts; the current live state is maintained in [docs/EXECUTION_STATUS.md](../EXECUTION_STATUS.md). Build Redox [#50415412713](https://github.com/zharia/orun/actions/runs/50415412713) is active after a cold-cache miss. The installer-GUI workspace boundary is corrected. The prior cache archive was 11.8 GB, above GitHub's default 10 GB repository allowance; the compact cache policy excludes the base OCI archive, final disk image, host Cargo registries and sccache, and makes Build Redox the sole cache writer. Validation build [#50422403822](https://github.com/zharia/orun/actions/runs/50422403822) is queued. Basic [#50420180435](https://github.com/zharia/orun/actions/runs/50420180435), Engineering [#50420180419](https://github.com/zharia/orun/actions/runs/50420180419) and Integration [#50420063248](https://github.com/zharia/orun/actions/runs/50420063248) passed. The QEMU boot/persistence and full SFTP guest gates remain open until a provenance-verified image exists.
