# Contributing to Ọ̀run

Read the project scope, ontology, relevant specifications and decision records before changing behaviour.

## Engineering expectations
- Prioritise correctness, security, recoverability and observability over premature optimisation.
- Keep machine identity, host execution, persistent state and seats conceptually separate.
- Make compatibility requirements explicit; never presume arbitrary hosts can exchange runtime state.
- Prefer maintained standards-based components; never invent cryptography.
- Add tests at the layer where behaviour is defined: unit, component, integration, end-to-end and regression.
- Do not represent a stub, mock or unverified path as production-ready.
- Update specifications, ADRs, ontology, roadmap and debt register when a change affects them.

## Workflow and branch policy

All workstream implementation MUST take place on a dedicated `workstream/<workstream-id>-<description>` branch. Do not develop routine work directly on `main`. Read [the branching and promotion policy](policies/BRANCHING.md).

`main` is reserved for noteworthy, coherent, validated promotions—not routine commits. Accumulate related work on the workstream branch, rebase it onto current `main`, run the applicable checks, and fast-forward `main` directly to the validated head.

**Do not create pull requests.** If direct promotion is blocked by repository protections, stop and report the constraint; do not create a PR or force the update.

## Validation

Run Basic Testing on relevant workstream changes. Run Integration Testing on the workstream branch before promotion when the changed capability requires it. Run Extended Testing when risk or acceptance criteria require it. Record exact commands and outcomes. A passing test proves only the behaviour and configuration it exercised.

## Documentation

Normative requirements belong in specifications; architectural choices in ADRs; canonical terms in the ontology; planned work in the roadmap and planning records; known deficiencies in the technical-debt register.

## Security

Never commit credentials, private keys, access tokens, personal data or machine images containing secrets. Report vulnerabilities privately as described in SECURITY.md.
