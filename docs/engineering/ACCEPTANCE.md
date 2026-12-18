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

The Redox Cookbook already packages libssh2 1.10.0 against `openssl1`. The daemon recipe depends on that package and sets `LIBSSH2_SYS_USE_PKG_CONFIG=1` and `OPENSSL_NO_VENDOR=1`, preventing `libssh2-sys` and `openssl-sys` from silently compiling private copies. The adapter workflow validates the Cookbook patch, exercises the complete host OpenSSH contract, and cross-compiles the daemon for `x86_64-unknown-redox`.

Host tests and target compilation are necessary, not guest acceptance. The manual WS-10 guest workflow now builds and installs only the production daemon package; the direct-Russh probe package and its execution path are no longer part of acceptance. A fresh guest run must prove the complete authentication, host-key, scheme registration, filesystem and confinement contract using libssh2.

## Redox cache contract

engineering/cache/validate-redox.sh validates the configured upstream, exact pinned revision and generated .config without mutating the cache. OCI image IDs are recorded when Podman is available. A cache miss is an explicit bootstrap condition; an incompatible restored cache is discarded and rebuilt from the pinned source; a cache is never used without provenance validation.

The Redox image itself must be verified against its build-produced SHA-256 evidence. Never treat a cache key as provenance or integrity proof.

The guest-acceptance and manual image-build workflows use the pinned Redox configuration fingerprint as the broad compatibility boundary. Application source edits do not invalidate the full Redox build tree; Cargo's own fingerprints rebuild changed application crates incrementally. A fingerprint mismatch retains the pinned source checkout and reusable OCI base image but discards incompatible compiled Redox outputs. The workflows persist the fingerprint and save reusable state after interrupted or failed builds where possible, so a subsequent run can resume rather than restart the entire toolchain build.

The libssh2 backend maps the transport-neutral append option to SFTP `OpenFlags::APPEND`; this is essential because SFTP append writes are server-side append operations, not client-side offset calculations. The live OpenSSH round-trip acceptance test verifies append across close/reopen and must preserve the original bytes.

The Redox container mounts `build/podman` over `/root`. This is not merely an arbitrary cache directory: upstream `podman/rustinstall.sh` installs rustup, the Rust toolchain, sccache, just and cbindgen into that home directory. Mounting an empty directory hides any image contents under `/root`, and the build then fails with missing `rustup`/`rustc`. The guest workflow and local build entrypoint therefore call `scripts/redox/ensure-container-toolchain.sh` after registering a restored `redox-base` image. It bootstraps the upstream tools only when missing, verifies the executables, and leaves them inside the persisted cache for subsequent runs. Run 44 confirmed the intended warm-cache path: the container reported `Redox container toolchain cache is complete; reusing it`, then reported Rust 1.100.1 and sccache 0.15.0 without bootstrapping. The run saved a new run/attempt-scoped cache containing approximately 15 GiB of Redox build state and a 618 MiB OCI base image.

The guest verifier must respect Ion's command syntax rather than assuming POSIX shell semantics. Keep repository setup as discrete commands: create `/etc/pkg.d`, write the repository URL as a plain line to `/etc/pkg.d/50_orun`, then invoke `pkg test`. Redox `pkg` reads each non-comment line in files under `/etc/pkg.d` as a repository URL; no additional repository-configuration command is required. Generated SFTP TOML values are double-quoted with Ion-aware escaping. Run 44 passed package compilation/publication, cache restoration and save, and the real host OpenSSH protocol stage, but the guest stage stopped before `pkg test` because the verifier referenced an undefined `repo_config` variable. The subsequent fix removes that stale reference. Consequently, neither package installation nor `/scheme/sftp` behaviour has yet been exercised by this run. A host-side OpenSSH pass and a successful package build do not bypass the live guest acceptance gate.

Host Cargo registry and Git checkouts, the Redox build tree and the OCI base image are cached together. Cache snapshots use run/attempt-scoped keys because GitHub cache entries are immutable; the fingerprint restore prefix lets each subsequent run restore a compatible snapshot and publish a newer one, including after a failed or interrupted build. The guest workflow exports `redox-base` to an OCI archive before saving the snapshot.


## Latest guest acceptance finding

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

The WS-10 adapter workflow runs this host suite before cross-compilation. It is triggered on `main` for changes to the SFTP core, scheme adapter, libssh2 backend, daemon, Redox patches/scripts and its own workflow. Thus ordinary scheme logic changes get rapid host feedback without waiting for the full Redox guest build. Keep the guest workflow for package installation, actual `/scheme/sftp` registration and end-to-end Redox acceptance. Remote symlink confinement remains a Russh-backend responsibility and must be covered by the host OpenSSH integration tests as well as guest acceptance.

## CI policy

