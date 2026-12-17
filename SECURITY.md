# Security policy

Ọ̀run's identity, persistence, host trust and state transfer mechanisms are security-critical.

## Reporting

Do not publish exploitable vulnerability details in a public issue. Use GitHub private vulnerability reporting where available, or contact repository maintainers privately through GitHub. Include affected revision, impact, prerequisites and a minimal reproduction. Do not include real secrets or third-party data.

## Principles

- Treat hosts, peers, networks, storage and migration requests as untrusted until authenticated and authorised.
- Authenticate machine identity independently of host identity.
- Bind authorisation to explicit principals, machine identities, capabilities and operation scope.
- Protect state in transit and at rest; define key custody, rotation, revocation and recovery.
- Prevent replay, rollback, unauthorised cloning and split-brain authority.
- Make migration transactional or recoverable.
- Minimise privilege and exposed interfaces; default to deny.
- Use reviewed cryptographic libraries and standard protocols. Do not invent cryptography.
- Log security-relevant events without leaking credentials or sensitive payloads.

The initial threat model is in [docs/specifications/security/THREAT_MODEL.md](docs/specifications/security/THREAT_MODEL.md). It is a design document, not a completed security audit. This policy states requirements; it does not imply that controls are implemented or audited.