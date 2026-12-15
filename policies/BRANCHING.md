# Branching and promotion policy

## Branch model

Ọ̀run work is organised around explicit workstreams. Workstream implementation MUST take place on a dedicated branch; routine implementation MUST NOT be developed directly on `main`.

Use this naming convention:

```text
workstream/<workstream-id>-<short-description>
```

Examples: `workstream/ws-01-foundations`, `workstream/ws-03-runtime`, `workstream/ws-07-security`.

A branch should have one coherent workstream objective and bounded scope. Do not combine unrelated workstreams merely to reduce branch count. Related small commits may accumulate on the workstream branch. Reconcile it with current `main` before promotion.

Short-lived repair branches MAY use `fix/<issue>-<description>`. Experimental work uses `experiment/<description>` and is not eligible for promotion until brought into a workstream and made to satisfy its acceptance criteria.

## Main is the promotion branch

`main` is the reviewed, coherent, integration-ready project baseline—not a work-in-progress branch.

- Routine workstream commits MUST remain on their dedicated workstream branch.
- Only noteworthy, significant, coherent updates SHOULD be promoted to `main`.
- **Do not create pull requests.** Promotion is performed directly after validation, by rebasing the workstream onto current `main` and fast-forwarding `main` to the validated workstream head. If histories have diverged, reconcile them on the workstream branch; do not force-push or overwrite unrelated work.
- A promotion should represent a meaningful capability, completed issue, architectural decision, security correction, milestone increment or independently reviewable result—not every trivial commit.
- Before promotion, record scope, rationale, checks and tests executed, results, known limitations and relevant issue/specification links.
- Never bypass branch protection or required checks. If GitHub prevents a direct promotion, stop and report the administrative constraint rather than creating a pull request or forcing the update.

The default promotion gate is successful Basic Testing and applicable Integration Testing. Extended Testing is required when a change affects security boundaries, persistence/state formats, identity, migration, concurrency, compatibility, performance-critical paths, release readiness, or when acceptance criteria explicitly require it. A maintainer may require Extended Testing for any material risk.

Documentation-only and policy-only promotions still require Basic Testing; Integration Testing may be recorded as not applicable with an explicit reason.

## Branch lifecycle

1. Select the workstream and its issue/acceptance criteria.
2. Create or continue its dedicated `workstream/*` branch from current `main`.
3. Make coherent commits and run Basic Testing for relevant changes.
4. Run Extended Testing deliberately when warranted; it is not triggered on every push.
5. Run applicable Integration Testing on the workstream branch before promotion.
6. Rebase the workstream branch onto current `main`, resolve conflicts there, and rerun affected checks.
7. Fast-forward `main` directly to the validated workstream head. Verify the resulting main SHA and CI status.
8. Close or archive the branch after promotion when no longer active. Retain long-running branches only while active and manage their divergence.

## Workstream ownership and parallelism

Each active workstream SHOULD have one clearly identified branch as its integration locus. Parallel contributors on the same workstream SHOULD coordinate through that branch or short-lived branches based on it; they MUST NOT create competing long-lived branches for the same objective.

Cross-workstream dependencies MUST be explicit. Do not promote half-finished dependent work to `main` merely to make another branch build. Promote prerequisites first or use a documented dependency branch.

## Workflow separation

| Workflow | Automatic trigger | Purpose |
|---|---|---|
| Basic Testing | Workstream, fix and main pushes; manual dispatch | Fast hygiene, formatting and focused unit checks |
| Extended Testing | Manual dispatch | Broader suite, linting, documentation and release-oriented checks |
| Integration Testing | Main pushes for relevant paths; manual dispatch | Post-promotion cross-component, QEMU/Redox and end-to-end validation; manual pre-promotion validation |
| Build Redox | Manual dispatch | Resource-intensive pinned Redox image build; uploads image and evidence |

Extended Testing MUST NOT run on every workstream commit. Integration Testing MUST NOT run on every workstream commit; it runs on main after promotion or when explicitly dispatched on a workstream branch. Build Redox MUST run only when explicitly dispatched, not on every push. Run the relevant manual integration gate before promoting changes that require it. Workflow path filters and test-layer selection SHOULD keep routine feedback fast.

A workflow without an applicable test harness MUST report that limitation explicitly. It MUST NOT claim an unimplemented test was executed or passed. Add concrete test commands as implementation arrives while preserving the separation of tiers.

## Required checks and repository settings

The intended protection for `main` is:

- Disallow force pushes and deletion of `main`.
- Require successful status checks where GitHub's rules can be reconciled with direct, validated promotion.
- Require branches to be up to date where practical.
- Keep administrative permissions limited.

Branch protection/ruleset configuration is an administrative GitHub setting. Committing this policy and workflow files does not activate protection. Read back and verify the GitHub settings before claiming they are active.

## Exceptions

An emergency security or availability fix may use an expedited process only with explicit maintainer authorisation, recorded rationale and narrow scope. Deferred checks MUST be run promptly and the exception documented. This policy does not authorise bypassing GitHub-enforced protections.
