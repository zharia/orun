# Ọ̀run project governance

- Status: Initial governance proposal; maintainer identities and licence approval remain repository-owner decisions.

## Roles

- Repository owner: controls repository settings, appoints maintainers and approves project-wide legal/governance changes.
- Maintainers: review and merge contributions, enforce security/quality gates, maintain release integrity and resolve routine project decisions.
- Contributors: submit changes with provenance, tests and documentation; contribution does not grant maintainer authority.
- Security reporters: report vulnerabilities privately under SECURITY.md.

No role grants authority over a machine merely by granting repository or host access.

## Decision making

Routine implementation choices are made by maintainers within accepted specifications and ADRs. Material changes to identity, authority, state formats, compatibility, security, public interfaces or long-term maintenance require an ADR.

An ADR records context, decision, alternatives, consequences, risks and validation. Proposed ADRs are not binding. Accepted ADRs are superseded only by a new reviewed ADR. Where maintainers disagree, record alternatives and unresolved risks; the repository owner resolves project-level and legal/governance deadlocks.

## Contributions

Contributors follow CONTRIBUTING.md, policies/BRANCHING.md and policies/TESTING.md. Work proceeds on authorised workstream branches. Main is reserved for coherent promotions. A contribution must not introduce secrets, unlicensed code, unreviewed cryptography or claims unsupported by evidence.

## Security

Security issues are reported privately as described in SECURITY.md. Public issues must not contain exploit details or secrets. Maintainers coordinate triage, remediation and disclosure. Security-sensitive changes require threat-model review and regression tests.

## Releases and provenance

A release identifies source revision, build inputs, dependency versions, artefact digests and validation evidence. Third-party licence notices and security advisories are reviewed. No unverified build/test result is represented as release acceptance.

## Legal and contributor terms

Project-wide licence and DCO policy remain subject to owner approval in ADR-0005. Until approved and a LICENSE file is committed, the repository must not claim a project-wide licence or invite redistribution under an assumed licence.