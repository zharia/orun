# orun-sftp-redox

Native Redox userspace scheme adapter for Ọ̀run's outbound SFTP client.

## API and integration

The adapter implements `redox_scheme::scheme::SchemeSync` against the pinned Redox API:

- `redox-scheme = 0.12.0`
- `redox_syscall = 0.9.5`

It is excluded from the root stable Cargo workspace because the pinned `redox-scheme` release requires nightly Rust. The dedicated CI workflow tests it on nightly and cross-compiles it for `x86_64-unknown-redox`.

`SftpScheme` receives one `RemoteFileSystem` backend per configured profile. The daemon constructs the backends after loading protected credentials and strict host-key policy, registers the `sftp` scheme in the current process namespace, and services scheme requests. This is Redox's userspace scheme mechanism, not Linux FUSE or a POSIX `mount(2)` operation.

Applications address remote objects as:

```text
/scheme/sftp/<profile>/<remote-path>
```

## Semantics and limitations

- Client-only: no SSH/SFTP listener and no local filesystem export.
- Remote-root checks include canonical SFTP path resolution. Lexical validation alone is not sufficient; server-side chroot remains recommended to close remote symlink/rename races.
- File `fstat`/size use handle-based SFTP metadata, so an open file remains stat-able after rename. Directory metadata remains path-based.
- File open flags include create, exclusive, truncate and append mapping where supported by SFTP v3.
- `fsync` delegates to the backend and succeeds only when the server advertises `fsync@openssh.com` v1. Unsupported operations return explicit errors rather than simulated success.
- Ownership, permission, mapping and descriptor-passing operations that cannot be represented faithfully are not emulated.
- The synchronous adapter services requests serially. Backend network operations are bounded by timeouts, but a slow peer can delay other requests.

## Validation

CI has passed native adapter integration, Redox target cross-compilation, SSH/SFTP backend and daemon target type-checking, and host OpenSSH transport/filesystem tests. The package-install Redox guest acceptance run is the remaining end-to-end release gate; it must demonstrate real scheme operations from the booted guest before this adapter is considered fully accepted.

From the repository root:

```sh
cargo test --manifest-path crates/orun-sftp-redox/Cargo.toml
cargo +nightly check -Z build-std=std,panic_abort \
  --manifest-path crates/orun-sftp-redox/Cargo.toml \
  --target x86_64-unknown-redox
```
