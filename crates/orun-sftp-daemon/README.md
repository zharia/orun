# Ọ̀run SFTP scheme daemon

The daemon registers the local Redox scheme `/scheme/sftp` and mounts configured remote SFTP roots under profile names:

`/scheme/sftp/<profile>/<remote-path>`

It is strictly an outbound SSH/SFTP client. It opens no SSH listener, implements no SFTP server, and does not expose local files to remote hosts.

## Configuration

Default configuration path: `/etc/orun/sftp.toml`. An alternate path may be supplied as the first command-line argument.

See `config/orun-sftp.example.toml`. Each profile requires:
- remote host and port;
- username;
- `password_file`, a path to a runtime secret file owned by the daemon user and mode `0600` or stricter;
- `host_key`, a pinned OpenSSH public-key line (not a fingerprint);
- an absolute remote root.

Passwords are never written into the TOML file, process arguments or environment. The daemon rejects password secret files that are symlinks, non-regular files, group/other-accessible, empty or larger than 4096 bytes. The host key is compared by key material; OpenSSH comments are ignored. Host certificates are rejected until a CA trust model is implemented.

## Redox image integration

The pinned desktop image patch installs `orun-sftp-daemon` at `/usr/bin/orun-sftp-daemon`, installs the example profile at `/etc/orun/sftp.toml.example`, and permits the `sftp` scheme in the ordinary user's scheme namespace. The daemon is not auto-started: credentials and a trusted host-key pin must be supplied in a real profile before launching it.

## Operational constraints

- Profiles connect during daemon startup; a failed profile aborts startup rather than exposing a partially configured scheme.
- The backend enforces canonical remote-root checks, but the remote account should also be chrooted server-side to close symlink/rename time-of-check races.
- The synchronous scheme adapter services requests sequentially. Network operations have bounded timeouts, but a slow server can temporarily stall all SFTP scheme requests.
- Remote fsync is supported only when the server advertises `fsync@openssh.com` version 1; otherwise fsync returns an unsupported error.
- The first authentication method is password authentication from a private runtime secret file. Private-key authentication and a persistent credential agent are not yet implemented.

The host OpenSSH integration suite and Redox target type-check pass. In a booted Redox guest, TCP connectivity and pinned host-key verification succeed, but Russh does not yet return from its initial SSH key-exchange handshake. Password authentication, SFTP subsystem startup and the guest filesystem operation suite remain outstanding; see the guest integration evidence and DEBUG3 sshd trace.
