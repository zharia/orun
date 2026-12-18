# WS-10 Redox SFTP implementation audit

**Status:** OPEN — guest transport acceptance blocked  
**Last reviewed:** 2026-12-18  
**Current baseline:** `a31f158af24e278775d1a7114900711f7a075fd3`  
**Latest guest evidence:** [Run 95 — 50247798669](https://github.com/zharia/orun/actions/runs/50247798669)

This is the implementation and acceptance checklist for WS-10. Host
acceptance, target compilation, package publication, and a successful TCP
connection are necessary intermediate results; none substitutes for a real
Redox guest mounting the SFTP scheme and exercising its filesystem contract.

## 1. Confirmed implementation and evidence

- [x] Production daemon uses the synchronous `ssh2` / libssh2 backend.
- [x] Redox daemon package and recursive dependencies build and publish.
- [x] Unmodified guest installs the package and starts the daemon.
- [x] Guest reaches the configured SSH endpoint and sends its client banner.
- [x] Server receives the client banner and sends KEXINIT.
- [x] Host-side libssh2/OpenSSH filesystem integration contract passes.
- [x] Redox scheme adapter cross-compiles and host-side handler tests pass.
- [x] Daemon configuration rejects unknown fields and invalid required values.
- [x] Password secret is opened without following symlinks, checked as a
  regular file, bound to the daemon effective UID, and restricted to mode
  0600 or stricter.
- [x] Host-key pin is parsed as an OpenSSH key and compared against the complete
  SSH wire-format key blob before authentication.
- [x] Guest workflow has a 30-minute hard timeout.
- [x] Guest negative-key verifier waits beyond the configured ten-second
  handshake timeout before collecting diagnostics.

## 2. Blocking transport investigation

- [x] Inspect libssh2 1.10.0 socket-mode implementation.
- [x] Inspect pinned Redox netstack TCP `fcntl(F_GETFL/F_SETFL)` and
  `O_NONBLOCK` read semantics.
- [x] Confirm latest target libssh2 configure selected `O_NONBLOCK`.
- [x] Withdraw the unsupported claim that `HAVE_DISABLED_NONBLOCKING` is the
  established root cause; the latest build log does not prove the macro was
  defined.
- [x] Apply `O_NONBLOCK` after attaching the stream to libssh2 and setting
  libssh2 API mode to nonblocking.
- [x] Verify the resulting descriptor flags and emit a diagnostic.
- [x] Emit markers immediately before and after the first
  `session.handshake()` call.
- [x] Classify the negative-key test by descriptor setup, handshake entry,
  handshake return, and host-key rejection stage.
- [x] Preserve the exact libssh2 recipe, configure log/status, generated
  `libssh2_config.h`, and effective socket feature macros in the next
  guest evidence artifact.
- [ ] Verify the descriptor-state marker in the real guest.
- [ ] Establish whether the first handshake call returns or blocks.
- [ ] If it returns, record the exact libssh2 error, EAGAIN state, and blocked
  directions; if it blocks, identify the blocking syscall/readiness path.
- [ ] Capture guest-side packet or receive evidence around KEXINIT.
- [ ] Correlate guest receive evidence with OpenSSH DEBUG3 and libssh2 trace.
- [ ] Complete KEX and prove the incorrect host-key pin is rejected.
- [ ] Demonstrate successful host-key verification, authentication, and SFTP
  subsystem initialization on the real guest.
- [ ] Deliberately handle or document the unsupported TCP_NODELAY option; do
  not treat it as the cause without evidence.

## 3. Daemon and scheme lifecycle audit

- [x] Profiles are fully connected and validated before `serve()` registers
  the SFTP scheme.
- [x] Scheme profile registration is separate from backend construction.
- [ ] Verify multi-profile startup cleanup when a later profile fails after
  earlier profiles have connected.
- [ ] Verify startup failures never leave a partially usable scheme registered.
- [ ] Verify request failures map to stable Redox errno values and do not
  terminate the scheme service unexpectedly.
- [ ] Verify backend and scheme handle cleanup on close, detach, failed open,
  and daemon shutdown.
- [ ] Verify descriptor/session/SFTP/file drop ordering under all error paths.
- [ ] Review connect, handshake, authentication, and per-request timeout
  semantics against a stalled or half-closed peer.
- [ ] Verify diagnostics remain useful without exposing passwords, private
  keys, or other credential material.

## 4. SFTP filesystem contract

- [x] Lexical path parser rejects NUL, dot, and dot-dot components.
- [x] Profile root is validated as an absolute remote path.
- [x] Backend canonicalises existing paths with remote REALPATH and enforces
  component-boundary root confinement.
- [x] New paths are formed from a canonicalised parent directory.
- [x] Host integration covers file and directory metadata, read/write,
  truncate, append, close/reopen, rename, directory creation/removal, and
  symlink confinement.
- [ ] Verify all file and directory operations on the real Redox guest.
- [ ] Verify directory enumeration continuation and opaque offsets on guest.
- [ ] Verify append semantics under concurrent writers and repeated reopen.
- [ ] Verify rename replacement policy and cross-root rejection.
- [ ] Verify dangling symlink metadata and unlink semantics on guest.
- [ ] Review TOCTOU exposure between remote REALPATH validation and subsequent
  path-based SFTP operations; document the trust boundary and any server-side
  limitation.
- [ ] Verify the profile mount root cannot be removed or escaped.
- [ ] Verify invalid handles, unsupported flags, access modes, and errno
  mappings on guest.
- [ ] Run the complete contract against the real unmodified Redox guest.

## 5. Build, workflow, and evidence

- [x] Commit and enforce Cargo lockfiles for the daemon and libssh2 crates.
- [x] Pin the Cookbook package source to the exact workflow checkout SHA.
- [x] Preserve Redox source/build cache provenance and validate base image SHA.
- [x] Ensure build-input changes invalidate stale compiled outputs.
- [x] Keep guest workflow runtime capped at 30 minutes.
- [x] Preserve guest console, daemon, OpenSSH server, package repository, and
  structured verifier evidence.
- [x] Add target libssh2 recipe/configure/header evidence capture to the
  workflow; awaiting the next run to exercise it.
- [ ] Ensure the failure classifier distinguishes descriptor setup,
  handshake blocking, EAGAIN timeout, authentication, subsystem, and
  filesystem failures.
- [ ] Review all generated evidence from the next consolidated guest run.
- [ ] Update this audit and `docs/engineering/ACCEPTANCE.md` from the final
  guest acceptance result.

## 6. Acceptance rule

WS-10 may be marked complete only when one authoritative run against the
current `main` commit demonstrates, in the real Redox guest:

1. TCP connection and SSH key exchange complete.
2. The configured host-key pin is enforced, including rejection of a wrong key.
3. Password authentication and SFTP subsystem initialisation succeed.
4. The daemon registers `/scheme/sftp` only after all configured profiles
   have been validated.
5. The complete filesystem contract passes, including file/directory
   operations, metadata, append, rename, and handle lifecycle.
6. Remote-root confinement rejects traversal and symlink escapes.

**Development policy:** complete source review and implementation before
starting the next guest build. Do not use repeated full guest builds as a
step-by-step debugging loop. The next guest run is the consolidated acceptance
run after all outstanding implementation and audit work is complete.
