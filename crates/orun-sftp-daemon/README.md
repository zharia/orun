# Ọ̀run SFTP scheme daemon

The daemon exposes configured remote SFTP roots through the Redox userspace scheme:

`/scheme/sftp/<profile>/<remote-path>`

It is an outbound SSH/SFTP client only. It opens no SSH listener, implements no SFTP server, and exports no local filesystem.

## Configuration and credentials

The default configuration is `/etc/orun/sftp.toml`; an alternate file path may be supplied as the first command-line argument. The example is `config/orun-sftp.example.toml`.

Each profile specifies a remote host and port, username, password-file path, pinned OpenSSH public-key line, and absolute remote root. The host-key pin is key material, not a fingerprint. Key comments are ignored; host certificates are rejected because no CA trust model is implemented.

Passwords must not appear in TOML, command-line arguments, environment variables, logs, or scheme paths. The daemon opens the secret file with `O_NOFOLLOW | O_CLOEXEC`, then checks metadata on that same file descriptor. It requires a regular file, rejects permissions beyond owner read/write (including group/other access and special bits), reads at most 4097 bytes, and rejects empty files or files larger than 4096 bytes. This avoids the check-then-open symlink substitution race.

## Lifecycle and Redox image integration

The package patch installs `orun-sftp-daemon` and the example configuration into the Redox image and permits the `sftp` scheme in the ordinary user's scheme namespace. The daemon is deliberately not auto-started. An operator must provision a real profile, protected password file and trusted host-key pin before launching it.

Profiles connect during daemon startup. A failed profile aborts startup rather than exposing a partially configured scheme.

## Security and operational limits

- The backend resolves remote paths with SFTP REALPATH and checks canonical paths against the configured profile root. This is not a complete defence against a remote server changing symlinks between validation and mutation. Chroot the remote account to the profile root as an additional server-side boundary.
- The synchronous scheme adapter dispatches requests serially. Network operations have bounded timeouts, but a slow or unresponsive server can stall other SFTP scheme requests during that operation.
- Remote fsync is supported only when the server advertises `fsync@openssh.com` version 1. Otherwise fsync returns an unsupported error; the daemon does not claim durability it cannot provide.
- Password authentication is implemented. Private-key authentication, an agent and automatic reconnection are not currently implemented.
- A dropped/ambiguous transport failure must not cause a non-idempotent mutation to be replayed automatically.

## Verification status

The host OpenSSH contract suite passes, including host-key and invalid-password rejection, filesystem operations, remote-root/symlink confinement and append-mode round trips. The Redox adapter, transport backend and daemon have passed target cross-compilation/type-checking.

The package-install guest workflow builds and installs the package successfully. The latest failed guest run completed TCP connection, SSH key exchange and pinned host-key verification, but no SSH user-authentication request reached OpenSSH; consequently the daemon never registered the scheme and `/scheme/sftp/archive` returned `No such device`. A 25 ms timer hand-off did not resolve this. The transport now uses a current-thread Tokio runtime so Russh's session driver and orchestration future are scheduled serially, removing the cross-thread wake dependency observed on Redox. The next run must verify password authentication, SFTP subsystem startup, and all filesystem assertions: listing, host-created file reads, guest writes/readback, append, rename, unlink, mkdir/rmdir and symlink confinement. Do not treat host tests or target compilation as proof that the complete guest workflow works. Check the WS-10 guest workflow and issue #5 for the latest evidence.
