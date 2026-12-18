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

**Not yet accepted in a live Redox guest.** The earlier harness defects (missing `--repo-url` and root-owned diagnostic files) were addressed. Run [#50272237547](https://github.com/zharia/orun/actions/runs/50272237547) demonstrated that the cache-miss fallback works: pinned source preparation, the native daemon/package build and signed package-repository publication all passed. The run then failed before guest execution in the host OpenSSH round-trip test. The client defined `LIBSSH2_ERROR_FILE` as `-31`, but libssh2 defines that session error as `-16`; `-31` is `LIBSSH2_ERROR_SFTP_PROTOCOL`. In ssh2-rs 0.9.7, `File::readdir` explicitly returns `ErrorCode::Session(LIBSSH2_ERROR_FILE)` when libssh2 reports no further entries. The incorrect local constant therefore caused normal directory EOF to be returned as `Disconnected`. The constant is now corrected to `-16`, preserving the wrapper's documented EOF contract. The correction is committed to `main`. The follow-up [host acceptance run #50307885422](https://github.com/zharia/orun/actions/runs/50307885422) passed the complete OpenSSH backend contract, Redox cross-compilation, daemon configuration and secret-handling tests, and lockfile publication. The live guest run [#50307885305](https://github.com/zharia/orun/actions/runs/50307885305) restored the pinned build cache, installed the native package, authenticated to the pinned OpenSSH host and read remote files, but failed on the first guest-to-host file write with `EOPNOTSUPP` (`Operation not supported on transport endpoint`). The OpenSSH server's host-side contract passes, so this is isolated to the guest filesystem write path or SFTP operation mapping rather than package publication, authentication or basic transport. The diagnostic rerun [#50310776166](https://github.com/zharia/orun/actions/runs/50310776166) reproduced the failure. Its daemon log contained no libssh2 `File::write` error, indicating that the `EOPNOTSUPP` may be raised before that backend call; this is not yet conclusive because the scheme dispatch was not instrumented in that revision. The latest code adds explicit `openat`, successful-open and write-dispatch traces. Follow-up guest run [#50311040819](https://github.com/zharia/orun/actions/runs/50311040819) is queued to identify the failing layer before WS-10 can be accepted. The workflow timeout is **30 minutes**. Do not declare guest acceptance until host integration passes, followed by package installation in the unmodified Redox guest, host-key rejection, password authentication and the filesystem contract; inspect the evidence artifact before closing WS-10.

## Operational references

- [WS-10 implementation issue](https://github.com/zharia/orun/issues/5)
- [Guest verifier](../../../tests/redox/verify-sftp-guest.py)
- [Package repository staging helper](../../../scripts/redox/update-sftp-image.sh)
- [Pinned Redox build configuration](../../../config/redox.env)
