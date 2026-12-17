# ADR-0005: Project licence and contribution governance

- Status: Proposed — owner approval required
- Date: 2026-12-17

## Context

The repository describes Ọ̀run as an open project and has contribution/security policies, but no project-wide LICENSE file or accepted licence decision. External users cannot safely determine their rights to use, modify or redistribute the project.

## Proposed decision

Recommend Apache License 2.0 for project-authored source and documentation, with third-party components retaining their own licences and notices. Apache-2.0 is permissive and includes an explicit patent grant.

Recommend Developer Certificate of Origin (DCO) sign-off for contributions rather than a bespoke copyright assignment or broad contributor licence agreement. Maintainers review changes under the published branch, testing, documentation and security policies. Material architecture changes require an ADR; releases require provenance and dependency/licence review.

This recommendation is not effective until the repository owner accepts it. No LICENSE file is added by this proposed ADR.

## Alternatives

- MIT: simpler text, but no express patent grant.
- GPL-3.0: stronger copyleft, but may not match the intended permissive infrastructure ecosystem.
- Dual licensing: adds legal and operational complexity and requires a clear rights-holder process.
- No licence: leaves reuse and contribution rights ambiguous and is not acceptable for an open project.

## Consequences after approval

An accepted decision adds exact licence text, copyright notice, SPDX metadata, third-party notices and DCO instructions. CI checks licence metadata and dependency compatibility. Existing contributions are reviewed for provenance before release.

## Required owner decision

Accept Apache-2.0 and DCO, select another licence/governance model, or defer public distribution. Until the decision is Accepted and LICENSE is present, M0 remains open.