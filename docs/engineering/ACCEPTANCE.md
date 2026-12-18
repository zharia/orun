# Engineering acceptance and diagnostics

## Purpose

Use one evidence-producing runner for inexpensive checks and protocol integration. The Redox guest remains the authoritative OS-level acceptance gate; a successful host test or package build must never be reported as proof that the Redox scheme works.

## Run checks

Fast checks:

```sh
python3 engineering/acceptance/run.py --stage fast
python3 engineering/acceptance/report.py .orun/evidence/acceptance/fast-results.json
```

The host OpenSSH protocol stage uses a prepared OpenSSH server and requires all six ORUN_SFTP_TEST_* environment variables listed in engineering/acceptance/manifest.toml:

```sh
python3 engineering/acceptance/run.py --stage host-integration
```

The live test is deliberately ignored by ordinary cargo test invocations. The dedicated runner opts into it explicitly, preventing a missing test server from being mistaken for a passing integration test.

## Evidence model

Each check emits a log and a versioned JSON result. The report records pass, fail or blocked separately, elapsed time and evidence path. A blocked check (for example, missing server credentials) is not a pass.

Use engineering/acceptance/classify_failure.py path/to/job.log for a first-pass classification. Classifications are heuristic; retain and inspect the full log before changing code.

The daemon emits structured SFTP state events alongside its human-readable trace. The schema is engineering/diagnostics/sftp-event.schema.json; normalise and validate them with engineering/diagnostics/normalise_sftp.py path/to/daemon.log --output .orun/evidence/diagnostics/sftp-events.jsonl. Events carry a process-session identifier and monotonic timestamp, and never include credentials.

Use engineering/diagnostics/collect.py --output .orun/evidence/diagnostics --input guest=path/to/guest.log to collect files. Text diagnostics are redacted for common secret patterns and private-key blocks. Files whose names resemble private keys, password/secret/token stores or environment files are excluded. Review the bundle before publishing it; automated redaction cannot guarantee removal of every secret or personal datum. The collector and failure classifier have unit tests in tests/engineering.

## WS-10 transport replacement: libssh2

The Russh implementation and its post-KEX guest diagnostics are historical. The production choice is now the blocking libssh2 client through the Rust `ssh2` bindings. The daemon keeps the existing synchronous `RemoteFileSystem` contract and does not instantiate Tokio or an async SSH runtime.

The Redox Cookbook already packages libssh2 1.10.0 against `openssl3`. The daemon recipe depends on that package and sets `LIBSSH2_SYS_USE_PKG_CONFIG=1` and `OPENSSL_NO_VENDOR=1`, preventing `libssh2-sys` and `openssl-sys` from silently compiling private copies. The adapter workflow validates the Cookbook patch, exercises the complete host OpenSSH contract, and cross-compiles the Redox scheme adapter for `x86_64-unknown-redox`. The daemon's native libssh2 linkage is built through the Cookbook package environment, not the host-runner cross-check.

Host tests and target compilation are necessary, not guest acceptance. The manual WS-10 guest workflow now builds and installs only the production daemon package; the direct-Russh probe package and its execution path are no longer part of acceptance. A fresh guest run must prove the complete authentication, host-key, scheme registration, filesystem and confinement contract using libssh2.

## Redox cache contract

engineering/cache/validate-redox.sh validates the configured upstream, exact pinned revision and generated .config without mutating the cache. OCI image IDs are recorded when Podman is available. A cache miss is an explicit bootstrap condition; an incompatible restored cache is discarded and rebuilt from the pinned source; a cache is never used without provenance validation.

The Redox image itself must be verified against its build-produced SHA-256 evidence. Never treat a cache key as provenance or integrity proof.

The guest-acceptance and manual image-build workflows use the pinned Redox configuration fingerprint as the broad compatibility boundary. Application source edits do not invalidate the full Redox build tree; Cargo's own fingerprints rebuild changed application crates incrementally. A fingerprint mismatch retains the pinned source checkout and reusable OCI base image but discards incompatible compiled Redox outputs. The workflows persist the fingerprint and save reusable state after interrupted or failed builds where possible, so a subsequent run can resume rather than restart the entire toolchain build.

The libssh2 backend maps the transport-neutral append option to SFTP `OpenFlags::APPEND`; this is essential because SFTP append writes are server-side append operations, not client-side offset calculations. The live OpenSSH round-trip acceptance test verifies append across close/reopen and must preserve the original bytes.

