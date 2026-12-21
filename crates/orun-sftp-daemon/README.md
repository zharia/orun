# Ọ̀run SFTP scheme daemon

The daemon exposes configured remote SFTP roots through the Redox userspace scheme:

`/scheme/sftp/<profile>/<remote-path>`

It is an outbound SSH/SFTP client only. It opens no SSH listener, implements no SFTP server, and exports no local filesystem.

## Guided profile management

Use the `orun-sftp` command; ordinary setup does not require hand-editing TOML, creating password files, or invoking `ssh-keyscan`:

- `orun-sftp setup` — guided profile enrolment. It resolves the endpoint, retrieves the SSH host key in-process, displays its SHA-256 fingerprint, requests explicit trust (or compares an independently supplied fingerprint), prompts for the password without terminal echo, authenticates and validates the remote root, then writes the profile and protected secret.
- `orun-sftp list` — list saved profiles without displaying credentials.
- `orun-sftp test <profile>` — test the pinned host key, authentication and configured remote root.
- `orun-sftp start` — start the scheme daemon in the foreground; press Ctrl-C to stop it. It refuses to start if `/scheme/sftp` is already registered.
- `orun-sftp status` — report whether the SFTP scheme is registered.
- `orun-sftp logs` — show the last 40 lines of the daemon log.
- `orun-sftp remove <profile>` — remove a managed profile and its saved password after explicit confirmation.
- `orun-sftp help` — show command usage.

A fingerprint obtained from the same endpoint connection is not independent proof of identity. When possible, compare it with a fingerprint supplied by the server administrator through a trusted, separate channel. If no independent fingerprint is available, the wizard requires the operator to type `TRUST` to accept the presented key. Normal daemon connections remain strictly pinned and never prompt to accept a changed key.

The initial manager supports profile creation, listing, connection testing, foreground service start, scheme-registration status, log-tail and profile removal. Background service supervision, process-level lifecycle control and a graphical Settings surface remain follow-on work. The daemon can also continue to consume administrator-managed TOML as described below.

## Configuration and credentials

The default configuration is `/etc/orun/sftp.toml`; an alternate file path may be supplied as the first command-line argument. See `config/orun-sftp.example.toml`.

Each profile specifies a remote host and port, username, password-file path, pinned OpenSSH public-key line, and absolute remote root. The host-key pin is key material, not a fingerprint. Key comments are ignored; host certificates are rejected because no CA trust model is implemented.

Passwords must not appear in TOML, command-line arguments, environment variables, logs or scheme paths. The daemon opens the secret file with `O_NOFOLLOW | O_CLOEXEC`, checks metadata on that same file descriptor, requires a regular file owned by the daemon effective user, rejects permissions beyond owner read/write, reads at most 4097 bytes, and rejects empty files or files larger than 4096 bytes.

## Lifecycle and Redox image integration

The package patch installs the SFTP package and example configuration into the Redox image and permits the `sftp` scheme in the ordinary user's scheme namespace. The daemon is deliberately not auto-started. After enrolment, run `orun-sftp start` to launch it in the foreground.

Profiles connect during daemon startup. A failed profile aborts startup rather than exposing a partially configured scheme.

## Security and operational limits

- The blocking libssh2 backend resolves remote paths with SFTP REALPATH and checks canonical paths against the configured profile root. This is not a complete defence against a remote server changing symlinks between validation and mutation. Chroot the remote account to the profile root as an additional server-side boundary.
- The synchronous scheme adapter dispatches requests serially. Network operations have bounded timeouts, but a slow or unresponsive server can stall other SFTP scheme requests during that operation.
- Remote fsync is attempted through libssh2's SFTP fsync operation. If the server does not support `fsync@openssh.com`, the operation returns unsupported; the daemon does not claim durability it cannot provide.
- Password authentication is implemented. Private-key authentication, an agent and automatic reconnection are not currently implemented.
- A dropped/ambiguous transport failure must not cause a non-idempotent mutation to be replayed automatically.

## Transport implementation and verification

The profile manager is a second binary in the same package. It uses the daemon's libssh2 backend for host-key discovery and connection testing, writes the daemon's existing TOML schema, and stores credentials separately with owner-only permissions. Hidden password input fails closed when terminal echo cannot be disabled. Configuration and secret files are written through same-directory temporary files and atomic rename; a failed configuration write removes the newly created secret.


The daemon uses the blocking libssh2 client through the Rust `ssh2` bindings. It links against Redox's packaged libssh2 1.10.0 and OpenSSL 3 package; the build explicitly disables the binding's vendored-library fallback. There is no Tokio runtime or Russh dependency in the production daemon.

The libssh2 host OpenSSH integration suite passes the complete filesystem contract, including host-key rejection, invalid-password rejection, root confinement, creation modes and append semantics. The Redox scheme adapter cross-compiles. Guest run [#50317077183](https://github.com/zharia/orun/actions/runs/50317077183) built and installed the native package in an unmodified guest and proved host-key rejection, authentication, SFTP initialisation, scheme registration, directory listing, symlink confinement and remote reads. It exposed a Redox `openat` creation-mode flag omission in the scheme adapter; the mode is now propagated through the core contract and libssh2 backend, with host regressions. One consolidated manual guest acceptance remains after the current host CI batch is green.
