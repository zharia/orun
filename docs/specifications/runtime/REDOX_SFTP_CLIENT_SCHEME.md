# Redox SFTP client scheme

## Purpose and boundary

WS-10 provides an outbound SFTP client for Redox. The daemon connects to a configured remote SSH server, verifies its host key, authenticates, negotiates the SFTP subsystem, and registers a local Redox scheme profile. Applications use ordinary filesystem operations against `/scheme/sftp/<profile>`.

This component is not an SFTP server. It accepts no inbound SFTP sessions and does not export the local Redox filesystem. It is auxiliary tooling, not a dependency of the Redox OS golden path.

## Components

- `orun-sftp-core`: transport-neutral profile, path, handle and filesystem contracts.
- `orun-sftp-libssh2`: blocking libssh2 SSH transport and SFTP v3 client backend.
- `orun-sftp-redox`: Redox scheme adapter and service loop.
- `orun-sftp-daemon`: configuration loading, secret handling, outbound profile connection and scheme registration.

The daemon loads a TOML configuration, connects each configured profile, then serves the registered scheme. A profile is not registered until the SSH transport, host-key check, user authentication, SFTP subsystem acknowledgement, SFTP INIT and remote-root resolution have succeeded.

## Configuration and credentials

Each profile specifies:

- `host`, `port` (default 22), and `username`.
- `password_file`: path to a local secret file.
- `host_key`: complete OpenSSH public-key line pinned for this profile.
- `remote_root`: absolute remote directory exposed by the mount.
- `connect_timeout_secs` (default 10) and `request_timeout_secs` (default 15).

The password file must be a regular file, opened without following symlinks, owned by the daemon's account and private to that owner (mode 0600 or stricter). Empty secrets and files larger than 4096 bytes are rejected. The daemon reads the secret once and does not accept it in the profile TOML.

The server host key is compared against the configured key. Host certificates are rejected until a certificate-authority trust model is deliberately implemented. A changed or mismatched key must fail closed; there is no trust-on-first-use fallback.

## SSH authentication and session progression

The backend performs, in order:

1. TCP connect with a bounded timeout.
2. SSH key exchange and pinned host-key verification.
3. Password authentication.
4. SFTP subsystem startup and SFTP INIT/VERSION exchange through libssh2's SFTP initialisation API.
5. Remote-root canonicalisation and boundary validation.

The selected transport is libssh2 through the Rust `ssh2` bindings. It uses the blocking API and does not create a Tokio runtime or depend on Russh's async session driver. The daemon links to the Redox Cookbook's packaged libssh2 rather than compiling a private vendored copy. Host-key verification compares the complete SSH public-key wire blob against the configured OpenSSH key; host certificates are rejected.

All connect, authentication, channel, subsystem and SFTP operations are bounded by configured timeouts. The backend applies bounded TCP-connect and libssh2 blocking-operation timeouts. It emits daemon startup diagnostics without logging credentials.

## Filesystem and confinement semantics

The configured remote root is the security boundary for a profile. Paths are resolved by the remote server and checked against the canonical root; lexical string-prefix checks alone are not sufficient. Symlink targets outside the root are rejected. New leaf paths are formed only after canonicalising and validating their parent. Dangling symlinks are handled as directory entries for operations such as unlink/rename, while reading one returns the server's not-found result.

The scheme translates Redox filesystem operations into SFTP requests. The current guest acceptance contract exercises:

- directory listing and host-to-guest reads;
- guest-to-host create/write/readback;
- append and rename;
- unlink, mkdir and rmdir;
- rejection of a symlink escape outside the configured root;
- ENOENT for a dangling symlink;
- host-key mismatch rejection.

SFTP v3 does not provide identical semantics to every local filesystem. Unsupported flags and operations must be rejected rather than silently weakened. Write requests are bounded to 32 KiB per SFTP packet. Directory listings are snapshotted to provide stable Redox getdents offsets.

## Main-branch acceptance

The authoritative guest acceptance workflow is [WS-10 Redox guest SFTP integration](https://github.com/zharia/orun/actions/workflows/ws10-redox-sftp-guest.yml). It:

1. selects a successful Redox image matching the pinned `config/redox.env`;
2. verifies the downloaded image against its build SHA-256 evidence;
3. builds the daemon package and recursive dependencies against the pinned Redox checkout;
4. validates and publishes the signed package repository;
5. serves that repository to the Redox guest over QEMU user networking;
6. prepares a chrooted OpenSSH server with known and deliberately incorrect host keys;
7. installs the package in the guest and runs the scheme contract;
8. preserves the guest console, daemon, SSH server and package HTTP diagnostics.

The workflow must pass on `main`, and its evidence artifact must be inspected, before guest authentication or full SFTP functionality is declared accepted. Host unit/integration tests and successful package compilation are necessary but insufficient.

### Current status

**Not yet accepted in a live Redox guest.** Guest run [#50333754759](https://github.com/zharia/orun/actions/runs/50333754759) passed package installation, wrong-host-key rejection, TCP reachability, SSH authentication, SFTP initialisation, scheme registration, directory listing, symlink confinement, dangling-link handling, host-file read and guest write/read-back. It failed at remote rename with `EINVAL`; truncate, append, unlink and directory create/remove were not reached.

The confirmed failure is in the pinned Redox userspace standard-filesystem-call translation. relibc's `redox_rt::sys::frenameat` sends `StdFsCallKind::Frenameat` with two directory descriptor IDs and a NUL-separated pair of paths. redox-scheme 0.12.0's default `translate_std_fs_call` special-cases multi-ID `Relpathat` only; it requires exactly one descriptor for every other kind and therefore returns `EINVAL` before the adapter's `frenameat` method is called.

The adapter now overrides `translate_std_fs_call`, validates the two IDs and reserved metadata, decodes the NUL-separated UTF-8 paths, and delegates to the existing confined rename handler. A regression test covers the exact multi-descriptor call using a directory handle and relative filenames. `Flinkat` is explicitly rejected with `EOPNOTSUPP`; remote hard links are outside the current SFTP contract. The correction is committed. The complete host-side correction batch is green: WS-10 adapter/host acceptance [#50340235556](https://github.com/zharia/orun/actions/runs/50340235556) and follow-up adapter validation [#50340469788](https://github.com/zharia/orun/actions/runs/50340469788) passed adapter tests, the Redox target cross-compile and the chrooted OpenSSH contract; Basic Testing [#50340874001](https://github.com/zharia/orun/actions/runs/50340874001), Integration Testing [#50340235475](https://github.com/zharia/orun/actions/runs/50340235475), and Engineering Acceptance [#50340747757](https://github.com/zharia/orun/actions/runs/50340747757) passed. All host-side gates are green. The final consolidated guest acceptance is now running as [#50341183777](https://github.com/zharia/orun/actions/runs/50341183777). It is using the cached Redox build and the 30-minute bounded workflow; no further guest run will be launched for individual operations. The run executes the full remaining contract, not an isolated rename test.

## Operational references

- [WS-10 implementation issue](https://github.com/zharia/orun/issues/5)
- [Guest verifier](../../../tests/redox/verify-sftp-guest.py)
- [Package repository staging helper](../../../scripts/redox/update-sftp-image.sh)
- [Pinned Redox build configuration](../../../config/redox.env)
