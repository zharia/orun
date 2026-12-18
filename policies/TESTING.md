# Testing policy

Testing is divided into deliberately separate tiers. The purpose is rapid feedback on routine work without paying the cost of the entire test estate on every commit.

## Test layers

| Layer | Purpose | Expected use |
|---|---|---|
| Unit | Pure logic and local invariants | Frequent; fast |
| Component | A subsystem through real interfaces | Relevant changes and extended gates |
| Integration | Multiple real subsystems | Pre-promotion for material runtime changes; post-promotion on main |
| End-to-end | User-visible machine lifecycle | Milestone and release gates |
| Regression | Previously observed defects and invariants | Permanent after defect fixes; run in the tier matching cost |
| Security | Threat-specific abuse and boundary tests | Security-sensitive changes and extended gates |
| Performance | Reproducible resource and latency measurements | Baselines and material changes; extended gates |

## GitHub Actions tiers

### Basic Testing

Runs on workstream, fix and main branch pushes. It is the routine feedback loop.

It SHOULD contain fast, deterministic checks: patch hygiene, formatting, inexpensive static checks and focused unit tests for affected packages/workspaces.

It MUST NOT contain full QEMU boot suites, broad end-to-end suites, expensive fuzzing, exhaustive security suites or long performance benchmarks.

### Extended Testing

Runs only by explicit manual dispatch. It is not triggered by each branch commit.

It SHOULD include broader unit/component coverage, full workspace test targets, linting, documentation tests, dependency/security analysis, release builds, fuzz/property suites and expensive regression cases as implemented.

### Integration Testing

Runs on main for code-bearing changes and by manual dispatch for pre-promotion diagnosis. It is not run on every workstream push.

It SHOULD exercise real subsystem boundaries, external process/protocol interactions, Redox/QEMU boot and guest operation, persistent storage, lifecycle and end-to-end workflows as those capabilities become available.

### Build Redox

Runs only by explicit manual dispatch. It is a build workflow, not a routine test tier.

It installs the rootless Podman/FUSE host prerequisites on an Ubuntu runner, invokes the pinned `scripts/redox/build.sh` path, and uploads the build evidence and (optionally) the resulting disk image. It is separate from Integration Testing: producing an image does not demonstrate a successful QEMU boot or functioning guest userspace. It MUST NOT run on every workstream commit.

### Redox Boot Verification and WS-10 guest acceptance

These are evidence-producing end-to-end gates, not routine per-commit checks.

- **Redox Boot Verification** runs after a successful main-branch Build Redox workflow, and can be dispatched manually. It selects only a successful, unexpired image/evidence pair whose source configuration and kernel revision match the current pins, verifies the image digest, then boots QEMU and checks userspace commands, filesystem write/read and persistence across restart.
- **WS-10 Redox guest acceptance** also runs after a successful main-branch Build Redox workflow, and retains manual dispatch plus the dated acceptance sentinel for explicit reruns. It installs the outbound SFTP daemon in an unmodified guest and exercises the complete authentication, scheme, filesystem and confinement contract.
- Ordinary source pushes do not boot QEMU. A successful image build triggers one consolidated run of each applicable guest gate. Their evidence must remain independent: a successful boot does not prove SFTP acceptance, and a successful SFTP test does not by itself close the M1 userspace/persistence gate.
- Both workflows reject historical images unless build provenance records the exact pinned kernel ABI. They must not select an old image merely because its checksum or Redox source configuration matches.

## Selection and promotion

- Every relevant workstream commit receives Basic Testing.
- Material runtime changes receive applicable Integration Testing on the workstream branch before promotion.
- Main receives post-promotion Integration Testing for code-bearing changes.
- Extended Testing is mandatory for changes affecting security boundaries, machine identity, persistent state, recovery, migration, concurrency, compatibility, performance-critical paths or release readiness, and whenever acceptance criteria require it.
- Assign a test to the least expensive tier that meaningfully exercises the behaviour.
- Do not duplicate the entire same suite across all three workflows without a specific assurance reason.
- Path filters MAY avoid code tests for unrelated changes, but must not leave required checks pending accidentally. Every applicable promotion path must produce an explicit result.

## Quality of tests

Tests should assert meaningful behaviour, not implementation trivia. Avoid flaky timing assumptions. Declare prerequisites for QEMU, hardware acceleration, network peers and privileged access. Use real interfaces at integration boundaries; mocks do not substitute for integration evidence.

A passing test proves only what it exercised. Track missing coverage as debt. A skipped or unavailable suite is not a pass: report it as not implemented/not applicable and state why. Preserve logs and exact commands for failures. Regression tests for fixed defects are permanent and should run in the cheapest tier that reliably catches recurrence.

## Current repository status

The repository has no Ọ̀run runtime implementation or Cargo workspace yet. The manual Build Redox workflow now attempts the actual pinned image build and preserves evidence; it does not boot the guest. Actual guest operation still requires QEMU boot, functioning userspace, ordinary command execution and basic filesystem evidence before M1 can be closed.
