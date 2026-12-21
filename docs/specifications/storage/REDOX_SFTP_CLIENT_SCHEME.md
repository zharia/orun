# Redox SFTP Client Scheme

- Status: Core SFTP scheme host and live guest acceptance passed (22/22 checks; see `docs/WORKSTREAMS.md`). Guided profile management is in implementation; its CLI and host-key discovery are not yet guest-accepted.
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

Redox relibc may retain the process current working directory as an `O_STAT` (O_PATH-like) descriptor. Such a descriptor is metadata-only, but when its captured metadata identifies a directory it remains a valid directory capability for relative `*at` path resolution. The adapter MUST accept both ordinary directory handles and stat-only directory handles as `dirfd` values for `openat`, `unlinkat` and `frenameat`; it MUST reject file and non-directory stat handles with ENOTDIR. Do not conflate “metadata-only” with “not a directory capability”. Directory enumeration remains available only on a readdir-capable directory handle. Single-dot (`.`) path components MUST normalize to the current directory because relibc opens rename parent directories using `openat(cwd, ".", O_DIRECTORY | O_CLOEXEC)`. Dot-dot (`..`) remains rejected to preserve the configured remote-root boundary.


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

1. Unit-test path normalization, root confinement, SFTP status mapping, handle lifecycle, directory iteration, stat/lstat mapping and errno distinctions.
2. Protocol-test against a deterministic SFTP test server for open/read/write/create/truncate/stat/lstat/readdir/absolute rename/relative rename/remove and failure cases.
3. Test host-key acceptance, unknown-key rejection and changed-key rejection.
4. Inject short writes and terminal transport failures during reads/writes; assert short-write counts are preserved and possibly-partial non-idempotent writes are never replayed. In-process reconnect-generation tests are deferred until reconnect is implemented.
5. Cross-compile the daemon and dependencies for the pinned Redox target.
6. In one unmodified Redox guest, install/start the package and demonstrate authentication, scheme registration/listing, confinement, symlink handling, stat/lstat, host-to-guest read, guest-to-host write/read-back, independent absolute and relative rename with read-back/source-removal checks, truncate, ordered append, unlink, mkdir and rmdir.
7. Verify no inbound SSH listener is created and no local filesystem is exposed remotely.
8. Verify the normal Redox build/boot path works with the SFTP component omitted.
9. Preserve per-operation guest results and host/guest diagnostics; the complete gate passes only when every assertion succeeds in the same guest run.

## 10. Explicit non-goals

- SFTP server or inbound SSH service.
- Exporting local Redox filesystems or directories to remote clients.
- Host-to-guest shared folders.
- Database-backed storage of remote file contents.
- New SSH cryptographic primitives or bespoke cryptography.
- Replacing Redox's local filesystem.
- Claiming POSIX filesystem semantics where SFTP does not provide them.

## 11. Current validation and open acceptance gates

