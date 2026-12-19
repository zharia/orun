# Redox SFTP Client Scheme

- Status: Implemented; host and Redox-target gates pass; live guest filesystem acceptance is running against the published, checksum-verified image
- Workstream: WS-10
- Scope: outbound SFTP client and local Redox scheme only

## 1. Purpose

Provide Redox applications with file-like access to directories on remote SSH/SFTP servers. A userspace daemon initiates outbound SSH connections and implements a Redox userspace scheme. Applications interact with remote objects using ordinary Redox file operations.

This component is a client. It does not accept inbound SSH connections and does not serve any local path, directory, file, or filesystem to another machine.

## 2. Redox scheme and local access model

Redox exposes filesystems through named userspace schemes. The current upstream scheme-provider implementation used by RedoxFS is the `redox-scheme` crate, with a `SchemeSync` or `SchemeAsync` implementation registered into the process namespace. The reference RedoxFS source uses `Socket::create()` and `register_sync_scheme()`; the latter registers a scheme capability into the current namespace. This is not Linux `mount(2)` or FUSE.

The intended scheme name is `sftp`. Applications access it through Redox's scheme path:

```text
/scheme/sftp/<profile>/<remote-path>
```

The scheme daemon owns the `sftp` name and dispatches the first path component as a configured profile. A profile identifies one remote endpoint, authentication source, host-key trust policy and remote root. Credentials MUST NOT appear in the path. The remote path is relative to that configured root.

