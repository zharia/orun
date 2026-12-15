# Testing policy

Testing is divided into deliberately separate tiers. The purpose is rapid feedback on routine work without paying the cost of the entire test estate on every commit.

## Test layers

| Layer | Purpose | Expected use |
|---|---|---|
| Unit | Pure logic and local invariants | Frequent; fast |
| Component | A subsystem through real interfaces | Relevant changes and extended gates |
| Integration | Multiple real subsystems | Promotion boundary and explicit dispatch |
| End-to-end | User-visible machine lifecycle | Milestone and release gates |
| Regression | Previously observed defects and invariants | Permanent after defect fixes; run in the tier matching cost |
| Security | Threat-specific abuse and boundary tests | Security-sensitive changes and extended gates |
| Performance | Reproducible resource and latency measurements | Baselines and material changes; extended gates |

## GitHub Actions tiers

### Basic Testing

Runs on workstream branch pushes and promotion pull requests when relevant files change. It is the routine feedback loop.

It SHOULD contain fast, deterministic checks: patch hygiene, formatting, inexpensive static checks and focused unit tests for affected packages/workspaces.

It MUST NOT contain full QEMU boot suites, broad end-to-end suites, expensive fuzzing, exhaustive security suites or long performance benchmarks.

### Extended Testing

Runs only by explicit manual dispatch. It is not triggered by each branch commit.

It SHOULD include broader unit/component coverage, full workspace test targets, linting, documentation tests, dependency/security analysis, release builds, fuzz/property suites and expensive regression cases as implemented.

### Integration Testing

Runs for code-bearing pull requests targeting `main`, and by manual dispatch for diagnosis. It is not run on every workstream push.

It SHOULD exercise real subsystem boundaries, external process/protocol interactions, Redox/QEMU boot and guest operation, persistent storage, lifecycle and end-to-end workflows as those capabilities become available.

## Selection and promotion

- Every relevant workstream commit receives Basic Testing.
- A promotion pull request receives Basic Testing and applicable Integration Testing.
- Extended Testing is mandatory for changes affecting security boundaries, machine identity, persistent state, recovery, migration, concurrency, compatibility, performance-critical paths or release readiness, and whenever acceptance criteria require it.
- Assign a test to the least expensive tier that meaningfully exercises the behaviour.
- Do not duplicate the entire same suite across all three workflows without a specific assurance reason.
- Path filters MAY avoid code tests for unrelated changes, but must not leave required checks pending accidentally. Every applicable promotion path must produce an explicit result.

## Quality of tests

Tests should assert meaningful behaviour, not implementation trivia. Avoid flaky timing assumptions. Declare prerequisites for QEMU, hardware acceleration, network peers and privileged access. Use real interfaces at integration boundaries; mocks do not substitute for integration evidence.

A passing test proves only what it exercised. Track missing coverage as debt. A skipped or unavailable suite is not a pass: report it as not implemented/not applicable and state why. Preserve logs and exact commands for failures. Regression tests for fixed defects are permanent and should run in the cheapest tier that reliably catches recurrence.

## Current repository status

The repository is at project-foundation stage and does not yet contain a Cargo workspace or implemented runtime test harness. The workflows therefore conditionally execute Rust checks when a workspace exists and explicitly report unavailable integration harnesses. As implementation arrives, add concrete test commands and fixtures rather than inventing passing test coverage.
