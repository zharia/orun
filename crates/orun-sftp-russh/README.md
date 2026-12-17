# Russh-backed SFTP filesystem backend

This crate implements Ọ̀run's synchronous `RemoteFileSystem` contract using the pure-Rust Russh SSH client and `russh-sftp` v4 raw client API.

## Security and behaviour

- Outbound SSH client only. It opens no listener and exports no local filesystem.
- Each profile pins an OpenSSH public-key line. Verification is strict; unknown or changed keys are rejected. Key comments are ignored and host certificates are not supported.
- Password authentication is sourced from a protected runtime secret file by the daemon.
- Remote paths are resolved with SFTP REALPATH and checked against the configured canonical root. Because validation and later mutation are separate server operations, server-side symlink/rename races cannot be eliminated by the client alone; chroot the remote account to the configured root.
- File open flags map create, exclusive, truncate and append semantics to SFTP v3 flags. Append is sent as `SSH_FXF_APPEND`; the server determines EOF placement even when the client supplies offset zero.
- fsync is supported only when `fsync@openssh.com` version 1 is advertised. Otherwise the backend returns Unsupported.
- Each profile owns a dedicated Tokio runtime configured with two workers. Connection/authentication orchestration and Russh's session driver share that runtime. After initial KEX, the client waits briefly on a Tokio timer before queuing authentication: Russh 0.66.1 signals KEX completion from inside packet processing, immediately before it marks the session idle and flushes. A bare `yield_now` is not a scheduling barrier on Redox. The same timer hand-off is used after queuing the SFTP subsystem request before awaiting its channel acknowledgement.
- The subsystem request asks for an acknowledgement and drains channel flow-control notifications such as `WindowAdjusted` until it receives the definitive `Success` or `Failure`. Unexpected messages, channel closure and timeouts fail closed.
- Network operations have bounded timeouts. The synchronous scheme adapter is sequential, so slow peers can temporarily block other scheme requests.

## Verification status

The host OpenSSH integration suite passes transport negotiation, authentication, subsystem startup and filesystem contract tests, including host-key rejection, invalid-password rejection, root/symlink confinement and append-mode round trips. The daemon, transport backend and adapter have passed Redox target checks.

The package-install guest workflow builds and installs the package into the unmodified Redox guest and completes TCP connection, SSH key exchange and pinned host-key verification. The latest attempt still emitted no SSH user-authentication packet, despite a timer hand-off. Inspection of Russh 0.66.1 shows that its session driver is spawned independently and must process the outbound message channel after KEX; the two-worker runtime leaves a cross-thread wake dependency on Redox. The backend now uses a current-thread runtime so the KEX driver completes its state transition before the caller resumes, and all queued authentication/subsystem messages are dispatched by the same scheduler. The next guest run must prove this resolves the issue. Host interoperability and target type-checking do not substitute for that evidence.
