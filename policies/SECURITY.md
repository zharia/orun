# Security engineering policy

Security is a system property, not a final hardening phase. Every feature affecting identity, persistence, networking, host access, devices or migration must identify trust boundaries and failure modes.

Privileged operations require explicit authorisation and auditable outcomes. Remote interfaces must be authenticated, encrypted where appropriate, rate-limited and narrowly scoped. Never store secrets in source, fixtures, logs or issue reports. Use synthetic test identities and data.

No custom cryptographic primitives or protocols. Use established implementations and standards. Threat models and security specifications belong under docs/specifications/security/.
