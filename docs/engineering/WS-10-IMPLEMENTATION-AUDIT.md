# WS-10 Redox SFTP implementation audit
**Status:** OPEN — guest transport acceptance blocked
**Last reviewed:** 2026-12-18
**Current code baseline:** `25dfa1d8d76cb9cfd2c2cdcb7fdb3e2d0738e2f6`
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
- [x] Document the unsupported TCP_NODELAY option as a non-fatal optimisation
  limitation; it is not treated as the cause without evidence.
## 3. Daemon and scheme lifecycle audit
- [x] Profiles are fully connected and validated before `serve()` registers
  the SFTP scheme.
- [x] Scheme profile registration is separate from backend construction.
- [x] Verify multi-profile startup cleanup: a later profile failure returns
  before `serve()`, and the local scheme/backend map drops prior sessions by RAII.
- [x] Verify startup failures cannot leave a partially usable scheme registered:
  `register_sync_scheme` is called only inside `serve()`, after all profiles connect.
- [x] Review the exhaustive `BackendError` to Redox errno mapping.
- [ ] Verify request failures do not terminate the scheme service unexpectedly
  under real guest load.
- [x] Verify file close removes the scheme resource and closes the backend
  handle; failed scheme-handle insertion closes the newly opened backend handle.
- [x] Verify daemon shutdown drops the scheme, backend map, SFTP sessions, and
  file objects through RAII.
- [ ] Verify close/detach callbacks under real guest lifecycle and process exit.
- [x] Review declared backend field order: file handles drop before SFTP,
  and SFTP drops before the SSH session.
- [ ] Verify drop ordering under real guest transport failure and shutdown.
- [x] Review timeout design: TCP connect and handshake use the connect timeout;
  authentication inherits the libssh2 session timeout; SFTP requests use the
  request timeout. The guest must still verify these paths against stalled peers.
- [x] Review diagnostics: profile names and transport errors only; password
  contents and private key material are not logged. Detailed libssh2 trace is
  opt-in via `ORUN_SFTP_DEBUG`.
- [ ] Review any additional third-party libssh2 trace output in the next guest
  evidence artifact for credential leakage.
## 4. SFTP filesystem contract
- [x] Lexical path parser rejects NUL, dot, and dot-dot components.
- [x] Profile root is validated as an absolute remote path.
- [x] Backend canonicalises existing paths with remote REALPATH and enforces
  component-boundary root confinement.
- [x] New paths are formed from a canonicalised parent directory.
- [x] Host integration covers file and directory metadata, read/write,
  truncate, append, close/reopen, rename, directory creation/removal, and
  symlink confinement.
- [x] Verify host OpenSSH integration exercises metadata, file read/write,
  truncate, append across close/reopen, rename, directory enumeration/create/
  remove, and remote-root/symlink confinement.
- [ ] Verify all file and directory operations on the real Redox guest.
- [x] Review host scheme tests for serialized dirents, stable cookies, and
  opaque-offset continuation.
- [ ] Verify directory enumeration continuation and opaque offsets on guest.
- [x] Verify append semantics across close/reopen in host OpenSSH integration.
- [ ] Verify append semantics under concurrent writers.
- [x] Review host integration for rename and existing-target policy.
- [x] Review scheme adapter's cross-profile rename rejection (`EXDEV`) and
  root-path mutation rejection.
- [ ] Verify concurrent rename races and cross-profile rejection on guest.
- [x] Review host integration for dangling symlink metadata and unlink.
- [ ] Verify dangling symlink metadata and unlink semantics on guest.
- [x] Review TOCTOU exposure: SFTP v3 path operations cannot atomically bind
  a REALPATH check to later OPEN/RENAME/UNLINK operations. Document the
  concurrent-writer race and require server-side chroot/export confinement for
  adversarial multi-user deployments.
- [x] Review scheme adapter root unlink/rename rejection and backend canonical
  root guard.