The Redox container mounts `build/podman` over `/root`. This is not merely an arbitrary cache directory: upstream `podman/rustinstall.sh` installs rustup, the Rust toolchain, sccache, just and cbindgen into that home directory. Mounting an empty directory hides any image contents under `/root`, and the build then fails with missing `rustup`/`rustc`. The guest workflow and local build entrypoint therefore call `scripts/redox/ensure-container-toolchain.sh` after registering a restored `redox-base` image. It bootstraps the upstream tools only when missing, verifies the executables, and leaves them inside the persisted cache for subsequent runs. Run 44 confirmed the intended warm-cache path: the container reported `Redox container toolchain cache is complete; reusing it`, then reported Rust 1.100.1 and sccache 0.15.0 without bootstrapping. The run saved a new run/attempt-scoped cache containing approximately 15 GiB of Redox build state and a 618 MiB OCI base image.

The guest verifier must respect Ion's command syntax rather than assuming POSIX shell semantics. Keep repository setup as discrete commands: create `/etc/pkg.d`, write the repository URL as a plain line to `/etc/pkg.d/50_orun`, then invoke `pkg test`. Redox `pkg` reads each non-comment line in files under `/etc/pkg.d` as a repository URL; no additional repository-configuration command is required. Generated SFTP TOML values are double-quoted with Ion-aware escaping. Run 44 passed package compilation/publication, cache restoration and save, and the real host OpenSSH protocol stage, but the guest stage stopped before `pkg test` because the verifier referenced an undefined `repo_config` variable. The subsequent fix removes that stale reference. Consequently, neither package installation nor `/scheme/sftp` behaviour has yet been exercised by this run. A host-side OpenSSH pass and a successful package build do not bypass the live guest acceptance gate.

Host Cargo registry and Git checkouts, the Redox build tree and the OCI base image are cached together. Cache snapshots use run/attempt-scoped keys because GitHub cache entries are immutable; the fingerprint restore prefix lets each subsequent run restore a compatible snapshot and publish a newer one, including after a failed or interrupted build. The guest workflow exports `redox-base` to an OCI archive before saving the snapshot.


## Historical guest findings from the superseded Russh implementation

