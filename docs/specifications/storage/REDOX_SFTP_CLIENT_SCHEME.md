# Redox SFTP Client Scheme

- Status: Implementation and host/target CI verified; booted guest acceptance in progress
- Workstream: WS-10
- Scope: outbound SFTP client and local Redox userspace scheme only

## 1. Purpose and access model

Provide Redox applications with file-like access to directories on remote SSH/SFTP servers. A userspace daemon initiates outbound SSH connections and registers a Redox userspace scheme. Applications access remote objects through:

```text
/scheme/sftp/<profile>/<remote-path>
```

This is Redox namespace/scheme registration, not Linux FUSE or a conventional POSIX mount. The daemon accepts no inbound SSH connections, serves no SFTP subsystem, and does not expose local filesystems to remote hosts. The default filesystem scheme is not modified.

The first path component selects a configured profile. The remainder is relative to that profile's configured absolute remote root. Credentials never appear in the scheme path.

## 2. Components and pinned interfaces

The implementation is split into:
- Redox `SchemeSync` adapter (`orun-sftp-redox`);
- transport-independent path and filesystem contract (`orun-sftp-core`);
- Russh SSH/SFTP backend (`orun-sftp-russh`);
- configuration, credentials and daemon lifecycle (`orun-sftp-daemon`).

The adapter uses `redox-scheme 0.12.0` and `redox_syscall 0.9.5`. The SSH backend uses pinned Russh and `russh-sftp 4.0.0` dependencies. The Redox package recipe pins the transport source revision; consult `patches/redox/0002-orun-sftp-daemon-package.patch` for the authoritative source SHA. The kernel source used by the base image is separately pinned by patch `0004-pin-kernel-source.patch`.

## 3. Filesystem contract

The initial compatibility target is SFTP v3, subject to server capabilities.

Required operations include:
- open/close remote file handles;
- read/write at explicit offsets while preserving short-read and short-write behaviour;
- create/open with create, exclusive, truncate and append handling;
- directory enumeration with per-open iteration state and distinct end-of-directory behaviour;
- stat/lstat and handle-based file metadata;
- create/remove files and directories;
- rename within the configured remote root;
- truncate and sync only where supported by the protocol/server.

Append requests map to SFTP `SSH_FXF_APPEND`; the host integration suite verifies appending across separate opens, including writes supplied at offset zero. Unsupported operations return deliberate errors rather than silently succeeding.

SFTP does not provide a blanket POSIX filesystem contract. Remote ownership and mode are server-reported metadata. The client does not claim local uid/gid ownership changes, advisory locks, cross-server transactions or universal durable fsync. Remote fsync succeeds only when `fsync@openssh.com` v1 is advertised.

## 4. Security

- Verify server host keys against an explicit pinned OpenSSH public-key line. Unknown/changed keys fail closed; comments are ignored; host certificates are rejected until a CA trust model exists.
- Use password authentication from a protected runtime secret file. Passwords must never appear in TOML, arguments, environment variables, paths or logs.
- Open the secret with `O_NOFOLLOW | O_CLOEXEC`; inspect the opened descriptor, require a regular file and owner-only read/write permissions (no group/other/special bits), then read at most 4097 bytes and reject empty or over-4096-byte secrets. This avoids a symlink substitution race between metadata checking and opening.
- Do not automatically replay non-idempotent operations after ambiguous transport failure.
- Resolve remote paths with SFTP REALPATH and enforce canonical containment beneath the configured profile root. This client-side check cannot close a remote symlink/rename race between validation and a later operation. The remote account should be chrooted to the profile root as defence in depth.
- Bound network waits and resource use. The synchronous scheme adapter is sequential; a slow remote operation can delay other scheme requests.
- Never log secret material. Treat remote names and metadata as untrusted input.

## 5. Lifecycle and configuration

The default configuration path is `/etc/orun/sftp.toml`; an alternate path may be supplied as the first daemon argument. Each profile declares host, port, username, password-file path, pinned host-key line and absolute remote root.

The password file must be a regular non-symlink file owned by the daemon user, with mode 0600 or stricter, nonempty and no larger than 4096 bytes. The daemon checks the opened file descriptor rather than performing a separate path metadata check.

The daemon is optional and is not auto-started by the image. Credentials and a trusted pin must be provisioned before launch. Profiles connect during startup; failure aborts startup rather than registering a partially available scheme.

## 6. Transport sequencing

Russh 0.66.1 resolves `client::connect_stream` when its KEX completion signal is sent from inside packet processing, immediately before the session driver marks the KEX state idle and flushes. A multi-thread runtime permits the awakened caller to race the session driver and depends on a cross-thread wake to dispatch the first authentication request; the Redox guest stalled at this point even after a timer hand-off. The synchronous adapter therefore uses a current-thread Tokio runtime. The session driver finishes its current packet-processing poll, transitions KEX to idle and flushes before the caller resumes. Awaiting the SFTP channel acknowledgement yields to that same scheduler, so no timing-based sleeps are required.

The subsystem request requests a reply. The channel receive loop ignores asynchronous `WindowAdjusted` flow-control messages and waits for `Success` or `Failure`; unexpected messages, premature closure and timeouts are errors. Debug traces record the KEX hand-off, authentication request/reply, subsystem hand-off and channel acknowledgement without logging credentials.

## 7. Failure and consistency model

A dropped connection invalidates the affected session/handle generation. The client must not silently replay a non-idempotent mutation after an ambiguous transport failure. Reconnection and private-key authentication are not implemented in this initial release.

Canonical path checks and SFTP operations are separate remote requests; they are not atomic against concurrent server-side path changes. Rename atomicity and durability are server/protocol dependent. The recommended server configuration is a dedicated account chrooted to the profile root.

## 8. Testing and acceptance

Host CI covers:
- adapter API integration;
- SFTP operations against a chrooted OpenSSH server;
- host-key and password rejection;
- remote-root and symlink confinement;
- append-mode semantics across separate opens;
- transport negotiation and subsystem acknowledgement.

CI also cross-compiles the adapter and type-checks the SSH/SFTP backend and daemon for `x86_64-unknown-redox`.

The package-install guest has built and installed the package and has reached TCP connection, SSH key exchange and pinned host-key verification. The latest guest attempt then stalled before password authentication: the OpenSSH server received no user-authentication packet, and the scheme path returned `No such device`. A timer-based hand-off did not change the behaviour. The current corrective change is a current-thread Tokio runtime, which removes the cross-thread wake dependency between the Russh session driver and the synchronous orchestration future. A subsequent booted guest run must prove that it resolves this before the filesystem contract can be accepted.

The booted guest acceptance remains the release gate. It must verify:
1. scheme listing exposes the host-created `from-host.txt`;
2. outside-root symlink access is denied and dangling symlinks report not-found;
3. guest reads host-created content (`ORUN_FROM_HOST`);
4. guest writes and reads back content;
5. append mode preserves both writes;
6. rename and readback succeed;
7. unlink, mkdir and rmdir succeed.

Also verify that the daemon creates no inbound listener and that ordinary Redox boot remains independent of the optional SFTP package.

## 9. Explicit non-goals

- SFTP server or inbound SSH service;
- exporting local Redox filesystems;
- host/guest shared folders;
- database-backed remote file contents;
- bespoke cryptography;
- replacing the local Redox filesystem;
- claiming POSIX semantics beyond SFTP/server guarantees;
- private-key/agent authentication or automatic reconnect in this initial scope.