- [ ] Verify the profile mount root cannot be removed or escaped on guest.
- [x] Review host scheme tests for invalid handles, unsupported flags, access
  modes, and stable errno mappings.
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
## Security boundary recorded
Client-side REALPATH and component-boundary checks prevent ordinary traversal
and symlink escapes, but cannot provide atomic confinement against a malicious
concurrent writer under the same remote account. SFTP v3 lacks a portable
directory-handle-relative open/rename/unlink contract. Strong isolation must be
provided by the remote SSH account's chroot or equivalent export boundary.
This is a documented deployment constraint, not a claim that the client has
eliminated the protocol-level race.
- [x] Confirm nonblocking descriptor state and bounded handshake timeout on
  the real guest (run 50253470718).
- [x] Confirm the timeout is inbound-directed; the loop is not stuck inside
  the first handshake call.
- [x] Add host loopback packet capture for the SSH port to the guest workflow.
- [ ] Correlate captured TCP payload/ACK/retransmission behaviour with the
  guest inbound timeout and server KEXINIT log.
- [x] Confirm run 50253607110: descriptor flags include O_NONBLOCK, first
  libssh2 handshake call returns, and the loop times out waiting inbound.
- [x] Inspect target configuration: HAVE_O_NONBLOCK is defined; FIONBIO and
  HAVE_DISABLED_NONBLOCKING are undefined.
- [x] Trace libssh2's default MSG_NOSIGNAL receive flag through Redox relibc:
  non-zero recv flags use recvmsg, while Redox netstack's socket scheme
  supplies raw stream read semantics.
- [x] Add target-only Cookbook patch to set libssh2 receive flags to zero while
  retaining MSG_NOSIGNAL for sends.
- [ ] Verify the patched header is used by the target build and KEX advances.
- [ ] Verify wrong-host-key rejection, correct-pin authentication, scheme
  registration, and the complete guest filesystem contract.
- [x] Correct the target recipe patch context after the first CI patch-check
  failure; regenerate against the pinned Cookbook recipe and verify the
  resulting hunk locally.
- [ ] Confirm the complete patch stack applies in CI and the target recipe
  builds with receive flags disabled.
## Packet evidence from run 50254938845
- [x] Capture host loopback traffic for SSH port 2222.
- [x] Confirm the server banner (43 bytes) and KEXINIT (1,072 bytes) are
  transmitted and acknowledged by the QEMU host-side TCP proxy.
- [x] Confirm the guest sends its client identification but no client KEXINIT
  is observed by the server.
- [ ] Confirm the QEMU proxy forwards the server payloads onto the guest NIC.
- [ ] Confirm Redox netstack/relibc delivers the payload to libssh2 after the
  receive-flags correction.
- [x] Remove stale local blob-index metadata from the generated patch; retain
  the context hunk that matches the exact pinned upstream recipe.
- [ ] Confirm the complete patch stack now passes in CI.
- [x] Replace the fragile recipe patch hunk with an idempotent helper that
  modifies the pinned libssh2 recipe after the upstream patch stack.
- [x] Make `check-patches.sh` apply the same helper and assert the resulting
  TOML build script contains the receive-flags adjustment.
- [ ] Confirm this helper and recipe modification pass the full CI patch gate.
- [x] Confirm relibc asymmetry: `sendto()` masks `MSG_NOSIGNAL` before
  socket I/O, while `recvfrom()` leaves it set and selects `recvmsg()`.
  This explains successful client-banner transmission alongside the inbound
  handshake stall.
- [x] Confirm the idempotent recipe helper and full Redox patch validation
  pass host CI on `25dfa1d8`.
- [ ] Confirm the target libssh2 package build applies the receive-flags
  adjustment and the real guest completes SSH key exchange.
- [x] Correct the recipe transformation to modify only the first,
  multi-line `LIBSSH2_SOCKET_RECV_FLAGS` definition; preserve the fallback
  definition and `#endif`.
- [ ] Rebuild the target package and verify the patched header remains
  syntactically valid.
- [x] Replace the invalid awk regular-expression escapes in the TOML recipe
  string with a literal `index()` prefix test; this avoids TOML's escape
  parser and preserves first-occurrence-only replacement.
