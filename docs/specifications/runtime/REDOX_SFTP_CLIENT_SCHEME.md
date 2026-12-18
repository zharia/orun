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

**Not yet accepted in a live Redox guest.** Guest run [#50317077183](https://github.com/zharia/orun/actions/runs/50317077183) successfully installed the package, rejected the wrong host key, authenticated, initialised SFTP, registered the scheme, listed the remote directory, rejected the outside-root symlink, handled a dangling symlink and read the host-created file. The first guest file creation failed in the scheme adapter with `EOPNOTSUPP`. The final daemon log identifies the precise cause: Redox/Ion passed `flags=0x70201a4`, which includes `O_WRONLY | O_CREAT | O_TRUNC | O_CLOEXEC` and creation mode `0644` in the low twelve bits. The adapter rejected the mode bits before backend OPEN/WRITE; this was not a transport failure.

The adapter now accepts and carries creation mode bits. `OpenOptions` propagates the mode through the core contract, the libssh2 backend passes it to SFTP file creation, and directory creation preserves its requested mode. Host tests cover file/directory mode propagation and deliberate rejection of unsupported nonblocking flags. The guest verifier now captures the daemon log after the failing operation and detects Ion's explicit pipeline/redirection error without treating interactive prompt redraws as command completion.

Consolidated adapter/host acceptance [#50322294546](https://github.com/zharia/orun/actions/runs/50322294546) passed adapter tests, Cookbook patch validation, the complete OpenSSH backend contract, Redox cross-compilation and daemon configuration/secret tests. Basic Testing [#50322375959](https://github.com/zharia/orun/actions/runs/50322375959) and Integration Testing [#50322375870](https://github.com/zharia/orun/actions/runs/50322375870) also passed. The earlier formatting discrepancy and profile-root test-fixture error were corrected before this green batch. The guest workflow is gated behind manual dispatch or the single dated acceptance-sentinel push; ordinary code pushes do not trigger it and each run is bounded to 30 minutes. The single run [#50323343521](https://github.com/zharia/orun/actions/runs/50323343521) passed package build/publication and host OpenSSH validation but failed before package installation because the verifier mistook Ion's interactive prompt redraw for command completion. The daemon was not started and no guest SFTP operation was attempted. The verifier now waits for the explicit completion marker or pipeline/redirection error; the verifier correction passed Basic Testing [#50324743466](https://github.com/zharia/orun/actions/runs/50324743466) and Integration Testing [#50324743536](https://github.com/zharia/orun/actions/runs/50324743536). Consolidated guest run [#50325386705](https://github.com/zharia/orun/actions/runs/50325386705) passed package installation, authentication, scheme registration, listing, remote read, symlink confinement and guest write/read-back, but Redox `mv` failed with `EINVAL`; the renamed destination was absent. The failure was traced to Redox relibc's `renameat2` passing `RENAME_NOREPLACE` (`0x01`) through to `frenameat`; the scheme now accepts that flag while the backend continues to reject an existing destination. Unsupported flags remain rejected. Host tests cover ordinary and no-replace dirfd-relative rename. The host contract also caught and corrected a dangling-symlink LSTAT bug: the backend now validates the followed target for confinement but performs LSTAT on the canonical directory entry, preserving dangling-link metadata. OpenSSH SFTP v3 does not carry the `OVERWRITE` flag in standard `SSH_FXP_RENAME`; replacement therefore uses the `posix-rename@openssh.com` extended request, while no-replace uses standard rename. The extension channel uses bounded nonblocking partial-read/write loops and the libssh2 EAGAIN retry path because Redox sessions remain nonblocking. Host tests cover both rename semantics and partial I/O retry. The full host-side batch passed: [adapter/host acceptance #50330187133](https://github.com/zharia/orun/actions/runs/50330187133), [Basic Testing #50330206732](https://github.com/zharia/orun/actions/runs/50330206732), [Integration Testing #50330206474](https://github.com/zharia/orun/actions/runs/50330206474), and [Engineering Acceptance #50330115040](https://github.com/zharia/orun/actions/runs/50330115040). One consolidated Redox guest acceptance remains for the complete filesystem and security contract. Do not infer guest acceptance from host tests or package compilation.

## Operational references

- [WS-10 implementation issue](https://github.com/zharia/orun/issues/5)
- [Guest verifier](../../../tests/redox/verify-sftp-guest.py)
- [Package repository staging helper](../../../scripts/redox/update-sftp-image.sh)
- [Pinned Redox build configuration](../../../config/redox.env)

The latest guest run [#50325386705](https://github.com/zharia/orun/actions/runs/50325386705) proved guest file creation, write and read-back, then failed at rename. Redox relibc passes `RENAME_NOREPLACE` through `renameat2` to `frenameat`; the adapter previously rejected all non-zero rename flags. The adapter now supports no-replace and ordinary replacement semantics, and the backend canonicalises mutation paths while preserving final symlink entries. New host regressions cover dirfd-relative rename, overwrite and no-replace. The change set is awaiting host CI; no further guest run is authorised until that batch is green.

### Guest verifier expected exit statuses

The live guest verifier checks each command's exit status. The pristine image preflight intentionally expects `ls /usr/bin/orun-sftp-daemon` to return status 2 before package installation; the two symlink-confinement probes intentionally expect `cat` to return status 1. These expected non-zero statuses are explicit at their call sites. All other commands default to requiring status 0. This distinction prevents both hidden runtime failures and false failures in negative security tests. The correction passed Basic Testing [#50331961482](https://github.com/zharia/orun/actions/runs/50331961482), Integration Testing [#50331762483](https://github.com/zharia/orun/actions/runs/50331762483), and Engineering Acceptance [#50331961441](https://github.com/zharia/orun/actions/runs/50331961441).


The guest TCP preflight deliberately speaks HTTP to the SFTP endpoint only to prove socket establishment. The expected curl exit status is 56 because the SFTP server closes the non-HTTP exchange; the verifier additionally requires curl's `Established connection to 10.0.2.2` diagnostic. This probe is not an SFTP protocol test. All later SFTP operations use the native libssh2 client and must succeed with status 0.
