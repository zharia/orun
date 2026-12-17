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

Russh emits versioned JSON state events alongside its human-readable trace. The schema is engineering/diagnostics/sftp-event.schema.json; normalise and validate them with engineering/diagnostics/normalise_sftp.py path/to/daemon.log --output .orun/evidence/diagnostics/sftp-events.jsonl. Events carry a process-session identifier and monotonic timestamp, and never include credentials.

Use engineering/diagnostics/collect.py --output .orun/evidence/diagnostics --input guest=path/to/guest.log to collect files. Text diagnostics are redacted for common secret patterns and private-key blocks. Files whose names resemble private keys, password/secret/token stores or environment files are excluded. Review the bundle before publishing it; automated redaction cannot guarantee removal of every secret or personal datum. The collector and failure classifier have unit tests in tests/engineering.

## Redox cache contract

engineering/cache/validate-redox.sh validates the configured upstream, exact pinned revision and generated .config without mutating the cache. OCI image IDs are recorded when Podman is available. A cache miss is an explicit bootstrap condition; an incompatible restored cache is discarded and rebuilt from the pinned source; a cache is never used without provenance validation.

The Redox image itself must be verified against its build-produced SHA-256 evidence. Never treat a cache key as provenance or integrity proof.

The guest-acceptance and manual image-build workflows share the same source-aware fingerprint: the Redox configuration, build scripts, recipes, patches, Cargo lockfile and all `crates/orun-sftp-*/**` inputs. The cache key is partitioned by the pinned Redox configuration and that fingerprint; compatible run-scoped entries can be restored by either workflow. A fingerprint mismatch retains the pinned source checkout and reusable OCI base image but discards compiled Redox outputs. Both workflows persist the fingerprint and save reusable state even after an interrupted or failed package/image build, so a subsequent run can resume rather than restart the entire toolchain build. The guest workflow also reports cache footprint to make cache-save failures visible. Rust source inputs are part of the fingerprint; changing transport or daemon code cannot silently reuse an old package build. The complete Redox build tree is cached, including the upstream `build/podman` home-volume mount used by the container; this retains the Redox toolchain's `sccache` store alongside Make/Cargo outputs. Host Cargo registry and Git checkouts and the OCI base image are cached separately in the same cache entry. Cache snapshots use run/attempt-scoped keys because GitHub cache entries are immutable; the fingerprint restore prefix allows each subsequent run to restore the latest compatible snapshot and publish a newer one, including after a failed or interrupted build. The guest workflow explicitly exports `redox-base` to an OCI archive before saving the snapshot.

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