- [ ] Confirm patch validation and target package build pass after this
  TOML-safe correction.
- [x] Diagnose run 50259083040: TOML parser rejected an escaped parenthesis
  in the generated libssh2 recipe before package compilation.
- [x] Remove awk regular-expression escaping from the recipe helper by using
  a literal `index()` prefix match; preserve the fallback macro and header.
- [ ] Validate the TOML-safe helper in the target Cookbook package build.
- [ ] Verify the built libssh2 header has receive flags set to zero and the
  send flags unchanged.
- [ ] Verify guest SSH key exchange, host-key pin enforcement, authentication,
  scheme mounting, and the complete filesystem contract.
- [x] Extend the acceptance failure classifier to recognise Cookbook TOML
  parse failures (`TOML parse error`, `Failed parsing package`, and
  `recipe.toml`) as package failures rather than leaving them unclassified.
- [ ] Confirm the new classifier regression test passes in the consolidated
  host acceptance run.
## Source-level lifecycle and filesystem review
The following properties are established by source inspection and existing
host-side adapter tests. They are not substitutes for the remaining guest
lifecycle acceptance.
- The synchronous scheme loop converts each request into a syscall response;
  an individual failed operation does not terminate the service loop. The
  loop exits only when the scheme socket closes or request/response I/O fails.
- `OnClose` removes the resource record and closes an associated backend file
  handle. Directory resources are removed without a remote file close.
- `OnDetach` is passed to `SchemeState::on_detach`; the scheme retains no
  separate detached-process resource table.
- The backend field declaration order drops open file handles before SFTP and
  SFTP before the SSH session.
- The append path obtains EOF from the open remote handle, so a rename after
  open does not redirect append to a stale pathname. A host adapter regression
  test covers this case.
- Directory enumeration uses an immutable per-open snapshot and entry-index
  cookies. The adapter returns the next entry index as the opaque cookie.
- Unsupported descriptor and symlink flags are rejected rather than silently
  weakened; cross-profile rename and profile-root removal are rejected.
- The scheme server is synchronous and serialises requests. It does not
  multiplex concurrent network requests across profiles. This is an explicit
  current architectural limitation, not a proven concurrency guarantee.
- Remote path confinement canonicalises existing paths and canonicalises the
  parent for new or dangling entries. SFTP v3 does not provide a general
  atomic openat/renameat operation; a hostile remote peer concurrently
  replacing symlinks can create a check/use race. This limitation remains
  documented and must not be represented as race-free confinement.
Still outstanding: observe actual guest detach/close and process-exit behaviour;
exercise multiple simultaneous remote clients; and complete the real guest
filesystem contract after the SSH transport is repaired.
## Guest filesystem interface failure — run 50259249857
The receive-flags correction is confirmed effective: the guest completes SSH
key exchange, authenticates, initialises SFTP, registers profile `archive`,
and enters the scheme service. The remaining readiness failure is
`EOPNOTSUPP` on `ls /scheme/sftp/archive`.
Source inspection of the pinned Redox relibc shows `fstatat` uses
`O_PATH | O_CLOEXEC`, and adds `O_NOFOLLOW` for
`AT_SYMLINK_NOFOLLOW`. The adapter's open-flag mask rejected these native
Redox flags. The implementation now supports `O_STAT` as a metadata-only
resource, accepts `O_CLOEXEC`, and handles `O_NOFOLLOW` for both path-only
and ordinary opens. The libssh2 backend now separates lstat-style metadata
from metadata that follows remote symlinks.
- [x] Confirm SSH handshake, authentication, SFTP initialisation, profile
  registration, and scheme service startup in the real Redox guest.
- [x] Identify `O_PATH/O_STAT | O_CLOEXEC` as the source of the guest's
  `EOPNOTSUPP` on path metadata lookup.
- [x] Implement metadata-only scheme handles and Redox-native open flag
  handling.
- [ ] Confirm `ls /scheme/sftp/archive` succeeds in the guest.
- [ ] Confirm symlink metadata, host-key rejection, and the complete
  filesystem contract in the guest.
