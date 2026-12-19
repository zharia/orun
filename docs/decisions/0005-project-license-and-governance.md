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

## Current review packet — 2026-12-19

This ADR remains **Proposed — owner approval required**. The recommendation is Apache-2.0 for project-authored material with DCO sign-off; neither is effective until explicitly approved. The implementation workstream must not create a LICENSE, NOTICE, SPDX grant or contribution-signoff requirement by implication.

The owner decision is one of:

1. **Approve** the proposed Apache-2.0/DCO model. This authorises the follow-up licence/notice/contribution-policy changes and compatibility checks.
2. **Choose an alternative** (MIT, GPL-3.0, dual licensing or another specified model) and record the rationale and exact terms.
3. **Defer public distribution** and record the restrictions that apply until a licence is selected.

The decision record must include the approving authority, date, selected licence, contribution model and the permitted scope of project/third-party materials. Until then, the legal status remains unresolved.