Host-side OpenSSH interoperability, scheme-adapter integration, Cookbook patch validation, Redox-target compilation, daemon configuration/secret handling and lockfile publication passed in [host acceptance #50499771925](https://github.com/zharia/orun/actions/runs/50499771925) and [#50500625576](https://github.com/zharia/orun/actions/runs/50500625576). Basic Testing [#50499823415](https://github.com/zharia/orun/actions/runs/50499823415) and Engineering Acceptance [#50499823447](https://github.com/zharia/orun/actions/runs/50499823447) passed. The compact cache and signing-key exclusion/migration checks subsequently passed Basic Testing [#50502561012](https://github.com/zharia/orun/actions/runs/50502561012) and Integration Testing [#50502457569](https://github.com/zharia/orun/actions/runs/50502457569). The host contract explicitly preserves short-write counts and does not replay ambiguous, potentially partial non-idempotent writes. The initial release uses one synchronous SSH/SFTP session per profile; terminal transport loss leaves handles unusable and recovery requires daemon restart. Automatic reconnect is not implemented.

The existing Redox image from Build Redox [#50477156823](https://github.com/zharia/orun/actions/runs/50477156823) is checksum- and kernel-verified and is the required guest baseline. Independent Boot Verification [#50483152360](https://github.com/zharia/orun/actions/runs/50483152360) proved usable userspace and restart persistence. No new OS image is required or authorised for WS-10.

Current guest run [#50498222175](https://github.com/zharia/orun/actions/runs/50498222175) passed prerequisites, source validation, image resolution/download, checksum/kernel verification, pinned checkout preparation and lockfile checks. Its cache restore missed because the available producer cache used an older path manifest that included recipe source trees/archives; the the guest workflow now uses a separate compact SFTP cache manifest, with a one-time legacy broad-cache migration path. The job is cold-building the Redox prefix toolchain, with current logs showing GCC13/libgcc compilation in the cold prefix-toolchain build. It has not yet compiled the SFTP daemon package or started the guest filesystem matrix. Its source commit predates the latest transport and verifier changes, so even a successful result can seed the cache but cannot close current-main guest acceptance.

The next guest run against current main must pass all operations in §9 in one unmodified guest. In particular, it must prove remote stat/lstat, both rename modes independently, short-write preservation and no replay after ambiguous transport failure. WS-10 remains open until the package is installed and every guest assertion passes with retained evidence.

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

The canonical, continuously reconciled status is [docs/EXECUTION_STATUS.md](../../EXECUTION_STATUS.md). The published Redox image from Build Redox [#50477156823](https://github.com/zharia/orun/actions/runs/50477156823) is the required baseline (SHA-256 `701dfc4e53060287d5362902577bb581e6349c2ba3c5d9dad54e40ee741da374`; kernel revision `24b4775f12f23b2fe3b86c31085fa1cc8edec52a`). Independent Boot Verification [#50483152360](https://github.com/zharia/orun/actions/runs/50483152360) proved userspace, filesystem write/read and restart persistence. No OS rebuild is required for WS-10.

Host acceptance passed in [#50499771925](https://github.com/zharia/orun/actions/runs/50499771925). Current guest run [#50498222175](https://github.com/zharia/orun/actions/runs/50498222175) has verified the existing image but is rebuilding the prefix toolchain after a cache-manifest mismatch; the SFTP package and guest matrix have not started. The run predates the latest verifier/transport changes. A subsequent current-main guest run must pass §9 before WS-10 can be accepted.

The guest workflow now uses a dedicated compact SFTP cache path manifest for both restore and save, with a one-time fallback to the previous broad guest cache. The manifest retains the prefix/toolchain and SFTP dependency target trees while excluding unrelated desktop outputs, mutable sccache and the disk image. The old Build Redox cache uses a different path manifest and is not a direct match. The active old-workflow guest run can seed the fallback if package compilation succeeds; the compact archive size and a subsequent restore hit remain to be verified. Neither package compilation nor cache maintenance may invoke a Redox OS image build.


### Package repository signing and trust bootstrap

The Cookbook's `build/id_ed25519.toml` is a private `pkgar` signing key. Historical broad Actions caches included this file and its public counterpart; treat cached copies as potentially exposed. Current cache manifests exclude both files, the one-time guest migration removes them immediately after restoring a legacy cache, and the workflow purges the old broad cache namespaces. These mitigations are wired. Initial purge [#50503235919](https://github.com/zharia/orun/actions/runs/50503235919) succeeded and found zero matching legacy cache entries; the active old guest run may still create one more, which the workflow-run migration will process on completion. See [security issue #8](https://github.com/zharia/orun/issues/8).

The acceptance harness currently serves the package repository over host-only HTTP. The guest's remote package manager obtains the repository public key from that same configured repository origin, so this is same-origin/TOFU and is acceptable only within the isolated test harness. Production distribution MUST use authenticated transport and a pinned or independently authenticated repository key. Owner/security review must decide whether the public trust root embedded in the accepted image requires rotation; no OS image rebuild is authorised without explicit approval.


## 12. Guided connection setup and profile management

The daemon's current hand-authored TOML interface is an engineering bootstrap, not an acceptable end-user setup experience. The supported product workflow MUST provide a guided profile manager. Users MUST NOT be required to edit TOML, create credential files manually, run `ssh-keyscan` themselves, or copy host-key material between terminals.

### 12.1 Entry point and lifecycle

Provide a single user-facing command, preferably `orun-sftp`, with these operations:

- `setup`: guided creation of a profile.
- `list`: show configured profiles and connection state without exposing secrets.
- `test <profile>`: perform a bounded connection/authentication/SFTP-root check and report actionable failures.
- `start`: start the scheme service using saved profiles.
- `remove <profile>`: remove a profile and its credential material after explicit confirmation.
- `help`: concise usage and recovery guidance.

The daemon remains a separate long-running process internally. The user-facing tool owns setup, profile lifecycle and service orchestration. If the Redox desktop later provides a Settings surface, it should call the same profile-management API rather than implement a second configuration path. The CLI wizard is the initial supported interface and MUST be usable from a normal Redox terminal.

### 12.2 Guided setup sequence

The wizard MUST lead the user through the following steps, with validation and the ability to go back or cancel:

1. **Profile identity:** request a human-readable profile name; validate it using the scheme's profile-name rules and reject duplicates unless the user explicitly chooses to replace one.
2. **Endpoint:** request hostname and port (default 22); validate non-empty hostname and valid port; resolve the host and perform a bounded TCP reachability check. Explain DNS, timeout and refusal failures distinctly.
3. **Server identity discovery:** perform SSH key discovery internally against the entered endpoint. Do not shell out to an assumed `ssh-keyscan` executable. Retrieve the actual key presented during an unauthenticated SSH handshake using the same supported SSH implementation as the client. Display endpoint, key algorithm and SHA-256 fingerprint in the wizard.
4. **Trust decision:** require an explicit user confirmation before accepting the discovered key. Explain that this trusts the key presented by the endpoint and that a first connection cannot independently prove the endpoint's identity. Where an independently supplied fingerprint is available, let the user enter it and compare it locally. Never silently accept unknown keys, silently replace changed keys, or offer an insecure bypass.
5. **Account:** request the remote username.
6. **Authentication:** initially support password authentication. Prompt without terminal echo; confirm entry where practical; store it only in a dedicated secret file with owner-only permissions. Never place it in command arguments, TOML, environment variables, shell history or logs. If secure no-echo input is unavailable, stop with a clear explanation rather than echoing the password.
7. **Remote root:** request the directory to expose (default `/`). Validate it by authenticating and resolving it on the server; show the canonical directory and require correction if it does not exist or is not a directory.
8. **Connection test:** authenticate using the saved candidate key and credential, initialise SFTP, resolve the configured root and perform a minimal listing/stat probe. Do not mark the profile ready if any stage fails.
9. **Save:** atomically persist the profile and secret with restrictive permissions. Do not leave partial files or replace an existing working profile on a failed setup.
10. **Start or defer:** offer to start the SFTP scheme service now or leave the profile saved for a later start. Report the exact local scheme path on success.

The wizard MUST retain the validated discovered host key in the profile so normal daemon startup remains strictly pinned and non-interactive. Host-key discovery is an enrolment operation; normal connection attempts MUST never prompt to trust a changed key.

### 12.3 Host-key discovery and trust

Host-key discovery MUST be implemented in-process using the existing libssh2 transport dependency. It MUST NOT depend on `ssh-keyscan`, OpenSSH client utilities, shell pipelines or other optional executables being installed in the Redox guest. Discovery MUST use bounded connect and handshake timeouts and return the key algorithm, OpenSSH-compatible public-key line and SHA-256 fingerprint.

The fingerprint should be rendered in the conventional `SHA256:` form. The wizard MUST distinguish:
- key retrieved and awaiting user trust;
- key matches a fingerprint independently supplied by the user;
- endpoint key changed relative to an existing profile;
- connection or handshake failed, so no key was retrieved.

A fingerprint displayed by the same connection is useful for informed first-use enrolment but is not an independent authentication channel. The interface MUST say so plainly. The user may proceed after an explicit trust decision, or abort. No trust-on-first-use may occur silently.

### 12.4 Configuration and secret storage

The manager, not the user, writes the TOML profile and credential file. Writes MUST be atomic, use a temporary file in the target directory, set restrictive permissions before writing secrets, fsync where supported, and rename into place only after successful validation. Existing configuration MUST be preserved on failure.

The password file MUST continue to satisfy the daemon's existing invariants: regular file, no symlink following, owned by the daemon effective UID, mode 0600 or stricter, non-empty and bounded. The wizard MUST create the secret directory with restrictive permissions and must never print the secret.

The profile manager MUST validate generated configuration by parsing it with the same configuration types used by the daemon before committing it. It MUST reject duplicate profile names, invalid path roots, unknown fields and invalid timeout/port values. A failed or cancelled wizard MUST clean up temporary secrets.

### 12.5 Service orchestration and diagnostics

The user-facing interface MUST determine whether the daemon is installed and whether the scheme is already registered. It MUST avoid launching duplicate daemons. Starting the service MUST report startup progress per profile, including DNS/TCP, host-key verification, authentication, SFTP initialisation and scheme registration, without exposing credentials.

Provide actionable diagnostics for:
- daemon/package missing;
- malformed or inaccessible configuration;
- DNS resolution failure;
- TCP timeout/refusal;
- unknown or changed host key;
- authentication rejection;
- missing/inaccessible remote root;
- scheme already registered;
- daemon already running;
- remote session loss and required restart.

The manager MUST make the daemon log location discoverable and provide a concise status/log-tail operation. A failed profile should identify the profile and failing stage. Do not log passwords, private keys, authentication payloads or full secret contents.

### 12.6 Acceptance criteria

The guided setup is accepted only when automated tests demonstrate:

1. A user can create a working profile without manually editing TOML or creating a secret file.
2. Host-key discovery works without `ssh-keyscan` or any OpenSSH executable in the guest.
3. The wizard displays algorithm and SHA-256 fingerprint and requires explicit trust confirmation.
4. A user-provided expected fingerprint is compared correctly; mismatch aborts enrolment.
5. Unknown and changed keys fail closed during normal service operation.
6. Password entry is not echoed and secrets do not appear in arguments, environment, configuration, logs or test output.
7. Configuration and secret creation are atomic; cancellation and injected failures leave no partial profile or orphaned secret.
8. A failed setup does not overwrite an existing working profile.
9. `list`, `test`, `start`, `status`, `logs` and `remove` operate against the same profile store and handle missing/already-running service states.
10. The full flow is exercised in a real Redox guest with a controlled OpenSSH SFTP endpoint, including first enrolment, successful reconnect after daemon restart, wrong password, changed host key, unavailable host, invalid root and profile removal.

The existing TOML daemon interface may remain as a documented administrator/developer escape hatch, but it MUST NOT be the recommended user setup path.


### 12.7 Implementation status — 2026-12-21

The first guided CLI implementation is now present in `crates/orun-sftp-daemon/src/bin/orun-sftp.rs` and shares the package with the daemon:

- `setup` collects a profile name, endpoint, account and remote root; discovers the host key in-process; displays the algorithm and OpenSSH SHA-256 fingerprint; compares an independently supplied fingerprint when provided or requires the explicit word `TRUST`; prompts for the password with terminal echo and echo-newline disabled; tests authentication, root directory type and root listing; then persists the profile.
- `list` displays profile metadata without secrets.
- `test <profile>` re-tests the pinned host key, password authentication, remote-root directory type and listing.
- `start` replaces the CLI process with the daemon in the foreground; Ctrl-C stops it. It refuses to start if `/scheme/sftp` is already registered.
- `status` reports scheme registration; `logs` shows the last 40 daemon-log lines.
- `remove <profile>` requires the exact confirmation word `REMOVE`, restricts credential deletion to the manager-owned secret path, stages the secret by rename, commits the updated configuration, and restores the secret if configuration persistence fails.
- Daemon and manager share the `DaemonConfig`/`ProfileConfig` types in `src/lib.rs`, preventing schema drift. The manager creates owner-only credential storage, rejects symlinked config/secret paths, validates generated TOML against the shared strict schema before writing, uses same-directory temporary files and atomic rename, and removes a newly created secret if configuration persistence fails.
- The host-key discovery API returns the OpenSSH public-key line and conventional `SHA256:` fingerprint. It uses the existing `ssh2`/libssh2 transport and does not execute `ssh-keyscan`.

This is an initial operational CLI, not completion of every requirement in sections 12.5–12.6. Foreground start now refuses to launch when `/scheme/sftp` is already registered; `status` checks that registration and `logs` displays the last 40 daemon-log lines. It still does not provide background process supervision, PID-based stop/restart, or a graphical Settings surface. Profile replacement/update is also not implemented. Those remain explicit follow-on requirements; do not claim them as delivered.

The first CI attempts exposed and corrected stale package pinning, escaped Rust character literals, missing rustfmt in the workflow toolchain and formatting drift. Basic Testing and full host acceptance now pass, including the OpenSSH discovery integration and Redox adapter cross-compile. The full guided-manager guest acceptance is running against the existing accepted image; this UX remains unaccepted until that guest run passes.