The first O_PATH implementation's host suite exposed two adjacent regressions
before the guest was rerun: the refactor had dropped the existing
`O_CREAT | O_DIRECTORY` mkdir path, and the scheme-root error ordering had
changed from `EISDIR` to `EOPNOTSUPP`. Both are corrected. The regression
test now treats `O_NOFOLLOW` as supported for a regular file, while the
path-only tests assert that `O_STAT | O_CLOEXEC` descriptors support fstat
but reject read/write and getdents.
The host OpenSSH contract caught an unintended weakening in the first
no-follow metadata implementation: the public `metadata()` method had been
changed to inspect a final symlink without applying the established
profile-root escape check. The backend now keeps the original confined
`metadata()` semantics, exposes a separate `metadata_nofollow()` for
Redox `O_STAT | O_NOFOLLOW`, and uses `metadata_follow()` for ordinary
stat/open resolution. This preserves the explicit outside-root symlink
rejection while supporting Redox path-only descriptors.
- [x] Accept `O_CLOEXEC` in both ordinary open flags and the separate
  `fcntl_flags` word.
- [x] Preserve rejection of unsupported status flags such as `O_NONBLOCK`.
- [x] Add a regression test for `openat(..., fcntl_flags=O_CLOEXEC)`.
- [x] Add narrow diagnostics for rejected open flags and SFTP readdir errors.
- [ ] Verify guest directory open/enumeration and complete filesystem suite.
- [x] Move best-effort 5 GB Redox cache saving after the guest acceptance and
  evidence upload so cache service latency cannot block the guest test.
- [x] Capture the exact Cookbook source header used for libssh2 compilation,
  rather than the first unrelated `libssh2_priv.h` found in the build tree.
- [x] Assert in the workflow evidence step that the receive macro is zero and
  the send macro retains `MSG_NOSIGNAL`.
- [ ] Validate the corrected evidence capture and full guest contract in the
  current consolidated guest run.
- [x] Confirm the corrected O_PATH/CLOEXEC handling advances the guest beyond
  directory listing and through the symlink, host-file-read, and authentication
  checks.
- [x] Identify the next guest failure as remote file creation during Ion
  stdout redirection; open-flag validation itself does not reject the request.
- [x] Avoid the redundant SFTP TRUNCATE flag when creating a new file; retain
  truncation for existing files.
- [ ] Confirm new-file creation and subsequent write/readback in the guest.
- [x] Confirm the final guest reaches file creation after the SSH handshake,
  but the first SFTP write stalls.
- [x] Trace the mismatch to a physical socket left `O_NONBLOCK` after the
  handshake while libssh2 is switched to blocking API mode. The libssh2 API
  mode setter does not clear the descriptor's `O_NONBLOCK` flag.
- [x] Restore and verify the physical socket's blocking mode after handshake,
  before creating the SFTP subsystem.
- [ ] Confirm remote file write/readback and the remainder of the guest
  filesystem contract.
## Physical socket mode correction — commit `881fc5a2`
- [x] Trace the previous guest's first remote-file write failure to a physical
  TCP descriptor left `O_NONBLOCK` after the SSH handshake, despite libssh2
  being switched to blocking API mode.
- [x] Clear the descriptor's `O_NONBLOCK` bit with `F_SETFL`, verify it with
  `F_GETFL`, and only then enable libssh2 blocking mode.
- [x] Build the corrected Redox package in guest workflow run `50266883507`.
- [ ] Confirm the real guest emits the blocking-mode verification diagnostic.
- [ ] Confirm remote file creation, write, readback, rename, truncate, and
  deletion in the real guest.
- [ ] Complete the remaining guest lifecycle and filesystem acceptance.
- [ ] Complete host backend acceptance run `50266883471`.
The previous `EOPNOTSUPP` console result did not identify the failing SFTP
packet; do not describe it as a proven server-side OPEN rejection. The current
correction is grounded in the source/API mismatch and must be accepted only
after the real guest completes the write/readback path.
- [x] Scope physical `O_NONBLOCK` clearing to Redox only after host acceptance
  showed that applying it to Linux regressed the host readiness path.
