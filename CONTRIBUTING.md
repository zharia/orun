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

## Workflow
Work directly on the established repository branch for routine changes. Do not create pull requests or extra branches merely for routine work. Respect branch protection and required checks; never bypass them. Keep commits coherent and changes reviewable. Significant milestones require explicit evidence.

## Validation
Run focused checks first, then required project gates. Record exact commands and outcomes. A passing test proves only the behaviour and configuration it exercised.

## Documentation
Normative requirements belong in specifications; architectural choices in ADRs; canonical terms in the ontology; planned work in the roadmap and planning records; known deficiencies in the technical-debt register.

## Security
Never commit credentials, private keys, access tokens, personal data or machine images containing secrets. Report vulnerabilities privately as described in SECURITY.md.
