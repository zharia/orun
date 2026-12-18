# Architecture Decision Records

ADRs record material architectural choices and their reasoning.

Statuses: Proposed (under discussion), Accepted (selected direction), Superseded (replaced), Rejected (considered and declined).

| ADR | Decision | Status |
|---|---|---|
| [0001](0001-redox-qemu-initial-platform.md) | Redox OS and QEMU x86-64 as initial platform | Accepted |
| [0002](0002-redox-sftp-scheme-adapter.md) | Redox SFTP client scheme adapter | Accepted |
| [0003](0003-state-ownership-and-lifecycle.md) | Machine-owned persistent state and explicit lifecycle authority | Proposed |
| [0004](0004-restart-based-migration-and-fencing.md) | Restart-based migration before live migration | Proposed |
| [0005](0005-project-license-and-governance.md) | Project licence and contribution governance | Proposed |

Create an ADR when a choice materially affects architecture, security, persistence, compatibility, public interfaces or long-term maintenance. Include context, decision, alternatives, consequences, risks and validation. An ADR records a decision; a specification defines normative behaviour.

Use TEMPLATE.md. Proposed ADRs do not establish policy until reviewed and accepted by the repository owner.