- [ ] Revalidate host OpenSSH and real Redox guest writes with the target-
  specific socket-mode transition.
## Target-specific socket mode revalidation — commit `6eb1888a`
- [x] Reproduce and identify the host regression from the target-neutral
  physical blocking transition: SFTP subsystem accepted, SFTP INIT send
  stalled, and host contract timed out in run `50266883507`.
- [x] Restrict physical `O_NONBLOCK` clearing and verification to
  `target_os = "redox"`; preserve the established host libssh2 path.
- [x] Pass the complete host OpenSSH backend contract and Redox cross-compile
  in workflow run `50268306553`.
- [x] Pass daemon configuration/secret handling and deterministic lockfile
  publication in the same host acceptance run.
- [ ] Verify the real Redox guest logs the physical blocking-mode confirmation.
- [ ] Confirm guest file creation, write/readback, rename, truncate, and
  deletion in guest workflow run `50268306602`.
- [ ] Complete remaining guest lifecycle and filesystem acceptance.
## Nonblocking SFTP operation driver — current implementation work
- [x] Establish that forcing the physical Redox socket into blocking mode
  regresses SFTP initialisation: run `50268306602` authenticated, received
  subsystem acceptance, then closed before the SFTP channel was established.
- [x] Preserve the nonblocking descriptor state that allowed the previous
  guest run `50265546752` to complete SFTP initialisation, directory listing,
  and remote reads.
- [x] Replace reliance on libssh2's internal readiness wait with bounded
  explicit `EAGAIN` retries for authentication, SFTP initialisation, and
  every SFTP request/data operation.
- [x] Replace the ssh2-rs convenience directory loop with an explicit
  retry-aware OPENDIR/READDIR/CLOSE sequence.
- [x] Explicitly retry file CLOSE and SFTP SHUTDOWN so ssh2-rs Drop handlers
  do not switch Redox back to blocking mode as an unbounded cleanup path.
- [x] Add unit coverage for EAGAIN retry and timeout behaviour.
- [ ] Re-run host acceptance and Redox cross-compilation on the new operation
  driver.
- [ ] Re-run the full Redox guest filesystem contract, including create,
  write/readback, append, rename, truncate, symlink, and delete.
### First compile/format correction for `fac48327`
- [x] Resolve all seven E0503 borrow errors by copying the request timeout
  before borrowing an open handle.
- [x] Correct rustfmt output in the backend.
- [x] Map the explicit libssh2 timeout code to `BackendError::TimedOut`.
- [x] Restrict short cleanup timeouts to actual retry-deadline exhaustion;
  do not shorten the session timeout for ordinary close errors.
- [ ] Re-run fast acceptance and host OpenSSH contract on the corrected source.
- [ ] Re-run Redox guest acceptance on the corrected source.
### READDIR filename correction — host run `50271263990`
- [x] Correct the adapter's assumption about ssh2-rs `File::readdir()`:
  its returned `PathBuf` is the entry name itself, not a full path.
- [x] Preserve `.` and `..` rather than passing them through
  `Path::file_name()`, which can return `None` for these special names.
- [x] Extend the OpenSSH contract to assert both special directory entries
  and the renamed file are returned.
- [ ] Re-run rustfmt, host OpenSSH contract, and Redox guest acceptance.
### Directory EOF/close handling — host run `50271676121`
- [x] Consume the filename returned by READDIR directly.
- [x] Filter `.` and `..` consistently with ssh2-rs's convenience API.
- [x] Treat `LIBSSH2_ERROR_FILE` from directory CLOSE after READDIR EOF as
  completed cleanup; ssh2-rs consumes the handle on all non-EAGAIN close
  results.
- [x] Align the OpenSSH contract assertions with the directory API's
  established dot-entry filtering.
- [ ] Re-run formatting, host OpenSSH contract, and Redox guest acceptance.
