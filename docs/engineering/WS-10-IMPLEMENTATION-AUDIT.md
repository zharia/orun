# WS-10 Redox SFTP implementation audit
**Status:** OPEN — guest transport failure unresolved
**Last reviewed:** 2026-12-18
**Current baseline:** pending descriptor-state instrumentation commit
**Authoritative failure:** [Guest acceptance run 50239233766](https://github.com/zharia/orun/actions/runs/50239233766)
This checklist is the implementation gate for WS-10. It distinguishes source review,
host acceptance, target compilation, and real Redox guest acceptance. A green host
workflow is not evidence that the guest transport works.
## Confirmed current state
- [x] The production daemon uses the synchronous `ssh2` / libssh2 backend; the
  superseded Russh implementation is not the active transport.
- [x] The daemon package is built and published into the guest package repository.
- [x] The unmodified Redox guest installs and starts the daemon.
- [x] The guest reaches the configured SSH server and sends its SSH identification.
- [x] The SSH server receives that identification and sends KEXINIT.
- [x] The host-side libssh2/OpenSSH filesystem contract passes.
- [x] The Redox scheme adapter cross-compiles and its host-side handler tests pass.
- [x] The guest workflow has a 30-minute timeout cap.
- [ ] The guest completes SSH key exchange.
- [ ] The guest authenticates using the pinned host key and configured credentials.
- [ ] The daemon initializes SFTP and registers `/scheme/sftp`.
- [ ] The guest performs the full filesystem acceptance contract.
- [ ] Symlink confinement is demonstrated in the guest.
- [ ] WS-10 is accepted for production use.
## Blocking transport investigation
- [x] Inspect upstream libssh2 1.10.0 `session.c`: when configured with
  `HAVE_O_NONBLOCK`, libssh2 uses `fcntl(F_GETFL/F_SETFL)` for socket mode.
- [x] Verify the latest Cookbook configure selected `O_NONBLOCK`; the run log
  does not prove `HAVE_DISABLED_NONBLOCKING` was defined.
- [ ] Capture the libssh2 recipe, generated build command, preprocessor macros,
  and compiled object configuration as guest-run evidence.
- [ ] Prove the physical descriptor remains nonblocking after stream attachment
  and `Session::set_blocking(false)`; the backend now verifies and logs flags.
- [ ] Inspect the compiled target library configuration or object preprocessor
  output and record the effective nonblocking implementation.
- [x] Inspect pinned Redox Rust std `TcpStream::connect_timeout`: it toggles
  nonblocking during connect and returns the descriptor to blocking mode.
- [x] Inspect Redox netstack TCP `read_buf`, `fcntl(F_SETFL)`, and poll/readiness
  handling: O_NONBLOCK reads return EAGAIN; blocking reads queue on wait.
- [x] Instrument the negative host-key guest check to capture daemon/libssh2
  diagnostics and process state without blocking the serial-console channel.
- [ ] Add guest-side packet/receive evidence around KEXINIT if daemon traces
  cannot identify whether KEXINIT bytes reach the guest socket.
- [ ] Correlate guest-side receive evidence with the server DEBUG3 log and
  libssh2 trace. Identify the first missing or mishandled byte/event.
- [ ] Handle the observed unsupported TCP_NODELAY socket option deliberately.
  Treat it as a non-fatal optimisation limitation unless evidence proves it
  affects transport progress.
- [ ] Confirm nonblocking handshake receives KEXINIT and completes KEX on the
  real guest; inspect EAGAIN/readiness diagnostics if it does not.
- [ ] Add a focused regression check for the identified socket/readiness defect
  without adding a separate full Redox image build to every development step.
## Daemon and scheme audit
- [ ] Verify startup failure semantics: no profile is reported ready until the
  SSH handshake, host-key verification, authentication, SFTP subsystem
  initialization, and remote-root canonicalisation have all succeeded.
- [ ] Verify multi-profile startup behaviour and cleanup if a later profile
  fails after earlier connections have been established.
- [ ] Verify scheme registration occurs only after all configured profiles are
  connected and validated.
- [ ] Verify request failures map to stable Redox errno values and do not
  terminate the scheme service unexpectedly.
- [ ] Verify handle cleanup on close, detach, failed open, and daemon shutdown.
- [ ] Review timeout semantics across connect, handshake, authentication,
  SFTP requests, and stalled peer behaviour.
- [ ] Verify logs remain useful without leaking passwords, private keys, or
  other credential material.
## SFTP contract acceptance
- [ ] Read existing file and directory metadata.
- [ ] Enumerate directory entries and validate continuation/opaque offsets.
- [ ] Create, read, write, truncate, append, flush/sync, and close files.
- [ ] Verify append semantics across close/reopen.
- [ ] Create and remove directories.
- [ ] Rename files and directories, including replacement and cross-root cases.
- [ ] Unlink files and remove directories with correct type/error handling.
- [ ] Verify open flags, access modes, invalid handles, and unsupported flags.
- [ ] Verify root confinement for absolute paths, relative paths, traversal,
  symlinks, dangling symlinks, and rename/unlink operations.
- [ ] Verify the profile mount root cannot be removed or escaped.
- [ ] Run the complete contract against the real unmodified Redox guest, not
  merely the host SchemeSync harness.
## Build, workflow, and evidence audit
- [x] Commit and enforce lockfiles for the daemon and libssh2 crates.
- [x] Pin the cookbook package source to the exact workflow checkout SHA.
- [x] Preserve Redox source/build cache provenance and verify base image SHA-256.
- [x] Keep the guest workflow runtime capped at 30 minutes.
- [x] Verify cache fingerprint invalidates compiled outputs for transport,
  recipe, patch, and Cargo lock inputs (run 85 confirmed recipe change rebuild).
- [ ] Preserve the exact libssh2 configure/build evidence and effective CFLAGS
  as a guest-run artifact.
- [ ] Preserve guest-side network/receive diagnostics alongside daemon,
  OpenSSH server, package repository, and structured verifier evidence.
- [ ] Ensure the failure classifier distinguishes handshake timeout from
  package, network-connect, authentication, subsystem, and filesystem failures.
- [ ] Update this checklist and `docs/engineering/ACCEPTANCE.md` from the
  final consolidated acceptance result.
## Acceptance rule
WS-10 may be marked complete only when one authoritative run against the
current `main` commit demonstrates the real Redox guest completing SSH KEX,
pinned-host-key verification, authentication, SFTP initialisation, scheme
registration, the complete filesystem contract, and symlink confinement.
Host tests, cross-compilation, package publication, TCP reachability, and
server-side KEXINIT transmission are necessary intermediate evidence, not
substitutes for this gate.
**Development policy:** finish the source audit and implementation before
starting the next guest build. Do not use repeated full guest builds as a
step-by-step debugging loop.
## Run 84: verifier and transport correction
- [x] Inspect guest evidence and OpenSSH DEBUG3 log for run 84.
- [x] Identify the foreground negative-test command timing out before it can
  report host-key rejection; server received guest identification and sent
  KEXINIT but did not receive the client's KEXINIT.
- [x] Remove forced-blocking libssh2 workaround.
- [x] Drive libssh2 handshake nonblocking, retry EAGAIN with a bounded
  monotonic timeout, and restore blocking mode after successful KEX.
- [x] Enable libssh2 diagnostics during the wrong-host-key test and assert
  explicit host-key rejection rather than merely matching process exit.
- [ ] Validate the corrected handshake and host-key rejection on real guest.
- [ ] Confirm subsequent synchronous SFTP operations work after mode restore.
## Socket-mode restoration audit
- [x] Confirm `ssh2::Session::set_blocking` changes libssh2 API mode but does
  not itself toggle the underlying socket descriptor.
- [ ] Verify real Redox guest SFTP read/write/stat and directory operations
  after the mode transition.
- [x] Verify Redox netstack returns EAGAIN for nonblocking reads and exposes
  readiness notifications to libssh2's internal wait path.
- [x] Keep the socket physically nonblocking after libssh2 transport startup;
  use libssh2 blocking API mode to wait for readiness and enforce timeouts.
- [ ] Verify libssh2's internal readiness wait and request timeout during the
  real guest filesystem suite.
## Run 85 diagnostic recovery
- [x] Confirm cache invalidation rebuilt libssh2 after removal of the forced
  blocking macro.
- [x] Confirm the guest still stalled after server KEXINIT; no client KEXINIT
  reached OpenSSH before the harness ended the guest.
- [x] Correct the negative host-key test so it runs in the background and
  retrieves the daemon's own libssh2 diagnostic log and process list.
- [ ] Use the captured libssh2 trace and blocked direction from the updated
  background negative-test verifier to identify any remaining handshake stall.
- [x] Set `O_NONBLOCK` on the original descriptor using `fcntl(F_GETFL/F_SETFL)`;
  avoid relying on the generic Rust wrapper's `ioctl(FIONBIO)` implementation.
- [ ] Confirm the guest handshake returns EAGAIN rather than blocking, then
  completes KEX and uses libssh2 readiness waits for subsequent SFTP I/O.
- [x] Use `fcntl(F_GETFL/F_SETFL)` on the original TCP descriptor to set
  `O_NONBLOCK` before libssh2 negotiation.
- [x] Keep the socket nonblocking for the session lifetime and use libssh2's
  blocking API mode for readiness waits and request timeouts.
- [ ] Confirm this exact mode reaches the guest libssh2 receive path and the
  negative host-key check completes.
## Run 95 diagnostic-window correction
- [x] Confirm the wrong-key daemon starts and reaches the libssh2 handshake
  setup on the real guest.
- [x] Identify that the verifier terminated the process before the configured
  ten-second handshake timeout could emit its terminal diagnostic.
- [x] Extend the negative-test observation window to twelve seconds.
- [ ] Inspect the resulting timeout / blocked-direction evidence and correct
  the transport defect identified by it.