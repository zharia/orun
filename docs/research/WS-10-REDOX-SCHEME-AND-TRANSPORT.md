# WS-10: Redox scheme and SSH/SFTP transport findings

Date: 2026-12-16

> **Current implementation note (2026-12-18):** This file preserves the historical transport research, including the Russh candidate investigation. Russh is not the production transport. ADR-0002 selects libssh2 through the Rust `ssh2` bindings. Current code, CI evidence and the remaining guest acceptance gate are tracked in [the WS-10 implementation audit](../engineering/WS-10-IMPLEMENTATION-AUDIT.md).

## 1. Redox scheme integration

The RedoxFS reference implementation at commit `581378a4d6f4e2750478c1d010a65cdaca24cf03` demonstrates the current userspace filesystem integration:

- It implements `redox_scheme::scheme::SchemeSync`.
- It creates a `redox_scheme::Socket` with `Socket::create()`.
- It registers the scheme in the current process namespace with `register_sync_scheme()`.
- The registration helper obtains the scheme root handle and registers the capability into the current namespace.
- The scheme receives openat, read, write, getdents, stat, rename, unlink, truncate and related operations through the provider trait.
- The RedoxFS mount lifecycle then services requests from the socket and invokes the scheme implementation.

Relevant upstream references:
- [RedoxFS scheme adapter](https://github.com/redox-os/redoxfs/blob/581378a4d6f4e2750478c1d010a65cdaca24cf03/src/mount/redox/scheme.rs)
- [RedoxFS registration and request loop](https://github.com/redox-os/redoxfs/blob/581378a4d6f4e2750478c1d010a65cdaca24cf03/src/mount/redox/mod.rs)
- [redox-scheme registration helper](https://github.com/redox-unofficial-mirrors/redox-scheme/blob/master/src/scheme.rs)

The RedoxFS Cargo.lock at that commit resolves:
- `redox-scheme 0.12.0`
- `redox_syscall 0.9.5`
- `libredox 0.1.25`

This is the preferred adapter reference. Do not base a new daemon on the old `SchemeMut` example without first verifying that the image actually uses the old ABI.

### Reproducibility caveat

Ọ̀run pins the top-level Redox source revision, but the pinned source's `recipes/core/kernel/recipe.toml` fetches the kernel from the GitLab repository without a commit pin. The RedoxFS cookbook recipe also fetches its source from a moving GitLab repository. Consequently the top-level Redox revision does not, by itself, identify the complete kernel and userspace scheme ABI used by the resulting image.

Before implementation is declared target-compatible, capture the actual resolved kernel commit and the resolved RedoxFS/scheme crate versions from the build. Prefer pinning the kernel source in the build inputs rather than allowing an unrecorded moving dependency.

## 2. russh candidate evaluation

The pinned Redox source contains a WIP recipe for `jackpot51/russh`. The inspected repository HEAD is commit `b189dd2d9d1f05cbf6144c8fe5773c606fbb1326` (2025-05-02), with `russh 0.52.0`.

The recipe is not sufficient to approve this transport:

1. The recipe shallow-clones a moving branch; it does not pin the inspected commit.
2. The SFTP client example imports `russh_sftp`, but the inspected `russh` crate manifest declares `russh-sftp` as a dev-dependency, not a normal library dependency. A production daemon would need to declare and validate the SFTP client crate separately.
3. The example's `check_server_key` implementation returns `Ok(true)` unconditionally. It accepts any server key and MUST NOT be copied into production.
4. The example is Tokio-based. The crate enables Tokio networking and a multithreaded runtime on non-WASM targets. Compatibility of those facilities with the actual Redox target has not been demonstrated.
5. The repository's workspace patches `nix` to a custom Redox branch for `cryptovec`; that is another moving dependency unless pinned and audited.
6. The cookbook recipe builds both `sftp_client` and `sftp_server` examples. WS-10 needs only the client. The server example is out of scope and must not be packaged or run as part of this workstream.

Therefore russh remains an experimental candidate, not the selected production transport. A minimal client must first cross-compile and run in the guest, with strict known-host verification and the SFTP client crate treated as an explicit dependency.

## 3. Open transport gates

- Confirm a Redox-compatible TCP stream implementation that can be adapted to the SSH client's async I/O traits.
- Confirm DNS resolution and entropy availability in the guest.
- Confirm supported cryptographic algorithms and host-key parsing/verification.
- Confirm key-based authentication can use protected runtime key material.
- Build a minimal SFTP client against the resolved Redox target and exercise handshake, host-key verification, authentication, subsystem negotiation, stat and directory listing against an external test server.
- Only then choose and pin the SSH/SFTP dependencies in an ADR.

## 4. Immediate implementation sequence

1. Lock down the actual kernel and scheme API inputs used by the Redox build.
2. Add the smallest `sftp` scheme daemon using the RedoxFS-proven `redox-scheme` interface, initially backed by a deterministic in-memory test backend.
3. Test path-to-profile routing and scheme operations independently of SSH.
4. Add the outbound SFTP transport only after the guest networking/runtime gates pass.
5. Keep all server-side SSH/SFTP functionality absent.


## 5. Follow-up: exact build provenance and kernel pin

The pinned Ọ̀run Redox source commit is `099f7e44f8a2c97f491c6de1acb9621e9c9db035`, authored/committed on 2026-12-12 at 09:22:54 UTC. At that exact timestamp, the latest commit visible in the official GitHub mirror of `redox-os/kernel` was:

- `24b4775f12f23b2fe3b86c31085fa1cc8edec52a`
- Commit date: 2026-12-09 10:50:51 UTC
- Subject: `Remove some deprecated syscalls/handlers.`

The kernel mirror's current head has since advanced to `158bc616967e391fb026dc4b2390382b20b7f374` (2026-12-15). Neither SHA can be asserted to be the kernel revision used by an already-completed Ọ̀run build: the Redox recipe fetches the GitLab repository's moving default branch at build time, and the build evidence currently records the top-level Redox revision but not the resolved kernel checkout SHA.

The timestamp-correlated `24b4775...` SHA is therefore a **candidate pin for a future controlled rebuild**, not retrospective provenance and not yet an accepted kernel pin. Before changing the recipe, verify that the official GitLab source and GitHub mirror expose the same commit object and that the kernel Makefile/build interfaces at that commit match the pinned Redox recipe. The GitHub mirror API confirms the commit exists, but this research environment cannot query the GitLab host directly.

The current build automation provides a useful insertion point: `scripts/redox/prepare.sh` applies versioned patches after checking out the exact top-level Redox revision, while `scripts/redox/build.sh` records provenance in `.orun/evidence/<timestamp>/run.env`. A future pinning change should:
1. patch the kernel recipe to a fixed, verified source URL and full commit SHA;
2. capture that SHA in the build evidence and fail if the resolved checkout differs;
3. make the patch part of the existing build-cache key (the workflow already hashes `patches/redox/*.patch`);
4. rebuild the image and retain the resulting evidence before treating the ABI as locked.

Do not substitute the kernel mirror's current head or infer the actual build's kernel from the top-level Redox commit timestamp.


## 6. Scheme provider API detail and first implementation slice

The tagged `redox-scheme 0.12.0` source confirms that the API used by the RedoxFS reference is available at the pinned crate version:

- `SchemeSync` is a synchronous provider trait. Its core entry points include `scheme_root`, `openat`, `unlinkat`, `read`, `write`, `fsize`, `getdents`, `fstat`, `fsync`, `ftruncate`, `frenameat` and related operations.
- The same crate exposes `register_sync_scheme(socket, name, scheme)`; it obtains the provider's root capability and registers it into the current namespace.
- `redox-scheme 0.12.0` declares `redox_syscall = 0.9.5` and `libredox = 0.1.18` as compatible dependencies. RedoxFS's lockfile resolves `libredox 0.1.25`.
- The current mirror's `redox-scheme` master has moved to `0.13.1` and `redox_syscall 0.10.0`; do not use its current manifest as a substitute for the 0.12.0 API contract.

This makes a synchronous adapter technically available, but it does not establish that blocking network operations are acceptable in the scheme request loop. The adapter must use bounded operation timeouts and bounded concurrency, or move to the async provider only after the target's async/network runtime is proven. No transport has been selected.

### First code slice

A dependency-free Rust workspace has now been introduced with `crates/orun-sftp-core`. It implements and unit-tests:
- parsing the scheme-root path and profile component;
- strict profile-name validation;
- parsing and normalization of an absolute remote root;
- lexical rejection of dot/dotdot traversal and NUL bytes;
- joining profile-relative remote paths beneath the configured remote root.

This is deliberately only the transport-independent path core. It does not yet register a Redox scheme, connect to SSH, implement SFTP file operations, or claim symlink confinement. The latter cannot be guaranteed by lexical normalization alone: the eventual SFTP backend must enforce the remote-root policy when resolving remote symlinks.

A push triggered Basic Testing run `49710806299` (run #176) for this branch. Its result has not yet been returned, so the new crate is not yet reported as tested.


## 7. Scheme adapter operation mapping

The 0.12.0 `SchemeSync` contract has now been inspected against the RedoxFS implementation. The first adapter milestone should implement only operations that map cleanly to SFTP:

| Redox scheme operation | SFTP/backend operation | Notes |
|---|---|---|
| `scheme_root` | local root resource | Enumerates configured profiles; does not contact a server |
| `openat` | profile resolution + `open` / `opendir` | Reject unknown profiles and unsupported flags |
| `read` / `write` | `READ` / `WRITE` | Preserve explicit offsets; check handle access mode |
| `fsize` / `fstat` | `stat` / handle metadata | SFTP metadata is not a full POSIX stat record |
| `getdents` | `READDIR` | Directory cursor and cookie semantics need an adapter-owned stable snapshot |
| `unlinkat` | `REMOVE` or `RMDIR` | Distinguish file and directory |
| `frenameat` | `RENAME` | Respect server extension support and no-overwrite semantics |
| `ftruncate` | `FSETSTAT` size | Requires writable handle and server support |
| `fsync` | SFTP extension if available | Otherwise report the documented durability limitation; do not claim remote disk flush |
| `on_close` | close remote handle | Best-effort cleanup after local descriptor close |

Memory mapping, hard links, ownership changes, device nodes, and full POSIX permission semantics are not part of the initial SFTP contract. Unsupported operations should return a deliberate errno rather than simulate success.

The current code now contains the transport-independent pieces required before that adapter: `ProfileTable` routes a validated first path component to a configured `RemoteRoot`; `ResolvedRemotePath` carries both profile identity and the absolute remote path; `RemoteFileSystem` defines the backend boundary; `HandleTable` allocates monotonic scheme resource IDs and rejects stale/closed IDs. These are contracts only; no network backend or `SchemeSync` implementation exists yet.

### CI status

Basic Testing run #176 remains reported as in progress without a fresh update from GitHub. Run #178 was cancelled when a subsequent push superseded its commit. The latest profile-routing and handle-table commits have not yet produced a completed CI result. Therefore the Rust changes remain **unverified by CI**; do not treat the tests as passing until a run against the current branch head completes.


## 8. Basic Testing result and handle-counter correction

Basic Testing run #184 completed successfully against commit
`011237a0eec2258e7c381cc5b3a83bdf5f7c0719`:

- Patch hygiene: passed.
- Existing shell automation checks: passed.
- `cargo fmt --all -- --check`: passed.
- `cargo test --workspace --lib`: passed, 19 tests.

The preceding run #182 exposed a real boundary defect in the handle allocator: allocating `u64::MAX` failed because the implementation attempted to increment before returning the final valid ID. The allocator now stores the next ID as `Option<u64>`, allowing the final ID exactly once and then reporting exhaustion without wrapping. The regression test now passes in #184.

This is the first green CI result for the new Rust core. It validates formatting and host-side unit tests only; it does not validate Redox target compilation, scheme registration, SSH/SFTP interoperability, or guest runtime behavior.


## 9. Backend contract exercised with a deterministic fake

A test-only fake backend now exercises the `RemoteFileSystem` contract rather than merely compiling its method signatures. It verifies:
- explicit-offset reads and writes, including sparse zero-fill behavior;
- access-mode enforcement;
- handle invalidation after close;
- exclusive-create collision handling.

Basic Testing run #187 completed successfully against
`203b517689d2dc3c3c82aab58288b430565cfede`:
- patch hygiene and shell automation passed;
- Rust formatting passed;
- all 22 workspace library tests passed.

The fake backend is test infrastructure, not a production SFTP implementation. The core still has no Redox scheme daemon and no SSH transport.


## 10. Exact SchemeSync adapter contract and directory enumeration

The tagged redox-scheme 0.12.0 source was inspected directly, rather than relying only on the RedoxFS call sites.

- SchemeSync::scheme_root(&mut self) -> Result<usize> returns the provider's root resource ID. The SFTP provider should use this root to enumerate configured profiles locally; it must not initiate network traffic merely because the scheme root is opened.
- SchemeSync::openat(&mut self, fd, path, flags, fcntl_flags, ctx) -> Result<OpenResult> receives path-open flags and descriptor flags separately. A successful resource opened by this provider is returned as OpenResult::ThisScheme { number, flags }; returning an unrelated scheme descriptor would be the wrong ownership model.
- Socket::create() opens /scheme/namespace/scheme-creation-cap and creates the scheme socket. Registration therefore depends on the process having that capability.
- register_sync_scheme() calls scheme_root(), creates the scheme capability from the socket, obtains the current namespace, and registers the name there. The path /scheme/sftp/... becomes available only in that namespace.
- read and write receive explicit u64 offsets. The adapter must preserve them rather than emulate a mutable stream cursor.
- getdents receives an opaque u64 offset. SFTP READDIR is response-sequence based, so the adapter needs a stable per-open directory snapshot and an index/cookie mapping. It must not restart the remote listing for every call.
- on_close is a notification callback, not a fallible close syscall. Backend close errors can be logged/recorded, but cannot be returned to the process that closed the descriptor.

### Defaults that must be overridden deliberately

The trait's default methods are not uniformly fail-closed. In particular, fsync defaults to Ok(()), which would report success without requesting any remote durability operation. The SFTP adapter must override it and either invoke a supported server extension or return an explicit unsupported/durability error. The default fevent reports an empty event set; this is not a substitute for a real readiness model. Unsupported metadata, mapping, ownership, permission and link operations should likewise be overridden where needed to return deliberate errno values.

### Core implementation slice

crates/orun-sftp-core now provides:

- deterministic lexical enumeration of configured profile names for the scheme root;
- DirectorySnapshot, an immutable validated listing with stable index cookies and bounded pages;
- filtering of server-supplied . and .. entries so the adapter can synthesize the local directory entries consistently;
- rejection of empty names, NUL bytes, slash-containing names and duplicate names;
- tests for stable pagination, end-of-directory behaviour, invalid cookies, malformed/duplicate names and deterministic profile ordering.

Basic Testing run #194 passed against commit d22696ace716bfb8efb3b179aa8d946f33410a5f:
- patch hygiene and shell automation passed;
- cargo fmt --all -- --check passed;
- cargo test --workspace --lib passed: 27 tests.

This remains host-side contract validation. It does not yet compile a Redox-target daemon, register a scheme in a guest, or perform SSH/SFTP I/O.


## 11. Shared file/directory resource identity

The core handle table now stores a tagged resource record rather than assuming every open descriptor is a file:

- File records retain the profile, remote path, backend handle, access mode and append policy.
- Directory records retain the profile, remote path and immutable DirectorySnapshot used for getdents.
- Both resource kinds allocate from the same monotonic identifier sequence. A directory handle cannot alias a file handle.
- File-only and directory-only lookups reject the wrong resource kind explicitly. A failed wrong-kind removal leaves the original resource intact.
- A generic remove_resource path is available to the eventual on_close handler so it can release either kind.

Basic Testing run #197 passed against commit `40bcaad165f91f8287b33b9ac946833d71af1ddf`:
- patch hygiene and shell automation passed;
- Rust formatting passed;
- all 28 workspace library tests passed.

This advances the adapter's resource model, but it is still not the Redox provider itself. The next implementation boundary must connect these tested resource records to the actual SchemeSync callbacks and Redox dirent buffer semantics, after confirming the target ABI and runtime constraints.


## 12. Native SchemeSync adapter implementation

The first native adapter now exists in `crates/orun-sftp-redox`. It is a separate Cargo package, excluded from the stable host workspace because the pinned `redox-scheme 0.12.0` crate uses a nightly-only feature. Its direct Redox dependencies are exact-version pins:

- `redox-scheme = 0.12.0`
- `redox_syscall = 0.9.5`

The package implements `SchemeSync` and includes a `serve(SftpScheme)` entry point which:

1. creates a Redox scheme socket through `Socket::create()`;
2. registers the name `sftp` in the current namespace using `register_sync_scheme()`;
3. services scheme requests through `CallRequest::handle_sync()`;
4. handles close/detach notifications and explicitly rejects unsupported descriptor passing.

The adapter is backend-injected. `SftpScheme::add_profile` binds one `RemoteFileSystem` implementation to each configured profile. This isolates scheme semantics from the still-unselected SSH/SFTP transport. No host filesystem API is used.

### Implemented operations

- Scheme root is resource ID zero and enumerates profile names locally without network I/O.
- `openat` resolves profile-root and directory-relative paths, rejects traversal, opens remote files and directories, supports create/exclusive/truncate/append flags, and creates directories using the Redox directory-create open flags.
- `read` and `write` preserve explicit offsets, enforce access mode, and implement append by obtaining the current remote size.
- `fsize`, `fpath`, `fstat`, and `inode` expose remote resource metadata and stable synthetic inode identities.
- `getdents` serializes the pinned Redox `DirentBuf` format from immutable snapshots, preserving the opaque offset cookie and accepting partial results when a subsequent variable-length entry no longer fits.
- `unlinkat`, `frenameat`, `ftruncate`, `fsync`, and `on_close` delegate to the profile backend. `fsync` does not inherit the trait's false-success default: the backend must explicitly report success or unsupported durability.
- Unsupported operations retain explicit unsupported errors from the provider trait; descriptor passing is not enabled.

### Adapter tests and CI

A dedicated nightly workflow compiles and tests this package against the exact `redox-scheme 0.12.0` and `redox_syscall 0.9.5` API. It exercises:

- local profile-root enumeration;
- openat relative to an already-open remote directory;
- traversal rejection;
- directory creation through Redox open flags;
- Redox dirent serialization and opaque directory offsets;
- backend handle cleanup and scheme-resource invalidation on close.

The first successful adapter test run was Basic Testing-independent workflow run #12, against commit `52e7639fd2ed33eba5813c05e6c6306d9687a1fe`: all 5 adapter tests passed. Basic Testing run #219 against the same commit passed formatting and all 31 core library tests.

### Explicit remaining gaps

This is a compiled, tested host-side SchemeSync adapter, not yet a functioning SFTP mount in a Redox guest:

- There is no production SSH/SFTP backend or executable configuration loader yet. The caller must inject a backend for each profile.
- The dedicated workflow compiles and tests on Linux with nightly Rust; it does not cross-compile for `x86_64-unknown-redox`, build an Ọ̀run image, register the scheme in a guest, or exercise real Redox syscalls.
- The exact kernel commit used by the image build remains unpinned, as described in section 5.
- Remote symlink confinement, strict host-key verification, credentials, TCP/DNS, entropy and crypto compatibility remain transport gates.
- Metadata fields unavailable through the current backend contract (notably remote ownership and timestamps) are not fabricated as authoritative values; the adapter currently supplies conservative synthetic stat fields.

The next gates are therefore target compilation and guest registration, followed by a real outbound SFTP backend. Do not mark WS-10 complete or ADR-0002 accepted until those gates and end-to-end interoperability tests pass.


## 13. First successful Redox target cross-compilation

The dedicated adapter workflow now goes beyond host API compilation. It installs nightly Rust plus `rust-src`, runs the adapter's host-side contract tests, then executes:

```sh
cargo +nightly check -Z build-std=std,panic_abort \
  --manifest-path crates/orun-sftp-redox/Cargo.toml \
  --target x86_64-unknown-redox
```

Run #15 completed successfully against commit `fa1427a4732de1beabbc44845100151a95188b77`:

- all 7 adapter tests passed;
- `x86_64-unknown-redox` cross-compilation passed;
- Basic Testing #227 passed patch hygiene, shell automation, formatting and all 31 core library tests.

This is meaningful target-compatibility evidence for the adapter and its pinned dependency graph. It is still a `cargo check`, not a linked executable or a guest boot. No SSH/SFTP transport is present yet, so this does not demonstrate a remote connection or usable mounted filesystem.


## 14. Root and directory-open flag hardening

The adapter now rejects write, create, truncate, exclusive-create and append modes on the synthetic scheme root. It also rejects writable creation of a remote directory rather than silently weakening the requested access mode.

Dedicated adapter workflow run #17 passed against commit `6f1079690cb787fc39e5b6a65259965f3e9f18c8`:
- all 8 adapter tests passed;
- `x86_64-unknown-redox` cross-compilation passed.

Basic Testing run #232 passed against the source commit: formatting, patch hygiene, shell automation and all 31 core tests passed. The adapter workflow is the authoritative validation for the 8 current adapter tests and Redox target check.


## 15. Fail-closed flag validation and operation coverage

The adapter now rejects unimplemented open flags (including symlink-following controls it cannot yet honour) and unsupported descriptor flags rather than silently discarding them. The supported initial flag set is deliberately narrow: access mode, create, exclusive-create, truncate, append and directory.

The adapter regression suite now also exercises remote rename, unlink, truncate and stat, in addition to append-at-EOF, sync delegation, file/directory error distinctions, directory creation, relative path resolution, root enumeration and close cleanup.

Dedicated workflow #19 passed against commit `54f69d093bff0e1a004b0a26a322ed838eef6487`:
- all 10 adapter tests passed;
- `x86_64-unknown-redox` cross-compilation passed.

Basic Testing #239 passed patch hygiene, shell automation, formatting and all 31 core library tests.


## 16. Open-file metadata must use SFTP handle identity

A semantic audit found that the adapter's fstat and file fsize path was querying metadata by the pathname retained at open time. That is incorrect after a successful rename: an open SFTP handle identifies the opened object, while its former pathname no longer resolves. It also creates a race between pathname metadata lookup and operations on the open handle.

The backend contract now distinguishes:
- metadata(path): path-based STAT/LSTAT-style lookup, used for path resolution and directory resources;
- metadata_handle(handle): handle-based FSTAT-style lookup, used for open file fstat and fsize.

The adapter's metadata_for_resource now uses the backend handle for files and retains path metadata for directories. Both deterministic fake backends implement the new operation. Their rename fixtures update the path associated with existing handles, modelling the continued identity of an open file across rename.

A regression was added to the adapter's rename/stat test: open a file, rename it through the scheme, then verify fsize and fstat still succeed on the original open descriptor before unlinking the renamed path. This test is specifically intended to catch a regression to pathname-based metadata.

Validation completed against branch head `d4a6d31922155e9630f62bd48059470285209aa5` (the documentation-only descendants do not alter code): adapter workflow #25 passed all 10 adapter tests and the `x86_64-unknown-redox` cross-check; Basic Testing #247 passed formatting, hygiene, shell automation and all 31 core tests. The intermediate failures were useful: #24 exposed a missing clone and removed test-only flag imports; #244 caught formatting. Both were corrected before the green runs.


## 17. Redox TCP and DNS substrate: source evidence, not yet a transport pass

The current Redox libc mirror provides direct evidence that the OS exposes outbound TCP through the userspace networking scheme:

- In [relibc's Redox socket backend](https://github.com/redox-os/relibc/blob/master/src/platform/redox/socket.rs), AF_INET/SOCK_STREAM opens `/scheme/tcp`; connect duplicates the socket with an IPv4-address-and-port path. This is a native Redox scheme interface, not a Linux socket implementation.
- The same backend maps AF_INET/SOCK_DGRAM to `/scheme/udp`.
- [relibc's Redox netdb backend](https://github.com/redox-os/relibc/blob/master/src/header/netdb/redox.rs) reads the configured DNS server from `/etc/net/dns`. Name resolution therefore has a concrete Redox configuration dependency.
- These are source-level findings in the current public mirror. They do not prove that the exact Ọ̀run guest image starts the network stack, has a configured interface/DNS server, or supports the precise Rust standard-library/Tokio APIs required by a selected client.

Transport-selection consequence: do not treat “Redox has TCP” as equivalent to “Tokio + russh works on the target.” The next gate should be a small, isolated target probe that exercises `std::net::TcpStream`, `ToSocketAddrs`, bounded connect/read/write timeouts, and the entropy/crypto dependency selected by the SSH implementation. Only after that probe compiles and runs in a guest should the SSH client be selected. No inbound socket/listener is required by this client-only design.


## 18. Candidate SSH/SFTP stack and entropy path

Further source inspection strengthens the Redox platform case:

- relibc's Redox socket backend creates IPv4 stream sockets by opening `/scheme/tcp`, then connects by duplicating the descriptor with the peer address and port.
- relibc's Redox DNS backend reads `/etc/net/dns`.
- relibc implements libc `getrandom()` by reading from `/scheme/rand`, with blocking and non-blocking descriptors cached separately. The current getrandom crate's Redox backend calls libc `getrandom()`. This establishes a concrete entropy-provider path in the current source mirrors; it does not prove that the exact guest image has its random scheme running and ready at daemon startup.

The isolated compatibility probe now pins the candidate high-level crates:
- `russh = 0.66.1`, with default features disabled and the pure-Rust `ring` crypto backend enabled;
- `russh-sftp = 4.0.0`;
- `getrandom = 0.4.4`;
- Tokio with networking, runtime, timer, synchronization and I/O utility features.

The probe deliberately performs no network connection and opens no listener. It compile-checks:
- `std::net::ToSocketAddrs` and `TcpStream::connect_timeout`;
- TCP read/write deadlines;
- Tokio TCP and timer APIs used by Russh;
- secure random byte acquisition;
- the Russh client configuration and SFTP raw-session type surfaces.

This is a candidate stack, not an accepted transport decision. The target compile must pass first; then a guest test must prove TCP connectivity, DNS resolution and entropy readiness in the actual Ọ̀run image. Host-key verification must be implemented with an explicit known-host trust store and tests for unknown/changed keys before any real connection is accepted. The scheme daemon will instantiate only the SSH client and SFTP client APIs; no server or listener code is to be integrated.

Probe workflow #27 passed against code commit `82a3e97ab483bb2f62de4544b64dc8309567875f` (the subsequent documentation-only commits do not alter the probe): adapter tests passed (10/10), adapter Redox cross-compilation passed, and the full candidate SSH/SFTP dependency graph cross-compiled for `x86_64-unknown-redox`. The probe compiled `russh 0.66.1`, `russh-sftp 4.0.0`, Tokio 1.54.2, mio 1.2.6, ring 0.17.14, getrandom 0.4.4 and the transitive getrandom 0.2.17 backend. This establishes target compilation of the chosen candidate stack and its TCP/DNS/entropy/crypto API surfaces; it does not establish guest runtime behavior or successful SFTP interoperability. The initial #26 failure was a packaging-boundary error (the standalone probe needed its own empty `[workspace]` declaration), corrected before #27.


The inspected Russh 0.66.1 client Handler contract has a fail-closed default: `check_server_key` returns `Ok(false)`, and the client aborts key exchange when the callback rejects the server key. This is preferable to the earlier WIP recipe's accept-all example, but it is not a known-hosts implementation. Production code must override the callback to compare the presented key against the configured trust store and must test unknown and changed keys.


## 19. Initial Russh backend and daemon integration

The candidate transport has now been used to implement an initial `RemoteFileSystem` backend in `crates/orun-sftp-russh`:

- Uses Russh's client API and russh-sftp's raw SFTP v3 session API, not the higher-level `File::sync_all` helper. The latter can report success when the fsync extension is absent; the backend instead checks the negotiated `fsync@openssh.com` v1 extension and returns Unsupported when it is unavailable.
- Pins the host's OpenSSH public-key material per profile. OpenSSH comment metadata is deliberately ignored during key comparison; host certificates are rejected until a CA trust model exists.
- Password authentication is implemented. Private-key authentication is not yet implemented.
- Implements remote file open/read/write/close, handle FSTAT, directory snapshots, mkdir/rmdir, remove, rename, FSETSTAT length changes and conditional fsync.
- Maps SFTP EOF to a successful zero-byte read and caps individual read/write requests at 32 KiB.
- Uses LSTAT to determine path existence (REALPATH can normalize a nonexistent leaf on some servers). Remote-root checks resolve existing paths and canonicalize parents for new paths. This is not a substitute for a server-side chroot: SFTP has no atomic openat-style operation, so a remote symlink/rename race remains between validation and the subsequent request.
- Bridges the synchronous scheme backend to a per-profile current-thread Tokio runtime. This is correct for the current sequential request loop but does not provide parallel request throughput.

A chrooted OpenSSH SFTP server was added to CI. The backend integration step passed on branch code commit `5656557f16ff979895a065659868176e5042a499`:
- file create, write, read, handle FSTAT, truncate, conditional fsync, close and rename;
- directory listing, mkdir and rmdir;
- rejection of a path outside the configured remote root;
- rejection of an unpinned server host key;
- rejection of an invalid password after host-key verification.

The adapter host tests and Redox target check also passed in that run. The subsequent backend target check was initially blocked by an obsolete direct type-reference in the probe crate; the reference was removed because the probe now depends directly on the backend crate. WS-10 workflow #61 then passed end-to-end: host adapter tests, live OpenSSH integration, pinned Redox patch validation, adapter cross-compilation, backend target type-check and daemon target type-check. The resolved daemon and probe lockfiles were also emitted and committed.

A runnable scheme daemon now exists at `crates/orun-sftp-daemon`. It reads a TOML profile file (default `/etc/orun/sftp.toml`), obtains passwords from owner-private runtime secret files (mode 0600 or stricter), pins host keys, connects configured profiles, and registers the local `sftp` scheme. It rejects secret-file symlinks, non-regular files, group/other-accessible files, empty files and files larger than 4096 bytes. An example configuration is at `config/orun-sftp.example.toml`.

The CI probe remains a type-check, not a linked guest executable. An attempted `cargo build` using build-std alone reached the linker but failed because the workflow runner has no Redox cross-linker/sysroot configured; it incorrectly fell back to the host linker. Actual binary linking and guest boot must therefore use the repository's Redox cookbook/toolchain path, not plain build-std alone. No claim of a working guest mount is made yet.


## 20. Redox image package integration

The pinned desktop image now receives the daemon through `patches/redox/0002-orun-sftp-daemon-package.patch`:

- adds `orun-sftp-daemon` to the pinned desktop package set and adds `sftp` to the unprivileged user's allowed scheme namespace;
- adds a cookbook recipe that fetches the Ọ̀run source at commit `5dcd17f8e5e7c6489b8604a3bebf5cf5ae0085d7`; this source pin includes the current private-secret-file daemon and matching guest test configuration;
- builds the standalone daemon package through the Redox cookbook Cargo environment with its committed `Cargo.lock`;
- installs the daemon binary and an example profile file.

`scripts/redox/prepare.sh` now applies all ordered patches in `patches/redox/`, reversing already-applied patches before a clean re-prepare. `scripts/redox/check-patches.sh` clones the exact pinned Redox source and checks/applies the patch set; the WS-10 workflow passed this check.

The Build Redox workflow now runs automatically for relevant WS-10 changes. It builds the image, then runs the existing QEMU boot verification with two additional guest assertions: `/usr/bin/orun-sftp-daemon` and `/etc/orun/sftp.toml.example` must exist. The current build run #6 is in progress. This boot check uses networking disabled; it proves package presence and guest boot, not a live SFTP mount. A subsequent guest-network test must connect to a controlled OpenSSH server through QEMU user networking and exercise file I/O through the registered scheme.


A separate guest-network integration harness is now staged under `tests/redox/`. Once the image containing the user-scheme allowlist change has built successfully, its workflow will boot that image with QEMU user networking, run a chrooted OpenSSH server on the host, launch the daemon in the guest, and exercise remote listing, read, write, rename, unlink, mkdir and rmdir through `/scheme/sftp/archive`. It also verifies the resulting file on the host side. This harness has not yet been run; it is deliberately gated on a successful image build.


## 21. Cookbook Cargo recipe contract — resolved

The initial custom recipe draft used an ineffective package-path variable. The pinned Cookbook helper consumes the active `COOKBOOK_SOURCE` directory, so the current recipe selects the standalone daemon package by extending that source directory to `crates/orun-sftp-daemon` before invoking `cookbook_cargo`.

The active guard in `scripts/redox/check-patches.sh` requires this source-directory selection, rejects the obsolete `PACKAGE_PATH` override, verifies packaged libssh2/OpenSSL linkage, and applies the ordered patch set to the pinned Redox source. This issue is resolved in the current recipe; patch-application and package-build workflows remain the authoritative checks.

## 22. Current implementation status and acceptance gate — 2026-12-18

The production implementation is the libssh2 line, not the historical Russh prototype:

- Redox provider: synchronous `redox-scheme 0.12.0` / `redox_syscall 0.9.5` adapter.
- SSH/SFTP transport: libssh2 through the Rust `ssh2` bindings, linked to the Cookbook-packaged libssh2 and OpenSSL.
- Trust: exact pinned OpenSSH public-key material; changed/unknown keys and host certificates are rejected.
- Authentication: password loaded from a protected runtime secret file; no password environment variable, command-line secret or embedded credential.
- Scope: outbound SFTP client only; no listener, server or local filesystem export.

Host acceptance has established:
- adapter tests pass, including open flags, creation modes, handle metadata, confined dirfd-relative rename, ordinary replacement, `RENAME_NOREPLACE`, and the Redox two-descriptor `Frenameat` standard-call translation;
- the chrooted OpenSSH contract passes file/directory operations, creation modes, root confinement, dangling-symlink metadata, wrong-host-key and invalid-password rejection, append, no-replace rename and POSIX replacement;
- nonblocking libssh2 extension I/O preserves partial progress across `WouldBlock` and `Interrupted`;
- the adapter cross-compiles for `x86_64-unknown-redox`;
- daemon configuration and secret-file tests pass.

The latest completed guest run [#50333754759](https://github.com/zharia/orun/actions/runs/50333754759) passed package installation, wrong-host-key rejection, TCP reachability, authentication, SFTP initialisation, scheme registration, listing, confinement, dangling-link handling, host read and guest write/read-back. It failed at remote rename with `EINVAL`; truncate, append, unlink, mkdir and rmdir were not reached.

The source-level cause is confirmed: relibc sends `Frenameat` as a two-descriptor `StdFsCall`, but redox-scheme 0.12.0's default translator handles multi-descriptor `Relpathat` only and rejects `Frenameat` with `EINVAL` before invoking the scheme handler. The adapter now overrides `translate_std_fs_call`, validates and decodes the two-ID NUL-separated path payload, and delegates to the existing confined rename handler. A regression test covers the exact ABI call with an open directory handle and relative names. Hard-link `Flinkat` requests are explicitly unsupported with `EOPNOTSUPP`.

The correction is committed on main. The complete host-side correction batch is green: WS-10 adapter/host acceptance [#50340235556](https://github.com/zharia/orun/actions/runs/50340235556) and follow-up adapter validation [#50340469788](https://github.com/zharia/orun/actions/runs/50340469788) passed adapter tests, the Redox target cross-compile and the chrooted OpenSSH contract; Basic Testing [#50340874001](https://github.com/zharia/orun/actions/runs/50340874001), Integration Testing [#50340235475](https://github.com/zharia/orun/actions/runs/50340235475), and Engineering Acceptance [#50340747757](https://github.com/zharia/orun/actions/runs/50340747757) passed. The final consolidated guest acceptance is now running as [#50341183777](https://github.com/zharia/orun/actions/runs/50341183777). It is using the cached Redox build and the 30-minute bounded workflow; no further guest run will be launched for individual operations. It covers the complete remaining filesystem contract. The guest workflow remains bounded to 30 minutes and does not run on ordinary code pushes. No guest acceptance is claimed until the final evidence artifact confirms every operation.