The fast workflow runs formatting, transport-independent tests, Russh unit tests and Python syntax checks. Host OpenSSH protocol tests are an explicit stage, using a real server. The Redox guest workflow remains the final acceptance gate and must retain its guest console, daemon, OpenSSH, package repository and structured result evidence.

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


## Run 50/51 finding: post-KEX session driver is not servicing authentication

Runs 50 and 51 ([run 50](https://github.com/zharia/orun/actions/runs/50144216939), [run 51](https://github.com/zharia/orun/actions/runs/50144224773)) now prove that the guest package source revision exactly matches the workflow checkout SHA. Package compilation/publication, guest repository setup and package installation all succeed. The host OpenSSH protocol contract also remains green.

The guest daemon completes TCP connection, strict SSH key exchange and pinned host-key verification. It queues the password-authentication operation, but the OpenSSH server records no USERAUTH_REQUEST packet and closes the connection only when the client-side timeout tears the session down. The guest therefore never reaches channel creation, SFTP INIT/VERSION or /scheme/sftp registration. This evidence places the fault in the client-side Russh session driver after its initial KEX completion signal; it does not indicate a password rejection or a filesystem-adapter defect.

The Russh 0.66.1 source confirms that connect_stream spawns its session loop with tokio::spawn, then resolves its KEX-completion future before the caller can submit authentication. The current implementation used a two-worker Tokio runtime and an additional yield_now, but the guest trace showed no subsequent socket read or write from the spawned session loop. The backend now uses Tokio's current-thread executor so the spawned Russh task and the synchronous scheme backend's block_on operations are driven on one executor thread. This is a targeted scheduler compatibility experiment, not yet a proven fix. The next guest run must show a USERAUTH_REQUEST at OpenSSH and an authentication response in the daemon trace before proceeding to subsystem and filesystem acceptance. Keep WS-10 open until the complete guest contract passes.


## Run 52/53 finding: current-thread executor experiment

Commit f463cb97a948132297ebbeb233e639fe6cfb9eac changes the Redox Russh backend from a two-worker Tokio runtime to a current-thread runtime. The motivation is the observed post-KEX stall: the Russh session loop is spawned with tokio::spawn, but the guest never emitted an SSH USERAUTH_REQUEST after the caller queued password authentication. A current-thread runtime makes progress of that spawned task occur while the synchronous backend drives its runtime with block_on. This remains a falsifiable scheduler-compatibility experiment; it must not be described as a confirmed transport fix until guest protocol evidence demonstrates authentication.

CI for the executor change: the Integration Testing workflow passed (run 50147499283), including the host integration suite. The fast Engineering Acceptance and Basic Testing workflows for the subsequent documentation commit passed (runs 50147525122 and 50147525074). The Redox adapter workflow for the executor change (workflow run #196, [CI run](https://github.com/zharia/orun/actions/runs/50147499361)) subsequently completed successfully, including host adapter tests, cookbook patch validation, OpenSSH server provisioning, libssh2 host contract tests, Redox cross-compilation and resolved transport lockfile publication. The corresponding live guest workflow #54 ([CI run](https://github.com/zharia/orun/actions/runs/50147499267)) remains in progress; it has not yet completed guest execution. Therefore the adapter success does not yet establish whether the current-thread change resolves the post-KEX stall.

Next evidence required: the guest OpenSSH log must show receipt of USERAUTH_REQUEST and successful authentication; the daemon trace must show the matching authentication result, followed by channel/subsystem negotiation and SFTP INIT/VERSION. Only after those stages may the guest filesystem operations and symlink-confinement assertions establish WS-10 acceptance. The package source must continue to be pinned to the exact workflow checkout SHA. Keep issue #5 open until the complete unmodified-guest acceptance contract passes.


## Run 54 finding: KEX callback completes but connect_stream does not return

The live guest workflow #54 ([CI run](https://github.com/zharia/orun/actions/runs/50147499267), commit f463cb97a948132297ebbeb233e639fe6cfb9eac) failed after package publication and installation. The OpenSSH server log records `SSH2_MSG_NEWKEYS received` and `KEX done`, then the client closes the connection in pre-authentication state. The guest daemon records the pinned host key accepted and both entry and completion of the `kex_done` callback, but records none of the subsequent application-level markers: no return from `client::connect_stream`, no post-connect yield, and no queued password-authentication request. The current-thread runtime experiment therefore did not resolve the stall.

This evidence corrects the earlier working diagnosis: the failure boundary is not yet demonstrated to be the password-authentication future or the session driver after the returned handle. The guest trace stops inside the awaited `client::connect_stream` call, after the handler's KEX callback but before the API returns its session handle. The OpenSSH server's lack of `USERAUTH_REQUEST` remains expected at this boundary; it is not evidence of rejected credentials. The daemon's process remains alive until the verifier timeout, and `/scheme/sftp` is consequently not registered.

Commit 25789c0def81f668421fc6494ae5268a7386328d adds an explicit event when the outer `connect_stream` timeout expires before a handle is returned. This is diagnostic instrumentation, not a transport fix. The next guest run must capture that event or a successful post-connect marker. If it times out, investigate the exact Russh 0.66.1 KEX completion path between `Handler::kex_done`, encrypted-state installation, oneshot signalling and `connect_stream` handle construction. Do not alter authentication or filesystem code without evidence that execution reaches those stages. WS-10 and issue #5 remain open.


## Targeted Russh transport loop

Routine transport debugging must not require a Redox image build or guest package publication. The WS-10 adapter workflow provisions a host OpenSSH server and first runs the focused `russh_connect_stream_kex_runtime_and_ext_info_matrix` integration probe. This test calls Russh 0.66.1 directly, bypassing the Ọ̀run filesystem adapter, and varies two suspected dimensions independently: Tokio current-thread versus two-worker multi-thread runtime, and default versus disabled EXT_INFO negotiation. Each case asserts the pinned host key, KEX callback completion, return from `client::connect_stream`, and successful password authentication, with bounded timeouts and an explicit PASS marker. It is followed by the complete live OpenSSH backend contract, also explicitly run with `--ignored`; these integration tests must not silently report success while skipping their harness-dependent cases.

The intended inner loop is the focused command after the host OpenSSH fixture has been provisioned:

```sh
cargo test --manifest-path crates/orun-sftp-russh/Cargo.toml --test openssh russh_connect_stream_kex_runtime_and_ext_info_matrix -- --ignored --nocapture
```

The full backend contract is a separate, broader host test. Redox cross-compilation remains in adapter CI, but the six-hour unmodified-guest workflow is now manual-only (`workflow_dispatch`). Run it when a change has passed focused host isolation and needs final guest validation, not for every Russh source edit. This does not weaken the acceptance gate: WS-10 and issue #5 remain open until a manually dispatched guest run passes package installation, daemon startup, scheme registration, all filesystem operations and symlink confinement.


The first execution of the focused loop is recorded in WS-10 adapter workflow #199 ([CI run](https://github.com/zharia/orun/actions/runs/50150003190), source commit d5f50b2bcb420fee94a17cd2ffbd79373cd6332f): the four-case direct Russh KEX/runtime/EXT_INFO probe passed, the complete live OpenSSH backend contract passed, and the Redox adapter cross-compilation passed. The remaining Redox transport-probe and daemon target type-check steps were still running when this note was added. These host results establish that the selected variables do not reproduce the guest failure on Linux; they do not establish Redox guest transport acceptance.


## Standalone direct-Russh transport probe

`crates/orun-sftp-transport-probe` now contains an executable SSH test rather than merely a TCP smoke test. It uses Russh 0.66.1 directly, connects to a supplied endpoint, validates the pinned OpenSSH host key, records KEX callback entry/exit, records whether `client::connect_stream` returns, and attempts password authentication only after the session handle is returned. All network stages have an eight-second bound. The probe uses a current-thread Tokio runtime, matching the production Redox backend's current runtime choice. Set `ORUN_RUSSH_PROBE_DISABLE_EXT_INFO=1` to remove the optional RFC 8308 EXT_INFO KEX markers; leave it unset to test the default offer. Running the same binary once each way on the same guest/server pair isolates EXT_INFO negotiation without rebuilding anything.

The probe is configured through `ORUN_RUSSH_PROBE_HOST`, optional `ORUN_RUSSH_PROBE_PORT` (default 2222), `ORUN_RUSSH_PROBE_USERNAME`, `ORUN_RUSSH_PROBE_PASSWORD`, and `ORUN_RUSSH_PROBE_HOST_KEY` (complete OpenSSH public-key line). Its output uses stable `RUSSH_PROBE key=value` markers for serial-log parsing. The adapter workflow now cross-compiles this executable for `x86_64-unknown-redox`, in addition to the production backend.

The probe now has its own Redox cookbook recipe and package, separate from the production daemon and excluded from the default desktop package set. The package-repository guest workflows build and publish it alongside the daemon, install it into the unchanged base image, and execute it against the host OpenSSH fixture before daemon startup. The verifier runs both default EXT_INFO negotiation and an EXT_INFO-disabled variant, and requires the session handle and password authentication to succeed. This path still requires a manually dispatched guest run; a target cross-compile or host probe is not guest acceptance.

## Run 55 finding: guest transport stalls after KEX callback

Run 55 ([CI run](https://github.com/zharia/orun/actions/runs/50149446663), commit 49bee95838850554c5a845cc9a67ec63aba8ea62) passed the reusable base-image checksum, package build/publication, host OpenSSH contract and guest package installation. The live guest still did not expose `/scheme/sftp`. Its daemon log now contains bounded TCP instrumentation: the client successfully writes its SSH identification and KEX packets, reads the server identification/KEX response, accepts the pinned host key, and enters and exits the `kex_done` callback. There are no subsequent TCP read/write polls and no return from `client::connect_stream` before the verifier timeout. The daemon remains alive. This independently corroborates the exact post-callback/pre-handle boundary identified in run 54; it is not an authentication failure, a server-side password rejection, or a scheme/filesystem failure.

The focused Linux Russh matrix and complete host OpenSSH contract pass, so the fault remains Redox-specific. The current `orun-sftp-transport-probe` executable is **not yet a Russh reproducer**: it exercises entropy, DNS, blocking TCP and Tokio TCP only, while re-exporting the production backend solely to force target compilation. It cannot isolate the post-KEX path. The next targeted test must therefore be a standalone Redox executable that invokes Russh `client::connect_stream` directly, records the handler callback and socket poll boundary, and reports whether the session handle returns. It must be installable/replaced independently on the existing guest image; no full OS rebuild should be part of this loop. The guest workflow already restores and verifies a previously built base disk image, so the remaining work is to add the probe as a separately buildable package/artifact and inject only that executable into the guest test run.

Run 56 (triggered before the guest workflow was changed to manual-only) has completed package build/publication and is still progressing through cache save at the time of this note; its guest-stage result is not yet available. Do not treat the successful adapter workflow #199 as a transport fix. WS-10 and issue #5 remain open until live guest acceptance passes.


Run 56 ([CI run](https://github.com/zharia/orun/actions/runs/50149996487), commit 49bee95838850554c5a845cc9a67ec63aba8ea62) has now failed at the same guest readiness check. Its trace again reaches pinned host-key acceptance and completes the KEX callback, with no subsequent socket poll or session-handle return. This is a second independent guest boot against the same verified base-image lineage; it confirms repeatability rather than a transient first-run fault. The direct Russh probe now exists and is wired into the guest package workflow. Adapter run 50155982908 passed its Redox target cross-compile, and the resolved 155-package probe lockfile was committed in `866d35223def60031e5689c7e49793f51e5d0b68`. The remaining gates are cookbook package build/install and execution in the unmodified guest.


## Probe lockfile regeneration finding

Adapter workflow #200 (commit `2bfd67172405ec57e0bfc4c2d7c1874ad1d86346`) passed the direct Russh host matrix, complete OpenSSH backend contract, and production Redox adapter cross-compile, but stopped at the standalone probe cross-compile before daemon checks. The failure was deterministic lockfile hygiene, not a Rust API or Redox target incompatibility: the probe manifest gained a direct `russh` dependency while its checked-in `Cargo.lock` had not yet been regenerated, so Cargo refused to update it under `--locked`. The focused host tests still passed. The probe cross-compile now permits Cargo to resolve the changed manifest and the workflow's existing lockfile artifact step captures the resulting lockfile for review and commit. The daemon target check remains locked. This is a build reproducibility correction; it does not change the guest transport diagnosis or WS-10 acceptance status.


## Direct Russh guest transport isolation

The standalone orun-sftp-transport-probe is now packaged as a separate Redox cookbook package. The guest package-repository workflows build and publish it beside the daemon, and the guest verifier installs both packages into the unchanged base image. Before starting the production daemon, the verifier runs the probe twice against the same chrooted host OpenSSH fixture: once with default EXT_INFO negotiation and once with the EXT_INFO KEX markers disabled. Each run must report a returned connect_stream session handle and accepted password authentication. This distinguishes the direct Russh transport from the scheme adapter and filesystem layer at the actual Redox runtime boundary. The probe is diagnostic only and is not part of the default desktop package set. A successful package build or target compile is not guest acceptance; issue #5 remains open until the full filesystem contract also passes.


The direct-probe guest integration is now wired, but no new guest execution has yet been performed after adding the companion package. The next acceptance run must use the manual guest workflow and capture both probe variants before evaluating the production daemon. The prior run 56 failure remains the last live-guest transport evidence.


Adapter run 50155982908 completed successfully: the live host Russh matrix, full OpenSSH backend contract, production Redox adapter compile, direct-Russh probe Redox compile, daemon configuration tests and daemon Redox type-check all passed. The probe lockfile generated by that run is now committed. A subsequent adapter workflow revision adds execution of the exact standalone probe binary on the host with EXT_INFO enabled and disabled, then restores `--locked` to both host and Redox probe builds. That follow-on workflow run is the next host gate; it does not replace the unmodified guest run.


## Direct Russh probe: adapter acceptance complete

Adapter run 50156575643 ([CI run](https://github.com/zharia/orun/actions/runs/50156575643), source commit ed4a611990a76c5dd0803191934114d4d68b23a8) completed successfully. In addition to the earlier direct Russh runtime matrix and full host OpenSSH backend contract, this run executed the exact standalone probe binary against the provisioned host OpenSSH fixture with EXT_INFO enabled and disabled; both executions passed host-key pinning, KEX completion, connect_stream handle return and password authentication. The production adapter and standalone probe both cross-compiled for x86_64-unknown-redox, and the daemon configuration tests and Redox scheme daemon type-check passed. The generated transport lockfiles were published successfully.

The current main revision also passed Basic Testing, Integration Testing and website deployment (commit 5ff525143fb9456d848527dbb536c08480b01612; runs 50156789243, 50156789284 and 50156789398). These are source/harness checks, not a new guest boot. The remaining acceptance gate is still a manual WS-10 guest run that installs the companion probe into the verified, unmodified Redox base image, executes both negotiation variants, and then proves the complete scheme/filesystem contract. No live guest result after this probe-package integration has yet been recorded. Issue #5 remains open.


## Guest verifier hardening: probe host-key input

A final verifier audit found that the new direct Russh probe was being passed the raw OpenSSH public-key line, including its optional authorized_keys comment. The daemon profile already used the shared `public_key_material` normaliser because runner comments can contain `@host` text that Ion may interpret during command expansion. The probe environment now uses that same normalised algorithm and key blob, avoiding reintroducing the previously fixed quoting hazard in the new diagnostic path. The verifier also checks `pkg info orun-sftp-transport-probe` after installation rather than relying solely on the binary path. Both conditions are guarded by Basic CI. Commit 172a92c24c135d42c3d85740fc2d4b8e7a2a754b passed Basic Testing (run 50157938345) and Integration Testing (run 50157938385), including 31 focused unit tests and the guest harness contract. The unmodified guest has not yet been booted with this final verifier revision.


## Run 58: cookbook Cargo source-root failure and correction

WS-10 guest acceptance run 58 ([CI run](https://github.com/zharia/orun/actions/runs/50161625631), commit 0564278557b4df4a83c27b75661b7bf292b120a2) failed while building the daemon package, before package publication or guest boot. Cookbook invoked Cargo against `/mnt/redox/recipes/core/orun-sftp-daemon/source/Cargo.toml`, which is Ọ̀run's virtual workspace manifest; Cargo correctly rejected it because the daemon is an independent package with its own `[workspace]` boundary under `crates/orun-sftp-daemon`. The previous recipe set `PACKAGE_PATH`, but that variable did not change Cookbook's active source directory. The same defect existed in the companion transport-probe recipe and would have surfaced next.

The recipes now explicitly set `COOKBOOK_SOURCE` to the corresponding standalone crate directory before invoking `cookbook_cargo`. The daemon's example configuration is installed using a path relative to that crate directory. The patch-validation and Basic CI guards now assert the active source-directory overrides and reject the ineffective `PACKAGE_PATH` form. This follows Cookbook's documented mechanism for applications whose Cargo package lives in a repository subdirectory. The patch-validation job on the next adapter run passed against the pinned Redox source. The full host transport matrix, Redox target cross-compiles and fresh guest package build remain to be confirmed by their respective CI runs.

Run 58 therefore provides no new evidence about the earlier Russh post-KEX stall: the transport probe never ran in the guest. Issue #5 remains open until the corrected package build is installed into an unmodified guest and the full filesystem and symlink-confinement acceptance passes.


## Corrected cookbook package roots: host and target gates green

Adapter run 50164371271 ([run #216](https://github.com/zharia/orun/actions/runs/50164371271), source commit 84978aff695d711598157df429ecd915bad083a6) completed successfully after the cookbook source-root correction. All 16 substantive steps passed: native adapter API integration, pinned Redox patch application, live host Russh KEX/runtime/EXT_INFO matrix, complete OpenSSH backend contract, standalone direct-Russh executable in both EXT_INFO modes, production adapter and probe cross-compilation for Redox, daemon configuration/secret tests, Redox daemon type-check and deterministic lockfile publication. This establishes that the corrected recipes and transport implementation pass their host and target compile gates. It does not establish that the recipes build and install successfully in the fresh guest package-repository workflow.

The subsequent main revision `bdb61f4d2b28e51ee59a07c3e59388117320c0c8` passed Basic Testing run 50164515390 (#908), Engineering Acceptance run 50164515443 (#54), and website deployment run 50164515279 (#313). The current main head is that revision. The manual guest workflow remains deliberately `workflow_dispatch`-only; no post-correction guest run is recorded. The remaining work is to execute that workflow, verify both direct-probe negotiation modes in the pristine guest, and then exercise the production daemon's complete filesystem and confinement contract. Issue #5 remains open.

## Run 59: corrected package build; direct guest probe still stalls

WS-10 guest acceptance run 50165201857 ([CI run](https://github.com/zharia/orun/actions/runs/50165201857), source commit ab3f6af50d61767d0c20dcd29bbde14921d2bf40) passed the corrected Cookbook package build, package-repository publication, package installation into the unmodified Redox guest, and the host OpenSSH protocol contract. The failure moved into the standalone direct-Russh guest probe, so the previous virtual-workspace manifest error is resolved.

The guest console shows the probe's entropy and TCP setup succeeding, the pinned host key being accepted, and the kex_done callback entering and completing. The process then fails to return to the Ion prompt before the verifier's 35-second command timeout; neither connect_stream=returned nor an authentication marker is emitted. The captured OpenSSH server log for this guest probe records KEX completion followed by a pre-authentication disconnect, with no USERAUTH_REQUEST. Thus the guest probe has not demonstrated that authentication was reached. This is still a transport/runtime failure before the SFTP adapter or filesystem layer.

The run's evidence artifact is ws10-redox-sftp-guest-evidence-50165201857 (artifact ID 17168577024). Its server and serial logs corroborate the boundary above. Host OpenSSH integration passing and successful package installation do not establish Redox transport acceptance. The run did not reach production daemon startup, /scheme/sftp registration, filesystem operations or symlink-confinement checks. Issue #5 remains open.

The verifier previously ran the default EXT_INFO mode first and stopped at its failure, so the EXT_INFO-disabled case was never exercised in the guest. The next verifier revision reverses that order: it tests EXT_INFO-disabled negotiation first, matching the production backend's current configuration, then tests the default offer. This is a diagnostic ordering change, not a presumed transport fix. A passing disabled-mode probe would isolate EXT_INFO as a material factor; a failure there would rule out the current EXT_INFO hypothesis and keep investigation focused on the Redox post-KEX/session-driver path. Basic CI now guards this ordering.

## Run 59 follow-up: CI green; probe timeout does not fire

The diagnostic-ordering revision and the run-59 acceptance record are now on main at `7ae8ecadbf486f17e894b2dc28121107c7ca7cb1`. Basic Testing (run 50175613035), Engineering Acceptance (run 50175613156), and website deployment (run 50175613046) all completed successfully on this exact commit. These checks validate the source and documentation; they do not rerun the six-hour guest workflow.

A closer review of the run-59 guest job log adds an important detail. The guest's direct Russh probe emitted entropy readiness, TCP connect completion, EXT_INFO enabled, host-key acceptance, and entry/completion of the KEX callback. It then stopped producing output. The probe wraps `client::connect_stream` in an eight-second `tokio::time::timeout`, but no timeout marker or Rust failure result appeared. Instead, the outer Python/pexpect harness timed out after 35 seconds waiting for the Ion command sentinel. The first run used EXT_INFO enabled because it predates the diagnostic-ordering change; it did not exercise the disabled mode.

The missing inner timeout is significant. It means we must not describe the result merely as a slow connection or a Russh timeout. The guest's current-thread executor did not make progress far enough to complete either the connection future or its Tokio timer. A synchronous/blocking path or runtime-driver starvation is now a concrete hypothesis, but the trace alone does not distinguish them. The next guest run must begin with EXT_INFO disabled (the current production setting). If it stalls identically, the next probe revision should vary executor topology independently—current-thread versus multi-thread—while retaining the same endpoint, host key, credentials and instrumentation. It should also report whether Tokio's timer can fire independently before entering Russh, so a Redox timer-driver defect can be separated from a Russh session-loop deadlock. Do not change production runtime or transport code until this controlled guest evidence exists.

The guest run did not reach password authentication, daemon startup, `/scheme/sftp` registration, SFTP operations or symlink confinement. Consequently, the SFTP scheme is not yet demonstrated to work in Redox, and WS-10 / issue #5 remain open.

## Guest probe instrumentation: Tokio timer preflight

The standalone direct-Russh probe now runs a bounded Tokio timer preflight before opening the SSH connection. It emits `RUSSH_PROBE tokio_timer=starting` and `RUSSH_PROBE tokio_timer=completed` around a 50 ms sleep with a two-second timeout. This distinguishes a guest runtime whose timer driver cannot make progress from a failure that begins only after Russh starts its session task. The existing eight-second timeout around `client::connect_stream` remains in place. Basic CI guards both timer markers. This is diagnostic-only instrumentation; it does not alter the production SFTP daemon or claim to fix the transport.

The next guest run must show the timer preflight completing, then execute the EXT_INFO-disabled probe first. If the timer preflight itself fails or hangs, investigate Tokio's Redox timer driver before changing Russh. If the timer completes but the connection again stops after the KEX callback without the inner eight-second timeout firing, focus on the Russh session task / executor interaction. The guest acceptance gate remains unchanged: successful password authentication, production daemon startup, `/scheme/sftp` registration, filesystem operations and symlink confinement are all required.


## Current CI review: timer preflight and adapter gates green

The current main head `802dd2d1519c4aef90cbf1bc6dd8d9546bb88b67` passed all three main workflows: Basic Testing run 50176271313, Engineering Acceptance run 50176271252, and website deployment run 50176271317. Each run completed successfully on that exact commit. The adapter/transport compatibility workflow 50176245202 also completed successfully on source commit `1094572ce3609690264a3c451a2bd71d7c5f1345`. All substantive adapter steps passed: native adapter API integration, pinned Cookbook patch application, live host Russh KEX/runtime/EXT_INFO matrix, complete host OpenSSH contract, standalone direct-Russh host probe, production adapter and probe Redox cross-compilation, daemon configuration/secret tests, Redox scheme daemon type-check, and deterministic lockfile publication. The timer-preflight probe therefore compiles for Redox and the host gates remain green.

The latest guest evidence is still run 50165201857 (run 59), which predates the timer-preflight change and the verifier's EXT_INFO-disabled-first ordering. Its failure remains precisely post-KEX and pre-authentication. The current main verifier now runs EXT_INFO-disabled first and the probe now emits timer-preflight markers before TCP/SSH. No guest run has yet exercised those changes. The manual guest workflow remains `workflow_dispatch`-only; it must be started from the Actions UI or an authorised workflow-dispatch client. Routine push CI is not a substitute for that guest boot.

No production transport/runtime change is justified by the available evidence. The next discriminating result must come from a fresh guest run: first confirm `RUSSH_PROBE tokio_timer=completed`, then observe whether the EXT_INFO-disabled `connect_stream` returns or its internal timeout fires. If the timer preflight does not complete, isolate Tokio's Redox timer driver. If it completes but `connect_stream` stalls after KEX, instrument executor/session-task progress before considering runtime topology or transport changes. Authentication, daemon startup, `/scheme/sftp`, filesystem operations and symlink confinement remain unaccepted. Issue #5 stays open.


## Run 60 finding: timer works; post-KEX connect future still stalls

Run 60 ([guest CI run](https://github.com/zharia/orun/actions/runs/50178832954), tested commit `21fd6fd85c64d59766710062136f634d3d5b7508`) built and published both SFTP packages, installed the host-side OpenSSH contract, and booted the unmodified Redox guest. The standalone transport probe completed its Tokio timer preflight, connected TCP, disabled RFC 8308 EXT_INFO advertisement, accepted the pinned host key, and entered/completed the Russh `kex_done` callback. It then remained inside `client::connect_stream`: no session handle, authentication marker, or USERAUTH_REQUEST followed. The probe's eight-second Tokio timeout did not fire before the outer Ion/pexpect harness terminated the command.

The captured OpenSSH server log independently confirms the guest connection completed KEX and closed pre-authentication without sending USERAUTH_REQUEST. A separate host-side OpenSSH connection in the same run completed password authentication, so that host contract pass must not be conflated with guest transport success. The timer preflight rules out a completely unavailable Tokio timer before connection; it does not prove timer progress while the connect future is stalled, nor does it identify whether the cause is a blocked poll, a dormant Russh task, or an unresolved internal handshake transition. Disabling EXT_INFO did not resolve the guest stall. Run 60 therefore narrows but does not close the post-KEX failure.

Next diagnostic should instrument the probe's transport polls and executor progress across the KEX callback, with an independent OS-thread watchdog so a synchronous/blocking poll cannot suppress the diagnostic timeout. Preserve the production backend unchanged until that evidence distinguishes a blocked executor thread from a pending session-driver/handshake transition. Package publication and host protocol success are not guest acceptance. Password authentication, daemon startup, `/scheme/sftp`, filesystem operations and symlink confinement remain unaccepted; issue #5 stays open.

## Run 61 diagnostic instrumentation: host and Redox target gates green

Commit `ed2191806b1908bea1c860d1029689c279fff1f7` adds poll-state, pending-poll, wake-count and completion instrumentation around the standalone `russh::client::connect_stream` future. A six-second watchdog runs on a separate OS thread, independent of Tokio. This is diagnostic-only; production transport/runtime code is unchanged.

The WS-10 adapter workflow 50183115647 ([CI run](https://github.com/zharia/orun/actions/runs/50183115647)) completed successfully on this commit. The live host Russh runtime/EXT_INFO matrix and complete backend contract passed. Both standalone probe invocations against the host OpenSSH fixture passed: EXT_INFO enabled and disabled; each completed the Tokio timer preflight, accepted the pinned host key, completed KEX, returned the session handle, and authenticated by password. In both executions the watchdog stopped normally rather than reaching its deadline. The production adapter, standalone probe and scheme daemon all passed their Redox target checks. Basic Testing run 50183115622, Integration Testing run 50183115634 and website deployment run 50183115757 also passed.

This is important negative evidence: the instrumented probe does not reproduce the post-KEX stall on the host, and the host connection completes without a watchdog alert. The new instrumentation is cross-compiled for Redox, but has not yet been executed in a Redox guest. Cross-compilation is not proof that Redox OS-thread scheduling or the watchdog behaves correctly at runtime.

The next discriminating step is a fresh run of the manual `WS-10 Redox guest SFTP integration (main acceptance)` workflow against this main revision. Its existing verifier already installs and runs the companion probe in both EXT_INFO modes before starting the production daemon. The next guest evidence must capture `watchdog=deadline` state if the stall recurs: `poll_active`, `polls`, `pending`, `wakes`, and `completed`. A blocked poll, a yielded future with no wake, and a wake that does not lead to another poll imply different failure paths and must not be conflated.

The guest workflow remains `workflow_dispatch`-only and the available GitHub integration can inspect runs and artifacts but cannot dispatch this workflow. It must be started from the repository's Actions UI or another authorised dispatch client. No new guest acceptance result is claimed here. Authentication in the guest, daemon startup, `/scheme/sftp`, filesystem operations and symlink confinement remain unaccepted; issue #5 stays open.

## Run 62 finding: Redox executor wake without a subsequent poll

Run 62 ([guest acceptance](https://github.com/zharia/orun/actions/runs/50187792572), commit `c1746e596b4f27652364612a08bbc7587a78030c`) executed the poll/wake diagnostic in the unmodified Redox guest. Image verification, package build and publication, guest package installation, and the host OpenSSH transport contract all passed. The guest probe again reached TCP connection, pinned host-key acceptance, and completion of the Russh KEX callback, but did not return from `client::connect_stream`.

The measurement is `polls=1 pending=1 wakes=1 completed=false poll_active=false`. The outer future was polled once, yielded `Pending`, and its wrapped Waker was invoked once; no subsequent poll occurred before the independent six-second watchdog deadline. The Tokio timer preflight completed before the SSH operation. The outer Tokio timeout also did not complete during the stall. This is consistent with a wake-to-poll progression failure in the Redox runtime/executor path, but does not yet distinguish a runtime-wide scheduling stall from a task-specific wake/registration issue, or establish whether the observed wake was an I/O readiness notification or an internal self-wake.

The host OpenSSH probe remains green, and Redox cross-compilation remains green; neither demonstrates runtime correctness in the guest. EXT_INFO was disabled for the first probe attempt, so the stall is not explained by that extension negotiation option. The guest fails before authentication: no session handle or USERAUTH request is reached. Do not modify the production transport or claim WS-10 acceptance from these results.

Next diagnostic: establish whether the current-thread Tokio executor continues to run unrelated work while `connect_stream` is pending. Add a bounded heartbeat/timer task and a minimal self-waking future under the same runtime, record poll/wake sequence and thread identity, and retain the independent OS-thread watchdog. If unrelated tasks and timers stop too, investigate Redox current-thread runtime parking/driver wake integration. If they continue, isolate Russh's task/waker registration and socket-readiness path. Only then choose a production fix. WS-10 remains open; full authentication, daemon startup, `/scheme/sftp`, and filesystem operations remain unaccepted.

## Run 63 diagnostic: compare Tokio runtime topology

Run 62 ([guest run](https://github.com/zharia/orun/actions/runs/50190417144), commit `67d634edf826008b03612640ee6bf6acc67f29f1`) exercised the new heartbeat and self-wake checks in the unmodified Redox guest. The timer preflight completed and a minimal self-waking future was repolled twice, demonstrating that the current-thread runtime can process that simple wake path. During the Russh post-KEX stall, however, the heartbeat task remained at zero while the outer `connect_stream` future had yielded Pending and its Waker had been called once: `poll_active=false polls=1 pending=1 wakes=1 heartbeat=0 completed=false`. This points away from a universal self-wake failure and towards runtime progress/driver interaction during the pending Russh session. It does not establish the precise cause.

The next probe changes only Tokio runtime topology: it enables the multi-thread runtime and uses two worker threads, retaining the same Russh version, server endpoint, host key, credentials, timer preflight, self-wake test, heartbeat, and poll watchdog. Both EXT_INFO-disabled and default negotiation modes are run under the multi-thread runtime. The current-thread guest result is already captured in Run 62, so repeating it would add little information. The probe remains diagnostic-only; production daemon runtime and transport are unchanged. Redox target compilation and host checks must pass before another guest run. If the multi-thread probe completes, compare the two runtime modes before considering any production topology change. If it stalls with heartbeat progress, investigate Russh/session wake registration; if heartbeat remains zero, investigate the Redox runtime's worker scheduling/driver integration. WS-10 remains unaccepted until the production daemon completes the complete guest filesystem and confinement contract.
