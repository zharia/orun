# orun-sftp-redox

Native Redox userspace scheme adapter for Ọ̀run's outbound SFTP client.

This package implements `redox_scheme::scheme::SchemeSync` against the pinned Redox API:

- `redox-scheme = 0.12.0`
- `redox_syscall = 0.9.5`

It is excluded from the root stable Cargo workspace because the pinned `redox-scheme` release currently requires nightly Rust. The dedicated GitHub Actions workflow runs its tests on nightly and cross-compiles it for `x86_64-unknown-redox`.

## Integration boundary

`SftpScheme` receives one `RemoteFileSystem` backend per profile. The future SSH/SFTP transport constructs those backends after loading credentials and strict host-key policy, then calls `serve(scheme)`. `serve` creates a Redox scheme socket, registers the name `sftp` in the current namespace, and services requests until the socket closes.

The production daemon in `crates/orun-sftp-daemon` loads protected runtime credentials and pinned host keys, constructs one libssh2 backend per profile, registers the resulting scheme, and serves requests. The snippet above remains a minimal API illustration rather than the daemon entry point.

## Deliberate limitations

- Client-only. No SSH/SFTP listener, server, or local filesystem export exists.
- Remote-root confinement across symlinks must be enforced by the SFTP backend; lexical path validation alone is insufficient.
- `fstat` and file `fsize` use handle-based metadata (SFTP FSTAT semantics), so an open file remains stat-able after rename; directory metadata remains path-based.
- `fsync` delegates to the backend and never reports success by default.
- Unsupported ownership, permission, mapping, and descriptor-passing operations are not emulated.
- The guest kernel must recognise `StdFsCallKind::Frenameat = 15` before the request can reach this scheme. The previous base image used a kernel revision without that kind; the pinned kernel is now updated to a revision that includes both `Frenameat = 15` and `Flinkat = 16`. The scheme's existing `frenameat` handler remains the implementation point. Hard-link (`Flinkat`) requests are explicitly unsupported because the current SFTP backend contract does not provide remote hard-link semantics.
- The adapter has been cross-compiled for `x86_64-unknown-redox` in CI. Its `#[cfg(test)]` suite invokes the real `SchemeSync` handlers on the host with an in-memory `RemoteFileSystem`; these tests do not create a Redox scheme socket, boot a guest, or rebuild the Redox system. Live SFTP filesystem access remains unaccepted until the guest operations pass.

## Validation

From the repository root:

```sh
cargo +nightly test --manifest-path crates/orun-sftp-redox/Cargo.toml
cargo +nightly check -Z build-std=std,panic_abort \
  --manifest-path crates/orun-sftp-redox/Cargo.toml \
  --target x86_64-unknown-redox
```
