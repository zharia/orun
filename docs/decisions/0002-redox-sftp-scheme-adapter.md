# ADR-0002: Native Redox scheme adapter for SFTP

- Status: Accepted; implementation and host/target CI verified; live guest acceptance is the remaining release gate
- Date: 2026-12-16 (updated 2026-12-17)
- Workstream: WS-10

## Context

Remote files must be exposed through Redox's userspace filesystem mechanism. Linux FUSE and a conventional POSIX mount syscall are not the correct abstraction. The RedoxFS reference implements `redox_scheme::scheme::SchemeSync`, creates a `Socket`, and registers a named scheme in the current process namespace.

## Decision

1. Implement an outbound-only SFTP client as the Redox scheme `sftp`, addressed at `/scheme/sftp/<profile>/<remote-path>`.
2. Use `redox-scheme 0.12.0` / `redox_syscall 0.9.5` through the `SchemeSync` provider API. Do not implement the kernel packet ABI directly.
3. Keep the adapter behind a transport-independent `RemoteFileSystem` contract.
4. Use the pure-Rust Russh client with `russh-sftp 4.0.0`; the package source is pinned by `patches/redox/0002-orun-sftp-daemon-package.patch`. Each profile owns a current-thread Tokio runtime. Russh 0.66.1 signals KEX completion from inside packet processing before marking the session idle; a multi-thread runtime permits the caller to race the session driver and depends on a cross-thread wake that stalled on Redox. A current-thread runtime makes the transition deterministic without sleeps and also dispatches the queued SFTP subsystem request when the caller awaits its acknowledgement.
5. Require a pinned OpenSSH public-key line. Unknown/changed keys fail closed; comments are ignored; host certificates are rejected pending a CA trust model.
6. Use password authentication from a protected runtime secret file. Do not put passwords in TOML, arguments, environment variables, scheme paths or logs.
7. Keep the daemon optional and not auto-started. It must not affect ordinary Redox boot.
8. Do not implement an SFTP server, inbound SSH listener or local filesystem export.

## Security and operational consequences

- The daemon opens the password file with `O_NOFOLLOW | O_CLOEXEC`, validates metadata on the opened descriptor, requires a regular file with no permissions beyond owner read/write, and performs a bounded 4097-byte read. Empty and over-4096-byte secrets are rejected.
- The backend uses SFTP REALPATH and canonical-root checks. Because validation and mutation are separate remote operations, this cannot eliminate a malicious server-side symlink/rename race. The remote account SHOULD be chrooted to the configured profile root.
- SFTP v3 open flags include create, exclusive, truncate and append mapping. Append is explicitly represented by `SSH_FXF_APPEND`.
- fsync is supported only when `fsync@openssh.com` v1 is advertised; otherwise it returns Unsupported.
- Private-key/agent authentication, connection pooling and automatic reconnect are not implemented.
- The synchronous scheme adapter serializes requests. Bounded network timeouts limit hangs but do not prevent a slow peer from delaying other SFTP requests.
- Do not automatically replay non-idempotent operations after an ambiguous transport failure.

## Evidence and validation

Completed:
- Native SchemeSync adapter tests.
- Host OpenSSH transport and filesystem contract tests, including strict host-key rejection, invalid-password rejection, remote-root/symlink confinement and append-mode round trips.
- SSH subsystem acknowledgement handling that drains asynchronous `WindowAdjusted` messages until definitive `Success` or `Failure`.
- Redox target cross-compilation/type-checking for adapter, transport and daemon.
- Daemon configuration and secret-file validation tests.

Remaining release gate:
- The package-install guest builds and installs successfully; TCP, KEX and pinned host-key verification succeed. The latest attempt failed before authentication because no SSH user-authentication request reached OpenSSH, leaving `/scheme/sftp/archive` unavailable. A 25 ms timer hand-off did not resolve it. Re-run after the current-thread runtime change.
- Boot the package-install guest, start the daemon with the test profile, and verify list/read/write/append/rename/unlink/mkdir/rmdir and symlink confinement against the chrooted OpenSSH fixture.
- Preserve the guest console and server-side DEBUG3 logs as CI evidence.
- Do not close issue #5 or declare end-to-end acceptance until every guest assertion passes.

The host contract and target checks are necessary but are not substitutes for the booted guest test.
