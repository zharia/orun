# Russh-backed SFTP filesystem backend

This crate implements Ọ̀run's synchronous `RemoteFileSystem` contract using the pure-Rust Russh SSH client and `russh-sftp` v4 raw client API.

## Security and behaviour

- Outbound SSH client only. It opens no listener and exports no local filesystem.
- Each profile pins an OpenSSH public-key line. Unknown or changed keys are rejected; key comments are ignored and host certificates are unsupported.
- Password authentication is sourced from a protected runtime secret file by the daemon.
- Remote paths are resolved with SFTP REALPATH and checked against the configured canonical root. Because validation and later mutation are separate server operations, server-side symlink/rename races cannot be eliminated by the client alone; chroot the remote account to the configured root.
- File open flags map create, exclusive, truncate and append semantics to SFTP v3 flags. Append is sent as `SSH_FXF_APPEND`; the server determines EOF placement even when the client supplies offset zero.
- fsync is supported only when `fsync@openssh.com` version 1 is advertised. Otherwise the backend returns Unsupported.
- The current main-branch implementation uses a dedicated Tokio multi-thread runtime with two workers. It yields after initial KEX completion and after queuing the acknowledged SFTP subsystem request, allowing the Russh session driver to dispatch queued messages. The subsystem acknowledgement loop drains flow-control notifications such as `WindowAdjusted` until definitive `Success` or `Failure`.
- Network operations have bounded timeouts. The synchronous scheme adapter is sequential, so a slow peer can temporarily block other scheme requests.

## Verification status

The host OpenSSH integration suite passes transport negotiation, authentication, subsystem startup and filesystem contract tests, including host-key rejection, invalid-password rejection, root/symlink confinement and append-mode round trips. The adapter, transport backend and daemon have passed Redox target checks.

The Redox guest acceptance gate remains open. Guest run `50037345623` on the WS-10 current-thread runtime experiment completed TCP connection, SSH key exchange and pinned host-key verification, but emitted no SSH user-authentication request; consequently the scheme was not registered and `/scheme/sftp/archive` returned `No such device`. That experiment did not validate password authentication, SFTP subsystem startup or filesystem operations. The current main-branch implementation retains the two-worker runtime and explicit scheduler yields; it must be tested in the guest independently. Host interoperability and target type-checking do not substitute for guest acceptance.