Run 44 ([CI run](https://github.com/zharia/orun/actions/runs/50125537226)) established three useful facts: the restored container toolchain is reusable without bootstrap; the package build and signed repository publication succeed; and the host OpenSSH transport contract, including append semantics, passes. Its guest stage failed in the test harness before repository testing, with `NameError: name 'repo_config' is not defined`. The repository URL had already been written to `/etc/pkg.d/50_orun`; Redox `pkg` consumes that file directly, so the stale extra command was removed. This is a harness correction, not a demonstrated Redox package-manager or SFTP-scheme failure. The next guest run must establish repository reachability, package installation, daemon startup, `/scheme/sftp` registration, and the full filesystem contract before WS-10 can be marked complete.

## Run 48/49 finding: Redox channel-success delivery

Runs 48 ([CI run](https://github.com/zharia/orun/actions/runs/50133196974)) and 49 ([CI run](https://github.com/zharia/orun/actions/runs/50134717105)) both passed image verification, package build/publication, guest repository testing, package installation, host-key rejection, TCP reachability, SSH key exchange and password authentication. The verifier import regression is now covered by an executable unrelated-working-directory smoke test, which passed Engineering Acceptance run 28.

The remaining failure was isolated to subsystem startup. The guest trace showed the SFTP subsystem request being queued, but no channel-success message reached the Redox client. Independently, the OpenSSH server log confirmed receipt of the subsystem request and startup of `internal-sftp`. The daemon then timed out before SFTP INIT, and `/scheme/sftp` remained unavailable. This is a Redox/Russh channel-reply delivery problem, not a package, TCP, host-key or password-authentication failure.

The Redox target now sends the subsystem request without requesting the optional SSH channel reply and treats the mandatory SFTP INIT/VERSION exchange as the definitive readiness test. Other targets retain the explicit channel-success acknowledgement path. This is a protocol-compatible target-specific workaround: failure to start SFTP still fails the INIT exchange. The next guest run must validate this change and then exercise the full filesystem contract. WS-10 remains open until that run passes.

## Host-side SFTP scheme tests

The Redox adapter is testable without booting Redox or rebuilding its base system. Its host test suite constructs the real `SftpScheme`, registers an in-memory `RemoteFileSystem`, and invokes the actual `SchemeSync` handlers directly. This exercises scheme path resolution, directory handles, open flags, read/write/append, rename, unlink, truncation, metadata, directory enumeration, sync and handle lifecycle. It deliberately does not call `serve()`, create a Redox scheme socket, or claim to validate Redox kernel registration.

Run the focused suite with the pinned nightly toolchain:

```sh
cargo +nightly test --manifest-path crates/orun-sftp-redox/Cargo.toml
```

The WS-10 adapter workflow runs this host suite before Redox scheme-adapter cross-compilation. Remote symlink confinement is a libssh2-backend responsibility and is covered by the host OpenSSH integration tests as well as guest acceptance.

## CI policy

The fast workflow runs formatting, transport-independent tests, libssh2 backend unit tests and Python syntax checks. Host OpenSSH protocol tests are an explicit stage, using a real server. The Redox guest workflow remains the final acceptance gate and must retain its guest console, daemon, OpenSSH, package repository and structured result evidence.

Failure domains are classified as infrastructure, cache, toolchain, package, SSH authentication, SSH protocol, filesystem, test harness or unclassified. Classification does not replace root-cause analysis.

## Change selection

The manifest associates checks with changed-path patterns. CI fetches sufficient history to select only the relevant fast checks; if Git cannot establish the base comparison, the runner deliberately falls back to the complete stage. The framework self-tests run for every fast-stage invocation. The complete SFTP guest workflow remains a separate, authoritative acceptance gate. Security-sensitive changes to authentication, host-key verification, path handling or scheme registration must run both host protocol integration and Redox guest acceptance.


## Implementation references

- [Acceptance manifest](../../engineering/acceptance/manifest.toml)
- [Acceptance runner](../../engineering/acceptance/run.py)
- [Failure classifier](../../engineering/acceptance/classify_failure.py)
- [Evidence collector](../../engineering/diagnostics/collect.py)
- [SFTP event schema](../../engineering/diagnostics/sftp-event.schema.json)
- [OpenSSH acceptance launcher](../../tests/sftp/run-openssh-acceptance.sh)
- [Redox cache validator](../../engineering/cache/validate-redox.sh)


## Run 45 finding: SSH key comments and Ion expansion

Run 45 ([CI run](https://github.com/zharia/orun/actions/runs/50128846155)) advanced beyond the previous verifier failure. The guest successfully reached the published repository, completed repository testing and installed the SFTP daemon package; the host OpenSSH protocol acceptance also passed. The guest verifier then stopped while writing the deliberately incorrect host-key profile. The generated OpenSSH public-key line included its optional comment (for example, `root@runner-host`). Embedding that comment inside an Ion double-quoted command caused Ion to interpret the host portion as variable expansion. This was a guest-harness quoting defect, not a host-key verification failure.

The verifier now normalises each public key to its algorithm and base64 key blob before constructing either TOML profile. The optional authorized_keys comment is discarded because it is not part of the cryptographic key. The shared normaliser rejects malformed public-key inputs, and acceptance unit tests cover both comment removal and malformed input. This also removes a class of runner-hostname-dependent failures rather than hard-coding the hostname seen in run 45.

The next guest run must still prove wrong-key rejection, successful pinned-key authentication, TCP reachability, daemon startup, `/scheme/sftp` registration, and the read/write/append/rename/unlink/directory/symlink contract. Run 45 did **not** reach those assertions; package installation is now evidenced, but live scheme acceptance remains open.

## Run 46 finding: missing verifier import

Run 46 ([CI run](https://github.com/zharia/orun/actions/runs/50130726994)) passed Redox image verification, package build and publication, repository testing, guest package installation, and the host OpenSSH protocol stage. The guest verifier then failed before the wrong-host-key assertion with `NameError: name 'public_key_material' is not defined`. The SSH key normaliser had been added to `engineering/acceptance/ssh.py` and covered by unit tests, but the guest verifier called it without importing it.

The verifier now imports the shared helper and explicitly adds the repository root to `sys.path` based on its own file location. This avoids depending on Python's launch-directory path behaviour when invoked as `python3 tests/redox/verify-sftp-guest.py`. The framework now executes the verifier's real `--help` entry point from an unrelated working directory with a stub `pexpect` module, so repository-package import resolution is tested in the same invocation shape as CI rather than inferred from source text. The verifier also reports its computed repository root, helper-file presence and `sys.path` if the import fails. Run 46 therefore proves package installation but does not prove wrong-key rejection, successful pinned-key authentication, or live `/scheme/sftp` filesystem operations. The corrected verifier must be exercised by the next guest run.


## Redox SFTP package source identity

The guest acceptance workflow must build `orun-sftp-daemon` from the same Ọ̀run commit being tested. The Redox cookbook recipe is a separate Git source, so its revision must be set to the workflow checkout SHA after the pinned Redox checkout is prepared and before the package build starts. The workflow validates this pin before invoking the cookbook build. A successful package build from an older recipe revision is not evidence for the current client transport implementation.


## Superseded Russh guest result

The previous Russh daemon completed TCP connection, key exchange and host-key verification but stalled before authentication. Run 62's wake/poll instrumentation narrowed the failure to the Russh session driver. That implementation and all direct-Russh probes have been removed. No further diagnosis or remediation of Russh is planned.

The active transport is libssh2. Its host OpenSSH filesystem contract now passes, the scheme adapter cross-compiles for Redox, and the package recipe validates against the pinned Cookbook source. The remaining work is to build the daemon with the Cookbook's target libssh2/OpenSSL 3 packages and complete the manual unmodified-guest acceptance workflow.


## WS-10 current acceptance status — 2026-12-18

The libssh2 migration and its diagnostic instrumentation are on `main` at
`0644610c42f39ce8a6f1a76c9fc53fac1f1b7d68`. All five push-triggered workflows
for this exact commit completed successfully:

- [Engineering acceptance, run 50203277718](https://github.com/zharia/orun/actions/runs/50203277718).
- [Basic Testing, run 50203277780](https://github.com/zharia/orun/actions/runs/50203277780).
- [Integration Testing, run 50203277649](https://github.com/zharia/orun/actions/runs/50203277649).
- [Website deployment, run 50203277746](https://github.com/zharia/orun/actions/runs/50203277746).
- [WS-10 scheme adapter and libssh2 host acceptance, run 50203277638](https://github.com/zharia/orun/actions/runs/50203277638).

The WS-10 workflow completed every step successfully: native adapter API tests,
Cookbook patch validation, the complete libssh2/OpenSSH backend contract,
Redox adapter cross-compilation, daemon configuration/secret tests, and
deterministic lockfile publication.

These results establish host-side and cross-compilation acceptance only. They
do **not** establish that libssh2 completes its SSH handshake inside an
unmodified Redox guest. The latest guest evidence remains run
[50201102954](https://github.com/zharia/orun/actions/runs/50201102954), which
timed out during key exchange after the host received the guest identification
and sent KEXINIT. The current trace-enabled build has not yet been exercised by
a subsequent guest run.

The authoritative guest workflow,
[WS-10 Redox guest SFTP integration (main acceptance)](https://github.com/zharia/orun/actions/workflows/ws10-redox-sftp-guest.yml),
supports both automatic push-triggered acceptance and manual dispatch. A fresh
run against the corrected transport implementation is still required. Do not close WS-10 or describe the feature as guest-accepted until
the probe, daemon startup, scheme registration, and full filesystem and
symlink-confinement assertions pass in that guest.


## WS-10 Redox libssh2 socket-readiness investigation

The guest evidence does not support treating
`HAVE_DISABLED_NONBLOCKING` as the fix. The latest package build (run
50247798669) rebuilt Redox's libssh2 1.10.0 recipe. Its configure output
selected `O_NONBLOCK`; the configure summary reported compiler flags
`-g -O2`. The build log does not establish that
`HAVE_DISABLED_NONBLOCKING` was defined. Earlier wording that described this
macro as the targeted correction is withdrawn.

The latest guest run still fails the negative wrong-host-key check. OpenSSH
receives the guest's `libssh2_1.10.0` identification, sends KEXINIT, and then
sees the client close without completing key exchange. The guest daemon log
contains startup and trace-enable messages but no handshake completion,
timeout, or host-key rejection diagnostic. The verifier waited twelve seconds
for the configured ten-second timeout before collecting the log. The evidence
therefore indicates that the handshake call is not returning to its bounded
EAGAIN loop; it does not prove the server packet reached the guest socket.

The backend now reapplies `O_NONBLOCK` after attaching the TCP stream to
libssh2 and after setting libssh2 API mode to nonblocking. It verifies the
descriptor flags with `fcntl(F_GETFL)` and emits the effective value before
entering the handshake loop. This removes ambiguity about whether stream
attachment or libssh2 mode setup changes the physical descriptor state. The
next consolidated guest acceptance must establish that the handshake returns
EAGAIN rather than blocking, then demonstrate KEX, pin rejection,
authentication, scheme registration, and filesystem operations.

## WS-10 latest guest result — 2026-12-18 (run 50239233766)

The automatic guest acceptance run for `d74b5d0e126951cf352a509d98e1fd30e4b138ee`
completed in approximately nine minutes and failed at the live SSH handshake.
The package repository was built and published, the unmodified guest installed
and launched the daemon, and the daemon reached the configured SSH endpoint.
The server received the guest's SSH identification and sent KEXINIT; the
libssh2 client then timed out waiting for inbound data. The daemon never
registered `/scheme/sftp`, so no guest filesystem operation was exercised.
See [run 50239233766](https://github.com/zharia/orun/actions/runs/50239233766).

The guest log also reports Redox netstack's unsupported
`setsockopt(... TCP_NODELAY ...)` operation. The current evidence does not
establish that this warning causes the KEX failure; it must not be presented
as the root cause. Nor does the presence of `HAVE_DISABLED_NONBLOCKING` in
the Cookbook recipe prove that the target libssh2 binary was compiled with
that macro or that the resulting socket I/O semantics are correct.

**Correction to the preceding socket-readiness note:** the macro was a
hypothesis-driven portability change, not a demonstrated fix. Run 82 shows
that the KEX timeout persists with that change present. The earlier wording
that described it as the targeted correction was premature and is superseded
by this result. The server-side KEXINIT log proves that the server sent the
packet; without guest-side packet capture or syscall-level receive evidence,
we cannot yet say whether the packet was dropped in the virtual network,
not surfaced by Redox netstack, or mishandled by the client socket/readiness
path.

The guest workflow timeout is capped at 30 minutes. Run 82 completed in under
ten minutes, so the timeout cap is not the cause. Do not initiate another
guest build until the implementation audit checklist is closed and a specific
transport correction is ready for one consolidated acceptance run.

WS-10 remains **not guest-accepted**. The next engineering action is to
establish the exact target libssh2 build configuration and trace the inbound
TCP path from the Redox socket receive operation through libssh2's handshake.
The unsupported TCP_NODELAY option should be handled deliberately (or
documented as an expected unsupported optimisation), but must not be conflated
with the KEX failure without evidence.


## WS-10 libssh2 portability patch correction — 2026-12-18

Source review of the upstream libssh2 1.10.0 `session.c` established that the
previous `HAVE_DISABLED_NONBLOCKING` definition did not necessarily override
the earlier `HAVE_O_NONBLOCK`, `HAVE_FIONBIO`, and related portability
branches. The Redox Cookbook recipe patch now modifies the target
`session.c` translation unit to suppress those nonblocking probes when
`HAVE_DISABLED_NONBLOCKING` is enabled. This makes libssh2's existing
disabled-nonblocking branches reachable and consistent in both
`session_nonblock()` and `get_socket_nonblocking()`.

The correction is committed on `main` at
`83648eb341b964c2f836ed3cce729f149339e9b2`. This is a source-level correction
to the ineffective prior patch, **not yet a proven guest transport fix**.
The target package has not been rebuilt with this correction and no new guest
run has been started. Effective target compile flags and the actual blocking
socket behaviour remain to be evidenced. The KEX failure remains open.


## WS-10 run 84 findings and transport change — 2026-12-18

Guest acceptance run 84 (`50241911212`, commit
`0721b783771f115587a895991d4e27810d98a369`) passed host acceptance, package
publication, guest package installation, and daemon launch, but failed during
the negative wrong-host-key test. The verifier ran the daemon in the foreground
and waited 30 seconds for it to exit. The SSH server log shows a guest
`libssh2_1.10.0` connection, server KEXINIT transmission, and no client
KEXINIT before the verifier timed out and QEMU was terminated. The TCP_NODELAY
warning is non-fatal and is not the cause established by this run.

The forced-blocking portability workaround is removed. Redox netstack's TCP
scheme has an explicit nonblocking path (`O_NONBLOCK` returns EAGAIN when no
bytes are available) and readiness notifications, while blocking reads are
deferred through the scheme wait queue. The backend now drives libssh2's SSH
handshake in nonblocking mode, retries EAGAIN with a bounded monotonic timeout,
and restores synchronous blocking mode only after negotiation. This avoids
depending on the blocking-read wakeup path during KEX.

The negative host-key acceptance step now enables libssh2 diagnostics before
launching the daemon and asserts explicit host-key rejection after handshake.
It therefore distinguishes a real pin rejection from a transport stall. This
change is not yet guest-verified; the next consolidated acceptance result is
authoritative.


## WS-10 run 85 source recheck

The host-side SFTP adapter / OpenSSH contract completed successfully on
`36531ff0203e44677b88ba5f45e1927ee60c133c`. The focused libssh2 unit tests
passed (3/3), the OpenSSH integration test binary built, Python syntax checks,
acceptance-framework tests, and documentation-link checks passed. The fast
engineering gate identified only rustfmt differences in the new handshake
helper; those formatting changes are corrected in the follow-up commit.
The separate Basic Testing run also identified trailing whitespace in the
audit checklist; that was removed in commit
`135d17c8e43dba1e6bbdbdab546145615ecfbc4c`.


## libssh2 socket-mode restoration detail

A final source-level review of ssh2 0.9.7 / libssh2 1.10.0 established that
`Session::set_blocking()` changes libssh2's API mode only; it does not change
the underlying descriptor's `O_NONBLOCK` state. The backend retains the socket in nonblocking mode after KEX and switches only
libssh2's API mode back to blocking. Libssh2 then waits internally for socket
readiness on EAGAIN, using the configured operation timeout. The guest
acceptance result must verify both KEX and subsequent filesystem operations;
handshake success alone is insufficient.


## Redox descriptor mode semantics

The initial mode-restoration implementation used a duplicated `TcpStream`.
Source inspection of Redox netstack's `fcntl(F_SETFL)` showed that
`O_NONBLOCK` is stored on each scheme descriptor, not shared across dup'd
handles. The duplicate therefore could not restore the descriptor owned by
libssh2. The backend now captures the original raw descriptor before handing
the stream to `Session`, changes that exact descriptor with `fcntl(F_GETFL /
F_SETFL)` after KEX, and then restores libssh2's API blocking mode. The
temporary duplicated-descriptor approach has been removed.


The final design does not require a direct `libc` dependency; the existing
lockfiles retain only the transitive libc dependency brought in by ssh2.


## WS-10 current CI snapshot — commit `009e33577cf6cbdb254caa0925f7e32229897763`

- Integration Testing: passed.
- Basic Testing: running at the time of this record.
- Fast Engineering Acceptance: passed.
- Redox scheme adapter / libssh2 host acceptance: running.
- Real Redox guest acceptance: queued behind the earlier guest run.

The earlier run-85 guest job is still executing against the intermediate
nonblocking-handshake implementation. The authoritative guest validation for
the current original-descriptor mode-restoration implementation is the
acceptance run associated with commit `009e335`. WS-10 remains open until
that guest demonstrates host-key rejection, successful authentication,
scheme registration, and the filesystem contract.


## Final libssh2 socket-mode contract

The backend now follows libssh2's intended synchronous-I/O model: the socket
remains physically nonblocking after transport startup, while
`Session::set_blocking(true)` selects libssh2's blocking API behaviour.
Libssh2 handles EAGAIN internally by waiting for socket readiness and applying
the configured timeout. The explicit raw-descriptor `fcntl` restoration and
its direct `libc` dependency have been removed. This avoids defeating
libssh2's readiness wait and preserves bounded synchronous SFTP operations.


## WS-10 run 85 guest result

Run 85 (`50245704294`, commit `36531ff0`) rebuilt libssh2 from the updated
Cookbook recipe: the cache validator detected changed build inputs, discarded
the compiled outputs, and the Cookbook reported `cook libssh2 - successful`.
The guest still stalled during the wrong-host-key connection: OpenSSH received
the guest's libssh2 1.10.0 identification and sent KEXINIT, but did not receive
the client's KEXINIT before QEMU was terminated. Package publication and
installation succeeded.

The verifier's foreground negative-test invocation prevented it from reading
the daemon's redirected diagnostic log when the handshake stalled. That is an
observability defect in the verifier, not evidence that the host-key check
itself is wrong. The verifier now launches this negative test in the
background, captures the daemon log and process list after a bounded interval,
and terminates any stuck test process. This will expose the exact libssh2
failure/blocked direction on the next guest acceptance run.


## Explicit Redox nonblocking socket setup

The guest trace still stalled before the client KEXINIT despite the libssh2
handshake loop being in API-nonblocking mode. The earlier attempt to call
`TcpStream::set_nonblocking(true)` was superseded after inspection of the
pinned Rust standard library showed that its generic Unix implementation uses
`ioctl(FIONBIO)`. The backend now sets `O_NONBLOCK` directly on the original
descriptor with `libc::fcntl(F_GETFL/F_SETFL)`, using the interface explicitly
implemented by Redox netstack. Libssh2's API mode is switched back to blocking
after KEX while the physical socket remains nonblocking, so subsequent
synchronous SFTP calls use libssh2's readiness-wait path.


## WS-10 run f811 fast-check result

The fast engineering gate on `f8114647` passed the OpenSSH test build,
libssh2 unit tests, acceptance-framework tests, and documentation-link checks.
Its only failure was a rustfmt layout difference in the new
`TcpStream::set_nonblocking(true)` error diagnostic. The formatting has been
corrected; no functional test failure was reported by this fast stage.


## Direct Redox socket mode control

The pinned Redox Rust standard library's generic Unix
`TcpStream::set_nonblocking()` implementation uses `ioctl(FIONBIO)`. The
Redox netstack socket scheme explicitly implements `fcntl(F_GETFL/F_SETFL)`
and checks the descriptor's `O_NONBLOCK` flag in its TCP read/write paths.
The backend therefore sets the original socket descriptor nonblocking with
`fcntl` before passing it to libssh2. It leaves that descriptor nonblocking
for the session lifetime; `Session::set_blocking(true)` selects libssh2's
synchronous API behaviour and internal readiness waits. The direct `libc`
dependency is recorded in both lockfiles.


The Redox Cookbook configure output from run 85 confirms
`checking non-blocking sockets style... O_NONBLOCK`, and confirms both
`poll` and `select` are available to libssh2's readiness-wait implementation.


## WS-10 current implementation validation — commit `1ac7388f`

- Integration Testing: passed.
- Basic Testing: passed.
- Engineering Acceptance: passed.
- Redox scheme adapter / libssh2 host acceptance: running at the time of this record.
- Real Redox guest acceptance: running at the time of this record.

The current guest run uses direct `fcntl(F_GETFL/F_SETFL)` to set the
connected descriptor nonblocking, the bounded EAGAIN handshake loop, libssh2
blocking API mode for internal readiness waits, and the background diagnostic
capture for the wrong-host-key case. No guest acceptance claim is made until
the negative pin test and full filesystem contract pass.


## WS-10 run 95 diagnostic timing

Run 95 (`50247798669`, commit `1ac7388f`) passed package build/publication,
guest package installation, host OpenSSH integration, and workflow setup. The
negative-key daemon launched and wrote its startup and libssh2-trace-enabled
diagnostics, but the verifier inspected its log after five seconds and then
terminated it. The profile's configured handshake timeout is ten seconds, so
this run ended before the daemon could emit its terminal timeout and blocked
direction. The verifier now waits twelve seconds before collecting the log and
process list. This is a diagnostic-window correction; it does not claim the
transport has been fixed.


## Guest handshake-call observability

The guest negative-key verifier now distinguishes four stages: descriptor
mode verification, entry into the first libssh2 handshake call, return from
that call, and eventual pinned-host-key rejection. The daemon emits markers
immediately before and after the first call. The evidence artifact also
preserves the exact Redox libssh2 recipe, configure log/status, and generated
`libssh2_config.h`, including the effective nonblocking feature macros.
This makes the next consolidated run capable of distinguishing a blocking
libssh2 call from a returned-but-stalled nonblocking state without another
debug-only guest build.
