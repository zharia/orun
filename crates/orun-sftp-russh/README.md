# Russh-backed SFTP filesystem backend

This crate implements the WS-10 synchronous RemoteFileSystem contract using the pure-Rust Russh SSH client and russh-sftp v4 raw client API.

Security and scope:
- outbound SSH client only; it opens no listener and exports no local filesystem;
- host keys are pinned per profile using an OpenSSH public-key line; certificates are rejected until a CA trust model exists;
- password authentication is supported by this first implementation;
- every path operation resolves through SFTP REALPATH and checks the canonical result against the configured remote root;
- the remote account should still be server-side chrooted to the configured root: SFTP path canonicalization followed by a separate operation cannot eliminate server-side symlink/rename races;
- fsync returns Unsupported unless the server advertises fsync@openssh.com v1; no false-success fallback;
- each profile owns a dedicated Tokio runtime configured with one worker; connection/authentication orchestration and Russh's session task are scheduled on that worker, and network requests have bounded timeouts.

This backend passes a live chrooted OpenSSH host integration suite covering file and directory operations, host-key rejection, invalid-password rejection, and remote-root/symlink confinement. The complete backend and daemon dependency graph also cross-compiles for x86_64-unknown-redox. The booted Redox guest currently establishes TCP and accepts the pinned host key, but stalls before Russh returns the completed SSH transport; password authentication, SFTP subsystem startup and guest filesystem operations are therefore not yet verified. The guest integration harness records this handshake phase and the host sshd runs at DEBUG3 for diagnosis.
