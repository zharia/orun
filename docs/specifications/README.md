# Technical specifications

Specifications define required behaviour and externally observable contracts. Where used, MUST, MUST NOT, SHOULD and MAY have their RFC-style meanings.

| Area | Document | Status |
|---|---|---|
| Machine model | [machine-model.md](machine-model.md) | Draft |
| Identity and ownership | [identity.md](identity.md) | Draft |
| Lifecycle | [lifecycle.md](lifecycle.md) | Draft |
| State and persistence | [state-and-persistence.md](state-and-persistence.md) | Draft |
| Host compatibility | [host-compatibility.md](host-compatibility.md) | Draft |
| Snapshot and restore | [snapshot-restore.md](snapshot-restore.md) | Draft |
| State transfer and migration | [migration.md](migration.md) | Draft |
| Seats and devices | seats-and-devices.md | Planned |
| Security threat model | [security/THREAT_MODEL.md](security/THREAT_MODEL.md) | Draft |
| Redox SFTP client scheme | [storage/REDOX_SFTP_CLIENT_SCHEME.md](storage/REDOX_SFTP_CLIENT_SCHEME.md) | Implementation; guest acceptance pending |

A draft is not an approved specification. Each specification must identify status, scope, invariants, interfaces, errors, security implications and conformance tests. Drafts require review and explicit acceptance before they become normative.
- [Redox image build and reuse policy](runtime/REDOX_IMAGE_REUSE_POLICY.md) — explicit authorisation, cached-image selection and CI enforcement.
