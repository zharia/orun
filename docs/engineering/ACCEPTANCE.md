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
Host tests and target compilation are necessary, not guest acceptance. The manual/one-shot WS-10 guest workflow now builds and installs only the production daemon package; the direct-Russh probe package and its execution path are no longer part of acceptance. A fresh guest run must prove the complete authentication, host-key, scheme registration, filesystem and confinement contract using libssh2.
## Redox cache contract
engineering/cache/validate-redox.sh validates the configured upstream, exact pinned revision and generated .config without mutating the cache. OCI image IDs are recorded when Podman is available. A cache miss in the guest SFTP workflow may bootstrap the pinned Redox source and package-build toolchain solely to compile the Ọ̀run SFTP package. It must not invoke the full OS target, `make all`, `scripts/redox/build.sh`, or produce a replacement disk image. An incompatible cache is rejected rather than trusted. The guest disk image always comes from a successful published Build Redox artifact and is checked against its recorded SHA-256 and kernel ABI; if no compatible artifact exists, acceptance fails closed.
The Redox image itself must be verified against its build-produced SHA-256 evidence. Never treat a cache key as provenance or integrity proof. Before the guest package build, the workflow rewrites the Cookbook recipe's `source.rev` to the triggering `GITHUB_SHA`; the patch's pinned revision is a fallback only. Basic CI fetches that fallback and compares every compiled SFTP package source, lockfile and example configuration against current `main`. Guest evidence records both the Redox source revision and the exact Ọ̀run package source revision.
The guest-acceptance and manual image-build workflows use the pinned Redox configuration fingerprint as the broad compatibility boundary. Only the manual image-build workflow may create a Redox disk image, and it requires an explicit task-specific build reason. Guest acceptance may compile the application package against cached toolchain state but never rebuilds the OS image. Application source edits do not invalidate the full Redox build tree; Cargo's own fingerprints rebuild changed application crates incrementally. A fingerprint mismatch retains the pinned source checkout and persistent container `/root` toolchain home but discards incompatible compiled Redox outputs. The OCI base container is rebuilt from its pinned Containerfile when absent; this is package-build infrastructure, not a Redox OS image build. The workflows persist the fingerprint and save reusable state after interrupted or failed builds where possible, so a subsequent run can resume rather than restart the entire toolchain build.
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
**Status: OPEN — real Redox guest SSH handshake is not yet accepted.**
Current implementation baseline:
`25dfa1d8d76cb9cfd2c2cdcb7fdb3e2d0738e2f6`.
### Confirmed from the latest guest run
Guest acceptance run 95
([50247798669](https://github.com/zharia/orun/actions/runs/50247798669))
completed package build and publication, installed the package into the
unmodified Redox guest, and launched the daemon. The host OpenSSH integration
contract passed. The negative wrong-host-key check failed before host-key
verification could be reached.
The OpenSSH DEBUG3 log records the guest client identification
(`libssh2_1.10.0`), server KEXINIT transmission, and client connection close.
The guest daemon log records process startup, stderr redirection, outbound
profile setup, and libssh2 trace activation, but no handshake-call return,
KEX completion, timeout, or host-key rejection. The verifier waited twelve
seconds for the configured ten-second handshake timeout before collecting
the log. It therefore did not simply terminate the process too early.
The Redox libssh2 1.10.0 package was rebuilt during this run. Configure selected
`O_NONBLOCK`; its summary showed compiler flags `-g -O2`. This does not prove
that `HAVE_DISABLED_NONBLOCKING` was defined, and that macro is not accepted
as the established root cause. The unsupported TCP_NODELAY option remains a
non-fatal warning unless future evidence demonstrates otherwise.
### Current transport implementation
The backend now applies `O_NONBLOCK` through Redox's supported
`fcntl(F_GETFL/F_SETFL)` interface after the TCP stream has been attached to
libssh2 and after libssh2 API mode is set nonblocking. It verifies the
descriptor flags before negotiation.
The verifier and daemon now mark entry into and return from the first
`session.handshake()` call. It classifies failure at the descriptor, call-entry,
call-return, or host-key-verification stage. The evidence workflow now preserves
the Redox libssh2 recipe, configure log/status, generated configuration header,
and effective socket-mode feature macros. These additions are committed but
have not yet been exercised by another guest run.
### Remaining acceptance blockers
- Establish whether the first libssh2 handshake call returns or blocks.
- If it returns, capture the exact error/EAGAIN state and blocked directions.
- Correlate guest receive evidence with the server KEXINIT and DEBUG3 trace.
- Complete SSH key exchange and demonstrate rejection of the deliberately
  incorrect pinned host key.
- Demonstrate successful pinned-host-key verification, authentication,
  SFTP subsystem setup, and `/scheme/sftp` registration.
- Run the complete guest filesystem contract and symlink-confinement checks.
- Complete the remaining daemon lifecycle, errno, handle-cleanup, and
  timeout audit items in
  [WS-10 implementation audit](WS-10-IMPLEMENTATION-AUDIT.md).
The guest workflow remains capped at 30 minutes. Do not mark WS-10 complete
based on host tests, package publication, TCP reachability, or server-side
KEXINIT transmission. One consolidated guest acceptance run against the
completed implementation is the acceptance gate.
## Remote-root confinement security boundary
The client rejects lexical traversal, resolves existing paths with SFTP
REALPATH, checks component-boundary containment beneath the configured
remote root, canonicalises parent directories for new paths, and rejects
symlink targets that resolve outside that root. Host integration covers
ordinary symlink-escape attempts.
This is client-side path confinement, not an atomic server-side sandbox.
SFTP v3 exposes path-based operations and does not provide a portable
`openat`-style operation relative to a pinned remote directory handle.
A remote process with permission to mutate the same directory tree can race
the client's REALPATH check and subsequent OPEN/RENAME/UNLINK operation.
For adversarial multi-user deployments, configure the remote SSH account
with a server-side chroot or equivalent filesystem export boundary rooted at
the intended directory. Do not represent the client-side check alone as a
defence against a malicious concurrent writer with the same remote account.
## WS-10 run f681 transport finding
Guest run `50253470718` confirmed that the connected descriptor remained
nonblocking after libssh2 stream attachment (`fd=5`, flags `0x70000`).
The backend's bounded handshake loop then expired with
`blocked_directions=Inbound`. This proves the nonblocking loop is returning
and waiting for inbound data; the earlier theory that the first handshake call
was simply blocking is not supported by this run.
The SSHD log shows the guest client banner and server KEXINIT transmission,
but no client KEXINIT received before the client closes. The exact point at
which the server's banner/KEXINIT fails to reach or be consumed by the guest
remains unknown. The next guest acceptance commit adds first-call return
markers. A subsequent diagnostic run now captures host loopback TCP packets
for port 2222 to correlate the server's outbound sequence/ACK/payload with the
guest's libssh2 inbound timeout. This capture is scoped to SSH traffic and
does not require rebuilding the Redox image.
## WS-10 Redox receive-flags compatibility correction
Guest run `50253607110` confirms that the descriptor is nonblocking and that
the first `session.handshake()` call returns. The bounded loop then waits
exclusively for inbound data and times out. The generated target
`libssh2_config.h` confirms `HAVE_O_NONBLOCK=1`,
`HAVE_FIONBIO` undefined, and `HAVE_DISABLED_NONBLOCKING` undefined. This
closes the socket-mode hypothesis.
The next source-level incompatibility is in the receive callback flags:
libssh2 1.10.0 uses `MSG_NOSIGNAL` for both send and receive by default.
Redox relibc defines `MSG_NOSIGNAL` as a send-only flag and routes any
non-zero `recvfrom` flags through `recvmsg`; the Redox netstack socket scheme
exposes raw stream reads rather than the serialized `recvmsg` message format.
The resulting receive path is incompatible. The target-only Cookbook patch
now sets `LIBSSH2_SOCKET_RECV_FLAGS(session)` to zero while preserving
`MSG_NOSIGNAL` for sends. This is the next guest acceptance hypothesis to
verify; it is not marked fixed until the guest completes KEX and rejects the
wrong host-key pin.
The first CI application of `0005-libssh2-recv-flags.patch` failed because
the hunk context was too narrow, before the guest stage ran. The patch has
been regenerated against the exact pinned recipe with its full surrounding
context. The host-side Rust scheme tests themselves passed; this was a patch
application failure, not a code/test regression.
## WS-10 packet-capture result — run 6f3
Guest run `50254938845` captured the host loopback TCP stream to the
QEMU user-network proxy for port 2222. The capture contains:
- TCP handshake between the proxy and the local SSHD.
- The 43-byte OpenSSH server identification banner.
- The guest's 24-byte `libssh2_1.10.0` identification.
- The 1,072-byte server KEXINIT payload.
- TCP acknowledgements for both server payloads from the QEMU proxy side.
The SSHD log records no client KEXINIT before the client closes. This proves
the server's response reached the QEMU host-side TCP proxy and was acknowledged
there. It does not, by itself, prove the proxy forwarded the bytes onto the
guest virtual NIC or that the guest socket delivered them to libssh2.
The target receive-flags patch is now corrected and committed. The next
guest run tests whether removing the send-only `MSG_NOSIGNAL` flag from
libssh2's receive callback allows Redox relibc to use its ordinary raw-stream
read path. If KEX still stalls, the next diagnostic is guest-side QEMU NIC
capture or a direct guest raw-banner read; do not revert to blind socket-mode
changes.
The corrected patch still failed CI because its generated `index` line carried
the blob hash from the locally reconstructed recipe rather than the upstream
pinned recipe. The hunk itself now matches the pinned recipe; removing the
stale index metadata makes the patch content-based. This has been checked
against the exact pinned recipe text.
The target-only receive-flags adjustment is now applied by
`scripts/redox/patch-libssh2-recipe.py` after the pinned Redox checkout is
prepared, rather than by a fragile patch hunk against an upstream recipe.
Both local preparation and `check-patches.sh` call the same idempotent helper;
the latter parses the resulting TOML and asserts that the build script contains
the adjustment. This avoids dependence on upstream recipe line layout.
The relibc source asymmetry is material: `sendto()` explicitly removes
`MSG_NOSIGNAL` before selecting its socket I/O path, but `recvfrom()` does
not. Thus the guest can send its client banner successfully while the same
send-only flag on libssh2's receive callback selects `recvmsg()`. The target
recipe adjustment makes the receive callback use flags zero and leaves the
send-side suppression intact.
The receive-flags recipe helper and patch-stack validation passed host CI on
`25dfa1d8`. The real Redox guest acceptance run for that commit is in
progress; no guest filesystem acceptance is claimed yet.
The first target build exposed an error in the recipe adjustment: the sed
command also matched the fallback one-line macro and replaced its following
`#endif`, leaving the header unterminated. The helper now uses an awk
transformation that changes only the first (multi-line) receive macro and
leaves the fallback branch and header guards intact. The target build itself
reached the patched source and failed at this generated-header error; no guest
acceptance was claimed.
The first awk correction used escaped parentheses inside a TOML multiline
basic string. TOML rejected the unsupported escape before the package build.
The transformation now uses awk's literal `index()` prefix check instead,
avoiding backslash escaping entirely while still matching only the first
receive macro.
## TOML recipe parsing failure — run 50259083040
Guest run `50259083040` failed before package compilation. The generated
libssh2 recipe contained an awk regular-expression escape (`\(`) inside a
TOML multiline basic string. TOML rejected that escape while parsing
`recipes/libs/libssh2/recipe.toml`; the guest was never booted and this run
provides no evidence about the receive-flags correction.
The recipe helper was then changed to use awk's literal `index()` prefix
match, avoiding backslash escapes in the generated TOML script. It changes
only the first, multi-line `LIBSSH2_SOCKET_RECV_FLAGS(session)` definition,
preserves the fallback definition, and replaces the continuation line with
`0`. The subsequent guest acceptance run is
`50259249857` against `34d6ed5d`; it is still in progress at the time of
this update. No target-build or guest-protocol success is claimed yet.
## Source audit boundaries
The daemon request loop, close/detach callbacks, backend drop ordering,
directory snapshot cookies, append-after-rename behaviour, unsupported-flag
rejection, and profile-root guards have been reviewed in source and covered
by host-side adapter tests where applicable. The scheme server is synchronous
and serialises requests; concurrent network multiplexing is not implemented.
Remote-root confinement uses canonicalisation but cannot eliminate races
against a hostile server changing symlinks between check and use. These
source-level findings do not satisfy the outstanding real-guest lifecycle,
concurrency, or filesystem acceptance items.
## Redox O_PATH / O_STAT compatibility correction
The guest's first directory lookup used Redox `fstatat`, which relibc
implements by opening the target with `O_PATH | O_CLOEXEC` (and
`O_NOFOLLOW` for `AT_SYMLINK_NOFOLLOW`) before calling `fstat`. The scheme
adapter rejected those flags as unsupported, yielding
`EOPNOTSUPP` despite successful SSH negotiation, authentication, SFTP
initialisation, and scheme registration.
The adapter now accepts Redox `O_STAT` and `O_CLOEXEC`, creates a metadata-only
resource for `O_STAT`, implements follow/no-follow metadata selection, and
returns `EBADF` for read/write attempts on path-only descriptors. Normal
`O_NOFOLLOW` opens now reject symlinks with `ELOOP` while allowing ordinary
files. This addresses the actual guest error reported by run
`50259249857`; the next guest acceptance must verify directory lookup and
the full SFTP filesystem contract.
The scheme's `EOPNOTSUPP` was narrowed to the separate `fcntl_flags` mask:
the adapter accepted `O_CLOEXEC` in ordinary open flags but rejected it when
Redox supplied it in `fcntl_flags`. The adapter now accepts it in either
location, keeps rejecting unsupported status flags such as `O_NONBLOCK`, and
logs rejected flag words plus SFTP readdir failures.
The guest workflow now prioritises package installation and guest acceptance
before saving the 5 GB compressed Redox build cache. Cache saving remains
best-effort and runs after guest evidence upload, so cache-service delays
cannot consume the time reserved for the actual guest contract. The libssh2
evidence step now captures the exact Cookbook source header used by the
compiler and asserts that receive flags are zero while send-side
`MSG_NOSIGNAL` remains intact.
The guest progressed through SSH key pinning, authentication, scheme
registration, directory listing, symlink confinement, dangling-link handling,
and host-file reads. Run `50265546752` (source commit `ecab3a13`) then failed
during Ion's first remote-file redirection. Its captured console reported
`EOPNOTSUPP`; the evidence did not establish that the remote SFTP server had
rejected the OPEN request, so that earlier attribution to SFTP OPEN was
premature. The redundant SFTP `TRUNCATE` flag for newly-created files was
removed independently; existing files still receive TRUNCATE.
The decisive source-level defect was in the socket mode transition. The SSH
handshake deliberately set the physical TCP descriptor `O_NONBLOCK`, but
`session.set_blocking(true)` changes only libssh2's internal API mode; it does
not clear the descriptor's `O_NONBLOCK` bit. The SFTP backend consequently
entered its synchronous file-operation path with a nonblocking Redox socket.
Commit `881fc5a2` corrects this by clearing `O_NONBLOCK` with `F_SETFL`,
reading the flags back with `F_GETFL`, failing closed if the bit remains set,
and only then switching libssh2 to blocking API mode.
The corrected source and package build are passing in guest workflow run
`50266883507`; the guest filesystem stage has not yet completed. Host
OpenSSH/backend acceptance run `50266883471` is also in progress. No live
guest write/readback or full filesystem acceptance is claimed until that run
finishes successfully.
The physical-socket mode correction is Redox-specific. Applying it to the
host backend caused the host OpenSSH contract to stall, because the host
libssh2 readiness path already works with the physical descriptor
nonblocking. The implementation therefore restores the descriptor to
blocking mode only under `target_os = "redox"`; Linux retains the previously
validated nonblocking descriptor plus libssh2 blocking API mode.
## Redox-only socket mode correction — commit `6eb1888a`
The first physical-mode patch applied `F_SETFL` on every platform. Guest
workflow run `50266883507` therefore timed out in the host OpenSSH contract
after the server accepted the SFTP subsystem request and the client began
sending SFTP INIT. This isolated the regression to the host path; the guest
stage was skipped. The transition is now guarded by `target_os = "redox"`.
Linux retains the previously working nonblocking descriptor while libssh2
manages readiness in blocking API mode.
Host acceptance workflow `50268306553` is green, including native adapter
tests, the live OpenSSH backend contract, Redox cross-compilation, daemon
configuration/secret tests, and lockfile publication. Guest workflow
`50268306602` is running the corrected target-specific package build and
live guest acceptance. No live guest file-write/readback acceptance is yet
claimed.
## Redox nonblocking SFTP state machine — pending guest revalidation
Guest workflow `50268306602` proved the physical-blocking transition was
incorrect: after authentication and the SFTP subsystem request, the guest
closed the channel before completing SFTP initialisation. The earlier
nonblocking-descriptor run `50265546752` did initialise SFTP and complete
directory/read operations, but stalled on the first remote file creation.
The backend now keeps the descriptor and libssh2 session nonblocking on Redox
and retries each native libssh2 operation on `LIBSSH2_ERROR_EAGAIN` with a
bounded request deadline. This bypasses libssh2's internal readiness wait,
which is not reliably woken by the Redox socket scheme. The retry path covers
authentication, SFTP initialisation, root resolution, open/read/write,
metadata, directory iteration, mutation, fsync, and explicit handle/session
shutdown. File and directory handles are explicitly closed before drop so
ssh2-rs cannot silently switch the session to blocking mode during cleanup.
Host builds retain the established blocking-mode behaviour. The host
acceptance run `50268306553` passed before this change; the new native
retry-loop unit tests and a fresh host/guest acceptance run are required
before claiming this design is validated.
The first fast acceptance pass for the nonblocking driver (`fac48327`,
run `50270946873`) caught a Rust borrow-checker error: retry timeout values
were read from `self` after a mutable handle borrow. The fix copies the
`Duration` before borrowing the handle. The same pass identified rustfmt
differences, now corrected. Retry deadline errors are classified explicitly
as `TimedOut`, and the blocking fallback in ssh2-rs Drop is shortened only
when an explicit close actually exhausts its retry deadline.
The host OpenSSH contract in run `50271263990` then caught a directory
iteration bug: ssh2-rs `File::readdir()` returns a filename, not a path.
Calling `Path::file_name()` rejects the special entries `.` and `..`, so
the adapter returned `InvalidInput`. The adapter now consumes the returned
filename directly, and the host contract explicitly asserts both special
entries as well as the newly-renamed file.
The next host run (`50271676121`) progressed past the filename conversion
but returned `Disconnected` from directory enumeration. The manual
READDIR path had treated the `LIBSSH2_ERROR_FILE` close result after READDIR
EOF as a transport failure. ssh2-rs consumes a handle on any non-EAGAIN
close result; this specific post-EOF result is now treated as completed
directory cleanup. The adapter also filters `.` and `..`, matching the
ssh2-rs convenience API and the existing backend contract.


## WS-10 guest creation-mode diagnosis — run 50317077183

The corrected evidence collector captured the daemon log after the filesystem failure. Run [50317077183](https://github.com/zharia/orun/actions/runs/50317077183) reached package installation, wrong-host-key rejection, password authentication, SFTP initialisation, scheme registration, directory listing, symlink confinement, dangling-link handling and host-file reads. It failed at the first guest-created file with:

```text
orun-sftp-redox: profile openat rejected flags=0x70201a4, fcntl_flags=0x0
```

The flag word contains `O_WRONLY | O_CREAT | O_TRUNC | O_CLOEXEC` plus mode `0644` in its low twelve bits. The adapter's allow-list omitted the creation-mode field, so it returned `EOPNOTSUPP` before backend OPEN/WRITE. This supersedes the earlier inconclusive diagnosis based on a stale readiness-loop log snapshot; it was not a libssh2 write failure.

The correction carries the low twelve permission bits through `OpenOptions` to SFTP file creation and through the directory-creation path. Host regressions cover file and directory mode propagation, profile-root mutation guards and explicit rejection of unsupported nonblocking flags. The guest verifier now refreshes the daemon log after the failing operation and detects Ion's explicit pipeline/redirection error; it does not treat interactive prompt redraws as command completion.

Full adapter/host acceptance [50321175240](https://github.com/zharia/orun/actions/runs/50321175240) passed adapter tests, Cookbook patch validation, the complete OpenSSH contract, Redox cross-compilation and daemon configuration/secret tests. Fast acceptance [50321175285](https://github.com/zharia/orun/actions/runs/50321175285) passed the SFTP build and unit tests plus acceptance-framework tests, but caught one rustfmt discrepancy in the new directory-mode call. That formatting issue was corrected in commit `25d2a526`. The first follow-up adapter run exposed an invalid destination in the new profile-root rename test: it attempted to resolve a second, nonexistent profile and returned `ENOENT`. The test was corrected to use a destination inside the same profile; this was a test-fixture error, not a filesystem-handler regression. Consolidated adapter/host acceptance [#50322294546](https://github.com/zharia/orun/actions/runs/50322294546) then passed all steps. Basic Testing [#50322375959](https://github.com/zharia/orun/actions/runs/50322375959) and Integration Testing [#50322375870](https://github.com/zharia/orun/actions/runs/50322375870) also passed. The implementation and host-side gates are therefore green. At the time of this historical note the guest workflow was manual-only. It now also triggers one consolidated guest run after a successful main-branch image build; ordinary source pushes remain excluded and the 30-minute guest timeout is unchanged.


## Guest verifier prompt-redraw false positive — run 50323343521

The consolidated guest run [50323343521](https://github.com/zharia/orun/actions/runs/50323343521) passed cache restoration, base-image verification, package compilation/publication and the host OpenSSH contract. It failed before package installation: the verifier ran `ls /usr/bin/orun-sftp-daemon`, but its new prompt-fail-fast branch matched Ion's interactive prompt redraw while the line editor was echoing the command. The command had not yet executed. The daemon never started; the captured daemon log contains only the failed log-refresh diagnostic. This is a verifier failure, not an SFTP failure, and it does not validate or invalidate the creation-mode fix.

The verifier now waits for the explicit completion marker or Ion's explicit `pipeline execution error` diagnostic, never for a prompt redraw. Basic CI checks that the prompt pattern is absent from the completion matcher. The verifier correction passed Basic Testing [50324743466](https://github.com/zharia/orun/actions/runs/50324743466) and Integration Testing [50324743536](https://github.com/zharia/orun/actions/runs/50324743536). The subsequent consolidated guest run [50325386705](https://github.com/zharia/orun/actions/runs/50325386705) passed package installation, host-key rejection, authentication, scheme registration, remote listing/read, symlink confinement and guest write/read-back, then failed when Redox `mv` returned `EINVAL` and the renamed destination was absent. The failure was traced to relibc's Redox `renameat2`, which passes `RENAME_NOREPLACE` (`0x01`) through to `frenameat`; the scheme rejected all non-zero flags. The scheme now accepts that flag while retaining no-overwrite semantics, and tests cover dirfd-relative rename, the supported flag and unsupported flags. A separate pre-existing adapter test was corrected to use the fixture's actual `sub` directory. The verifier now checks command exit status. A subsequent host OpenSSH run exposed that `metadata()` used the followed canonical target for its final LSTAT, so a dangling symlink was reported as `NotFound`. The backend now validates the followed target for root confinement but performs LSTAT on the canonical entry path. The host suite tests both no-overwrite and replacement. The first replacement attempt showed that `RenameFlags::OVERWRITE` is not carried in the SFTP v3 `SSH_FXP_RENAME` packet, so OpenSSH rejected it. Replacement now uses OpenSSH's `posix-rename@openssh.com` extended request over a dedicated SFTP channel, while no-replace uses ordinary rename. The extension path uses bounded nonblocking read/write loops with partial-progress preservation and the libssh2 EAGAIN retry driver; unit tests cover interrupted partial I/O. The complete host batch passed: WS-10 adapter/host acceptance [#50330187133](https://github.com/zharia/orun/actions/runs/50330187133), Basic Testing [#50330206732](https://github.com/zharia/orun/actions/runs/50330206732), Integration Testing [#50330206474](https://github.com/zharia/orun/actions/runs/50330206474), and Engineering Acceptance [#50330115040](https://github.com/zharia/orun/actions/runs/50330115040). The remaining work is one consolidated live guest acceptance covering package/security setup and the complete filesystem contract; no further incremental guest tests are planned.


## Redox renameat2 ABI failure — run 50325386705

Guest run [50325386705](https://github.com/zharia/orun/actions/runs/50325386705) passed package installation, daemon startup, scheme registration, remote listing, host-to-guest read and guest-to-host create/write/read-back. The first rename failed with `Invalid input`.

Redox relibc's `renameat2` resolves parent directories and calls `frenameat` with `RENAME_NOREPLACE`. The SFTP scheme had rejected all non-zero rename flags. The correction supports `RENAME_NOREPLACE`, preserves ordinary POSIX replacement semantics through libssh2's SFTP overwrite flag, and adds tests for directory-relative rename, overwrite, no-replace collision and unsupported flags. Backend mutation paths are now canonicalised under the profile root while preserving final symlink entries. Host CI must validate this complete change set before another guest acceptance.


## Guest verifier expected-failure handling — run 50330690121

The guest run [50330690121](https://github.com/zharia/orun/actions/runs/50330690121) passed package build/publication and host OpenSSH validation but stopped before package installation. The pre-install `ls /usr/bin/orun-sftp-daemon` is intentionally expected to fail with status 2 on the pristine base image; the verifier's new exit-status check treated that as unexpected. Two later confinement assertions also intentionally expect `cat` to return status 1. The verifier now accepts explicit expected statuses for those three assertions while retaining status 0 as the default for all normal commands. No SFTP operation was attempted. The complete host CI batch must pass before another consolidated guest acceptance.


The expected-status correction for the guest verifier passed Basic Testing [#50331961482](https://github.com/zharia/orun/actions/runs/50331961482), Integration Testing [#50331762483](https://github.com/zharia/orun/actions/runs/50331762483), and Engineering Acceptance [#50331961441](https://github.com/zharia/orun/actions/runs/50331961441). The adapter/host protocol, Redox target and daemon checks remain green in [#50330187133](https://github.com/zharia/orun/actions/runs/50330187133). One final consolidated live guest acceptance is authorised.


## TCP probe expected status — run 50332233955

Guest run [50332233955](https://github.com/zharia/orun/actions/runs/50332233955) passed package installation and wrong-host-key rejection and confirmed TCP establishment to the host's SFTP port. The verifier then treated curl's expected status 56 (HTTP receive failure against an SFTP endpoint) as a test failure. It now expects 56 for this probe and still asserts the explicit TCP-established marker. No live SFTP daemon was started. The complete host CI batch must pass before another guest acceptance.


## Latest guest acceptance — run 50341183777 and kernel ABI correction

Guest run [#50341183777](https://github.com/zharia/orun/actions/runs/50341183777) passed package installation, wrong-host-key rejection, TCP reachability, SSH authentication, SFTP initialisation, scheme registration, listing, confinement, dangling-link handling, host read and guest write/read-back. It failed at rename with user-visible `EINVAL`; later truncate, append, unlink, mkdir and rmdir were not reached.

The earlier adapter/default-translator diagnosis was incorrect. The guest image uses kernel revision `260f55f076d2fe62c03ec30c1378ca7546336c73`, whose `StdFsCallKind` lacks `Frenameat = 15` and `Flinkat = 16`. The kernel's `UserScheme::translate_std_fs_call` rejects the unknown kind before forwarding it to the userspace scheme, explaining the missing rename-handler and SFTP rename traces. redox-scheme 0.12.0 already decodes multi-descriptor Frenameat and dispatches to the adapter's existing handler. The ineffective adapter override and its misleading test have been removed.

The kernel pin is updated to `24b4775f12f23b2fe3b86c31085fa1cc8edec52a`, which defines both standard-call kinds. The patch guard now requires this ABI-capable pin. The image-build workflow fingerprints the pinned source configuration, local kernel patches and build scripts. The active rebuild [#50344650215](https://github.com/zharia/orun/actions/runs/50344650215) did not find a compatible cache. Its build step reached the original 30-minute limit before producing an image. The Redox base container export succeeded, but the source/build cache save failed because sccache files were changing during archive creation. Follow-up [#50349038770](https://github.com/zharia/orun/actions/runs/50349038770) also found no compatible cache and is rebuilding cold under the 210-minute timeout. The workflow now excludes the mutable sccache directory from future cache snapshots.

Adapter/host acceptance [#50344564451](https://github.com/zharia/orun/actions/runs/50344564451), Basic Testing [#50352077259](https://github.com/zharia/orun/actions/runs/50352077259) and Integration Testing [#50352077221](https://github.com/zharia/orun/actions/runs/50352077221) passed. Image build [#50344650215](https://github.com/zharia/orun/actions/runs/50344650215) reached its original 30-minute limit without producing an image; the base-container export succeeded, but the cache save failed because sccache files changed during archive creation. Follow-up #50349038770 is rebuilding cold under the 210-minute timeout. Future cache snapshots exclude sccache; the build evidence records the exact kernel source revision, and the guest workflow refuses any base image whose recorded kernel revision does not match the required pin. Do not dispatch another guest run against the old image. The successful-image-build trigger now launches one consolidated guest contract for rename, truncate, append, unlink and directory operations in addition to the previously passing checks.



## WS-10 current execution update — 2026-12-18

The current acceptance sequence has progressed beyond the earlier handshake investigation recorded above. The latest full live guest attempt, [#50341183777](https://github.com/zharia/orun/actions/runs/50341183777), passed package installation, deliberate wrong-host-key rejection, TCP reachability, SSH authentication, SFTP initialisation, scheme registration, listing, symlink confinement, dangling-link handling, host-file reading and guest write/read-back. Rename failed with \`EINVAL\`. The failure was traced to the kernel embedded in the image, not the SFTP adapter: image kernel \`260f55f076d2fe62c03ec30c1378ca7546336c73\` lacks \`StdFsCallKind::Frenameat = 15\` and \`Flinkat = 16\`, so the kernel rejects the standard call before scheme dispatch.

The kernel source pin is now \`24b4775f12f23b2fe3b86c31085fa1cc8edec52a\`. The old adapter translation workaround has been removed. The guest verifier now records each filesystem operation and continues after failures, distinguishing local rename from SFTP rename and absolute from relative paths, then exercising truncate, append/order, unlink, mkdir and rmdir.

Guest run [#50345869815](https://github.com/zharia/orun/actions/runs/50345869815) exposed a separate pipeline defect: image checksum verification passed, but the selected historical image had no kernel revision in its build evidence. The workflow selected it based only on matching \`config/redox.env\`. The resolver now checks each candidate's \`run.env\` before downloading the disk image and skips artifacts without the exact pinned kernel revision. The image builder emits that provenance; the cache fingerprint recorder has been corrected to match the complete build-input fingerprint.

Image build [#50344650215](https://github.com/zharia/orun/actions/runs/50344650215) reached its original 30-minute limit without producing an image; base container export succeeded, but cache save failed on mutable sccache files. Follow-up [#50349038770](https://github.com/zharia/orun/actions/runs/50349038770) is running a cold build under the 210-minute timeout. Future cache snapshots now exclude sccache. The live guest gate remains **OPEN** until an ABI-compatible image is successfully built and the consolidated guest acceptance evidence confirms every required filesystem operation. Basic Testing [#50352077259](https://github.com/zharia/orun/actions/runs/50352077259) and Integration Testing [#50352077221](https://github.com/zharia/orun/actions/runs/50352077221) passed after the latest workflow changes, and Pages deployment [#50351887696](https://github.com/zharia/orun/actions/runs/50351887696) succeeded. No claim of live SFTP acceptance is made.

## M1 boot resolver correction — 2026-12-18

Boot verification run [#50352677228](https://github.com/zharia/orun/actions/runs/50352677228) failed before QEMU because the automatic resolver selected historical build [#49675683886](https://github.com/zharia/orun/actions/runs/49675683886) on matching \`config/redox.env\` alone. Its old build evidence had no \`kernel_source_revision\`; the provenance check rejected it with an empty actual revision. The image was not booted.

The boot workflow now checks each candidate's source configuration, exact kernel source revision, successful build status, and unexpired image/evidence artifacts before selecting or downloading the disk image. This mirrors the kernel-provenance gate already used by WS-10. Basic and Integration Testing now include regression assertions for the resolver. The code correction is committed; its CI validation is pending. The current ABI-compatible image build remains [#50349038770](https://github.com/zharia/orun/actions/runs/50349038770). M1 remains open until a compatible image reaches Redox userspace and passes the complete console/filesystem/restart-persistence contract.


## Current execution status — 2026-12-19 00:47 UTC

The historical run IDs above document diagnosis and prior attempts; the current live state is maintained in [docs/EXECUTION_STATUS.md](../EXECUTION_STATUS.md). Build Redox [#50415412713](https://github.com/zharia/orun/actions/runs/50415412713) is active after a cold-cache miss. The installer-GUI workspace boundary is corrected. The prior cache archive was 11.8 GB, above GitHub's default 10 GB repository allowance; the compact cache policy excludes the base OCI archive, final disk image, host Cargo registries and sccache, and makes Build Redox the sole cache writer. Validation build [#50422403822](https://github.com/zharia/orun/actions/runs/50422403822) is queued. Basic [#50420180435](https://github.com/zharia/orun/actions/runs/50420180435), Engineering [#50420180419](https://github.com/zharia/orun/actions/runs/50420180419) and Integration [#50420063248](https://github.com/zharia/orun/actions/runs/50420063248) passed. The QEMU boot/persistence and full SFTP guest gates remain open until a provenance-verified image exists.


## WS-10 guest package precondition correction — 2026-12-19

Guest runs [#50498222175](https://github.com/zharia/orun/actions/runs/50498222175) and [#50509361411](https://github.com/zharia/orun/actions/runs/50509361411) both completed the SFTP package build and signed repository publication and passed the host OpenSSH contract. They failed before guest package installation because the verifier expected `ls /usr/bin/orun-sftp-daemon` to return status 2 on the baseline image.

That expectation was incorrect. Build Redox evidence [#50477156823](https://github.com/zharia/orun/actions/runs/50477156823) records `orun-sftp-daemon` in the image package manifest and shows the package being extracted into the desktop image. The image was therefore behaving as built; the verifier's assumed precondition was wrong.

The verifier now checks that the baseline package database lists the daemon, configures and tests the remote repository, removes the image-provided package using the pinned Redox `pkg --yes remove` interface, verifies the package list and executable no longer contain it, and installs it from the test repository using `pkg --yes install`. The exact pinned pkgutils source at `01c99cadb8a86fc1102dc45d77f66d30226f0357` confirms the global `--yes` option and `remove` subcommand. This preserves the accepted image and makes the repository installation test meaningful. The new guest matrix has not yet run; do not claim WS-10 acceptance until it passes.


## WS-10 guest package replacement finding — 2026-12-19

The accepted desktop image already contains `orun-sftp-daemon`; it must not be treated as an absent-package baseline. An attempted disposable-guest `pkg --yes remove orun-sftp-daemon` was not a valid way to test repository delivery. The pinned pkgutils implementation recursively resolves reverse dependencies before uninstalling a package. Guest run [#50511873855](https://github.com/zharia/orun/actions/runs/50511873855) showed it planned to remove numerous desktop packages, then aborted because one remote repository hostname could not be resolved. The CLI still returned exit status zero, while the package database remained unchanged. The verifier caught the unchanged package list; no SFTP daemon handshake or filesystem checks were reached.

The corrected acceptance path uses `pkg --yes update orun-sftp-daemon` against the signed test repository. It records the pre-update SHA-256 of `/usr/bin/orun-sftp-daemon`, updates only that package, confirms it remains installed, and requires the executable digest to change. This validates repository retrieval and package replacement while preserving the accepted desktop dependency graph. The update path is exercised only inside the disposable QEMU guest; the canonical image is never modified or rebuilt.


## WS-10 package archive transport finding — 2026-12-19

Guest acceptance [#50513377799](https://github.com/zharia/orun/actions/runs/50513377799) confirmed the package repository metadata path worked: the guest retrieved the target repository index, package TOML and public signing key. The subsequent package archive transaction failed with `failed to lookup address information`. The host HTTP access log contains no request for the daemon `.pkgar` archive. The guest console shows pkgutils aborting the transaction, while the pinned pkg-cli's `main` reports the error but does not exit non-zero. Thus a zero command status is not sufficient evidence of package installation.

The pinned pkgutils CLI exposes a `--curl` download backend. The verifier now invokes `pkg --curl --yes update orun-sftp-daemon`, rejects error/abort text in captured output, and independently requires the executable SHA-256 to change. This is the next live guest gate. The accepted OS image remains unchanged.


## WS-10 package identity verification refinement — 2026-12-19

The repository update acceptance must not require the installed executable's SHA-256 to differ from the image-provided binary. A package rebuilt from unchanged source and toolchain can legitimately produce identical executable bytes. The authoritative package identity in pinned pkgutils is the BLAKE3 value recorded in `/etc/pkg/packages.toml` under `[installed.orun-sftp-daemon]`. The verifier now compares that installed value with the BLAKE3 field in the signed repository package TOML after a cURL-backed update, while rejecting explicit download/abort diagnostics. This proves the package manager committed the repository package identity without imposing a false binary-difference condition.


## WS-10 isolated package installation strategy — 2026-12-19

The package acceptance test now creates a clean disposable sysroot under `/tmp/orun-sftp-package-install`, writes its target-specific pkgutils state and signed repository configuration, then runs `pkg --curl --yes install orun-sftp-daemon` from that sysroot. It verifies the isolated installed-package BLAKE3 against the signed repository package TOML, checks the package manager's installed list and confirms the installed daemon binary exists. The accepted desktop image's existing daemon and dependency graph are not removed, updated or otherwise mutated. The actual SFTP scheme tests continue to exercise the daemon already present in the accepted image. This is the safe separation between package-delivery acceptance and runtime acceptance; no OS rebuild is involved.