The userspace adapter uses `redox-scheme 0.12.0`, `redox_syscall 0.9.5` and `libredox 0.1.25`. The previous guest image embedded kernel revision `260f55f076d2fe62c03ec30c1378ca7546336c73`, which lacked the standard filesystem calls `Frenameat = 15` and `Flinkat = 16`; the kernel rejected rename before scheme dispatch. The kernel recipe is now pinned to `24b4775f12f23b2fe3b86c31085fa1cc8edec52a`. Build evidence must record this exact revision, and the guest pipeline rejects legacy images without matching provenance. The corrected image build and follow-up are tracked in [#50344650215](https://github.com/zharia/orun/actions/runs/50344650215) and [#50349038770](https://github.com/zharia/orun/actions/runs/50349038770).

Do not assume a conventional POSIX mountpoint or invent a URI alias such as `sftp:`. A user-visible directory alias is a separate namespace/path-routing feature and is not part of the initial scheme implementation. Do not modify the default filesystem scheme.

## 3. Component boundary

The daemon comprises:
- Redox scheme adapter: translates kernel-delivered scheme requests into filesystem operations.
- SFTP filesystem layer: maps remote paths, open handles, directory cursors and metadata.
- SSH transport/client: encrypted transport, server authentication and SFTP subsystem channel.
- Configuration/trust provider: endpoint profiles, credentials and known-host keys.

Keep the scheme adapter independent of the SSH implementation. The provider API is pinned to `redox-scheme 0.12.0`, `redox_syscall 0.9.5` and `libredox 0.1.25`; the kernel recipe pin is `24b4775f12f23b2fe3b86c31085fa1cc8edec52a`. The production transport is libssh2 through the Rust `ssh2` bindings. The target package links the Redox Cookbook's packaged libssh2 1.10.0 and OpenSSL 3; the complete live guest filesystem contract remains pending.

## 4. Filesystem contract

The initial compatibility target is the SFTP v3 operation model, subject to the selected library and remote-server interoperability tests.

Required operations:
- Open and close remote file handles.
- Read and write at explicit offsets; preserve short-read and short-write semantics.
- Create and open existing files with correct create/exclusive/truncate/append handling and preserve Redox's low-twelve-bit POSIX creation mode.
- Enumerate directories with stable per-open iteration state; return end-of-directory distinctly.
- Stat/lstat and expose remote metadata using Redox-compatible stat fields.
- Create and remove files; create and remove directories.
- Rename within the configured remote root; handle overwrite semantics explicitly.
- Flush/sync where the protocol and server provide meaningful guarantees.

Unsupported operations MUST return a deliberate, stable error (for example, operation-not-supported), not silently succeed. Map SFTP status codes to the closest Redox errno consistently. Preserve distinctions among missing path, permission denied, already exists, not-a-directory, is-a-directory, invalid path, quota/storage failure, and transport failure.

Remote ownership and mode bits are server-reported metadata. The client MUST NOT imply that changing local uid/gid changes remote server ownership. chmod/chown support is capability-dependent and must be explicit.

## 5. Handles, concurrency and consistency

Each open file and directory receives a monotonic opaque scheme handle bound to its remote SFTP handle and the lifetime of the profile's single SSH/SFTP session. Reject stale, closed and unknown handles. Closing a handle releases the corresponding remote handle best-effort. The initial release has no in-process reconnect: a profile session is never silently replaced, so a dropped session leaves its handles unusable and recovery requires daemon restart. If in-process reconnect is introduced later, it must add an explicit connection-generation token and reject every handle from the prior generation.

Do not assume that SFTP provides POSIX local-filesystem consistency, advisory locks, atomic cross-server transactions, or durable fsync semantics. Document the actual guarantees. Rename is atomic only to the extent guaranteed by the server and protocol implementation.

The initial implementation uses one authenticated SSH/SFTP session per profile and synchronous serial request dispatch. It does not claim concurrent channel multiplexing or automatic reconnect. Connection, authentication and operation waits, packet sizes, open handles and directory buffers must remain bounded. A slow peer can delay other operations while a request is in flight; this is an explicit initial limitation, not an unimplemented concurrency guarantee.

## 6. Security

- Verify server host keys against an explicit known-hosts/trust store. Verification is enabled by default.
- Do not use insecure trust-on-first-use or a permissive accept-all verifier as a default.
- Fail closed when the host key is unknown or changed. Any explicit enrollment workflow must be an operator action that displays the key fingerprint and requires confirmation.
- Support non-interactive authentication suitable for a daemon. Private keys and passwords are supplied at runtime from protected configuration/secret storage, never compiled into binaries or disk images.
- Never log passwords, private-key material, authentication payloads or secret configuration.
- Do not put credentials in scheme paths, process arguments, diagnostic output or ordinary environment variables.
- The initial daemon reads passwords from a regular, non-symlink secret file that is not group/other accessible; it rejects empty or oversized secret files.
- Constrain every resolved remote path to the profile's configured root. Reject traversal and verify symlink handling so a remote symlink cannot escape the configured root.
- Bound connection, authentication, operation and idle timeouts; cap packet sizes, directory response sizes, outstanding requests and open handles.
- Treat remote filenames and metadata as untrusted input. Handle non-UTF-8 names according to Redox's path representation without lossy collisions.

## 7. Failure behaviour

A dropped connection leaves the profile's session unavailable. Do not silently replay non-idempotent writes or mutations after an ambiguous transport failure. Return a deterministic I/O/connection error to affected operations; no automatic retry/reconnect is attempted after a terminal transport error. Recovery in the initial release is daemon restart. Any future in-process reconnect must establish a new connection generation, and old handles must never be reused against it.

Authentication failure, host-key mismatch, remote permission failure, missing files and transport loss must remain distinguishable in logs/diagnostics without disclosing secrets.

## 8. Configuration and lifecycle

Profiles should declare:
- profile name;
- host and port;
- remote root;
- username;
- authentication source reference (currently a private runtime password file, owned by the daemon user and mode 0600 or stricter);
- known-hosts/trust source (currently an explicitly pinned OpenSSH public-key line);
- connection and operation timeout policy;
- concurrency/resource limits.

No profile is mounted automatically unless explicitly configured. The daemon must fail startup clearly for malformed configuration and must not weaken host verification to recover.

The daemon is optional and must not be part of the minimum Redox boot dependency chain. Its absence or failure must not prevent local filesystem operation or boot.

## 9. Testing and acceptance

1. Unit-test path normalization, root confinement, SFTP status mapping, handle lifecycle and directory iteration.
2. Protocol-test against a deterministic SFTP test server for open/read/write/create/truncate/stat/readdir/rename/remove and failure cases.
3. Test host-key acceptance, unknown-key rejection and changed-key rejection.
4. Inject terminal transport failure during reads/writes; assert deterministic disconnection and no replay of possibly-partial non-idempotent writes. In-process reconnect-generation tests are deferred until reconnect is implemented.
5. Cross-compile the daemon and dependencies for the pinned Redox target.
6. In a Redox guest, start the daemon, access a test server through the local SFTP scheme, and demonstrate read/write/list/stat/rename/remove from ordinary Redox tools or a small client.
7. Verify no inbound SSH listener is created and no local filesystem is exposed remotely.
8. Verify the normal Redox build/boot path works with the SFTP component omitted.

## 10. Explicit non-goals

- SFTP server or inbound SSH service.
- Exporting local Redox filesystems or directories to remote clients.
- Host-to-guest shared folders.
- Database-backed storage of remote file contents.
- New SSH cryptographic primitives or bespoke cryptography.
- Replacing Redox's local filesystem.
- Claiming POSIX filesystem semantics where SFTP does not provide them.

## 11. Current validation and open acceptance gates

Host-side OpenSSH interoperability, adapter filesystem tests, Cookbook patch validation, Redox-target compilation and daemon configuration/secret tests pass. A prior guest run demonstrated package installation, wrong-host-key rejection, TCP reachability, SSH authentication, SFTP initialisation, scheme registration, directory listing, symlink confinement, dangling-link handling, host-file reading and guest write/read-back. Those results predate the currently published kernel-compatible baseline and do not substitute for the current consolidated guest acceptance. The first complete guest run failed at rename because the embedded kernel did not define Frenameat/Flinkat; this is an image/kernel ABI defect, not an adapter handler failure.

The guest verifier now retains per-operation JSON and continues after failures. The next consolidated run against the provenance-verified kernel image must pass:
- absolute and relative remote rename, followed by read-back;
- truncate of an existing file;
- append with preserved write order;
- unlink with absence verification;
- mkdir and rmdir with absence verification;
- all previously passing installation, authentication, listing, read/write and confinement checks.

The image build must succeed and its evidence must record kernel revision `24b4775f12f23b2fe3b86c31085fa1cc8edec52a` before the guest workflow may select it. WS-10 remains open until every assertion passes in one unmodified guest run.



## 12. Implementation inventory and operational contract

The implementation is split into four crates:

- orun-sftp-core: transport-neutral profile, path, handle and filesystem contracts.
- orun-sftp-libssh2: blocking libssh2 SSH transport and SFTP v3 backend.
- orun-sftp-redox: Redox SchemeSync adapter and service loop.
- orun-sftp-daemon: configuration loading, secret handling, outbound profile connection and scheme registration.

The daemon loads TOML configuration and connects each profile before registering the scheme. A profile is registered only after TCP connection, pinned host-key verification, password authentication, SFTP subsystem startup, SFTP INIT/VERSION exchange and remote-root canonicalisation have succeeded.

Each profile contains host, port, username, password_file, host_key, remote_root, connect_timeout_secs and request_timeout_secs. The defaults are port 22, a 10-second connect timeout and a 15-second request timeout. The host_key is the complete OpenSSH public-key line pinned for the profile. Password secrets are opened with O_NOFOLLOW, must be regular files owned by the daemon's effective UID, must be private to that owner (mode 0600 or stricter), and must contain between 1 and 4096 bytes. Secrets are not accepted in TOML and are not logged.

The backend uses the blocking libssh2 API through the Rust ssh2 bindings. It does not create a Tokio runtime or depend on Russh's asynchronous session driver. It links against the Redox Cookbook's packaged libssh2 1.10.0 and OpenSSL 3 libraries. Host-key verification compares the complete SSH public-key wire blob; host certificates are rejected.

SFTP v3 read and write payloads are capped at 32 KiB per packet. Directory resources retain a validated snapshot so Redox getdents offsets remain stable across pages. The initial adapter dispatches requests synchronously and serially per profile; it does not claim concurrent channel multiplexing or automatic reconnect. A slow remote peer can delay other operations while one request is in flight.

The authoritative guest workflow is [WS-10 Redox guest SFTP integration](https://github.com/zharia/orun/actions/workflows/ws10-redox-sftp-guest.yml). It selects only a successful image with matching source configuration and kernel provenance, verifies the image checksum, builds the daemon package against the pinned Redox checkout, publishes the signed package repository, serves it over QEMU user networking, prepares a chrooted OpenSSH server with correct and deliberately incorrect host keys, installs the package in the guest and preserves guest/daemon/SSH/package-server diagnostics. It runs after a successful explicitly dispatched image build, by manual dispatch, or by changing only `tests/redox/ws10-guest-acceptance-trigger`. Ordinary source pushes do not start guest QEMU. The guest workflow consumes the published disk image; it must not invoke `scripts/redox/build.sh` or `make all`.

Operational references:

- [WS-10 implementation issue](https://github.com/zharia/orun/issues/5)
- [Guest verifier](../../../tests/redox/verify-sftp-guest.py)
- [Package repository staging helper](../../../scripts/redox/update-sftp-image.sh)
- [Pinned Redox build configuration](../../../config/redox.env)

## 13. Current execution status

The previous guest image used kernel revision 260f55f076d2fe62c03ec30c1378ca7546336c73, which predates Frenameat = 15 and Flinkat = 16. The kernel rejected rename before the userspace scheme was invoked. The kernel source pin is now 24b4775f12f23b2fe3b86c31085fa1cc8edec52a, and the adapter-level workaround has been removed.

The first corrected image build, [#50344650215](https://github.com/zharia/orun/actions/runs/50344650215), reached its original 30-minute limit during the cold toolchain build and produced no disk image. Its base-container export succeeded, but the source/build cache save failed because sccache files changed while the cache archive was being created. The extended 210-minute build, [#50349038770](https://github.com/zharia/orun/actions/runs/50349038770), found no compatible cache and is rebuilding the container/toolchain from a cold start. The cache workflow now excludes the mutable sccache directory so future partial snapshots remain stable. The guest resolver rejects legacy images unless their evidence records the exact kernel revision. The independent guest verifier also handles either a direct login prompt or the interactive UEFI selector before running the full filesystem matrix.

Host/adapter acceptance, Basic Testing and Integration Testing pass. WS-10 remains open until one consolidated run against the provenance-verified image passes rename, truncate, append, unlink, mkdir/rmdir and all previously passing authentication, confinement, listing and read/write checks.

## Historical execution status — 2026-12-19 00:47 UTC

The historical run IDs above document diagnosis and prior attempts; the current live state is maintained in [docs/EXECUTION_STATUS.md](../../EXECUTION_STATUS.md). Build Redox [#50415412713](https://github.com/zharia/orun/actions/runs/50415412713) is active after a cold-cache miss. The installer-GUI workspace boundary is corrected. The prior cache archive was 11.8 GB, above GitHub's default 10 GB repository allowance; the compact cache policy excludes the base OCI archive, final disk image, host Cargo registries and sccache, and makes Build Redox the sole cache writer. Consolidated pinned-container/provenance build [#50423253019](https://github.com/zharia/orun/actions/runs/50423253019) is pending. Basic [#50423286778](https://github.com/zharia/orun/actions/runs/50423286778), Integration [#50423286815](https://github.com/zharia/orun/actions/runs/50423286815) and WS-10 host acceptance [#50423252900](https://github.com/zharia/orun/actions/runs/50423252900) passed. The QEMU boot/persistence and full SFTP guest gates remain open until a provenance-verified image exists.


## Current execution status — 2026-12-19 12:26 UTC

The current canonical execution record is [docs/EXECUTION_STATUS.md](../../EXECUTION_STATUS.md). The published baseline image is Build Redox [#50477156823](https://github.com/zharia/orun/actions/runs/50477156823), with kernel revision `24b4775f12f23b2fe3b86c31085fa1cc8edec52a` and SHA-256 `701dfc4e53060287d5362902577bb581e6349c2ba3c5d9dad54e40ee741da374`. Independent Boot Verification [#50483152360](https://github.com/zharia/orun/actions/runs/50483152360) passed login, ordinary commands, filesystem write/read and persistence across QEMU restart.

Host adapter/libssh2 acceptance [#50483902405](https://github.com/zharia/orun/actions/runs/50483902405) passed. The first consolidated guest run [#50482122384](https://github.com/zharia/orun/actions/runs/50482122384) downloaded and verified the published image but timed out after 30 minutes during SFTP package/toolchain bootstrap, before the guest matrix. Sentinel rerun [#50484386552](https://github.com/zharia/orun/actions/runs/50484386552) is active with a 120-minute timeout. It uses the same published disk image and must pass the complete filesystem/security matrix before WS-10 is accepted.

The guest source/build cache was not found by the first consumer run; the 14.8 GB producer archive is not reliably retained. The Build Redox cache manifest now excludes pinned recipe source checkouts and reports per-recipe source/target sizes, but the reduced archive size and a real consumer cache hit remain unverified until a future explicitly authorised image build. This cache issue does not cause or justify a Redox OS rebuild. The existing disk image is reused independently of the source/build cache.
