# Ọ̀run initial threat model

- Status: Draft for security review
- This is a design threat model, not a completed audit or proof that controls are implemented.

## Security objectives

1. Preserve machine identity independently of host identity.
2. Permit only authorised principals to control a machine.
3. Ensure at most one runtime can commit authoritative state.
4. Preserve integrity/confidentiality of persistent state and snapshots.
5. Prevent replay, rollback, unauthorised cloning and split-brain migration.
6. Reject incompatible/untrusted hosts before authority transfer.
7. Provide recoverable and auditable outcomes without leaking secrets.
8. Preserve meaningful local operation without a mandatory central service.

## Assets

| Asset | Required property | Compromise impact |
|---|---|---|
| Machine ID and authority | Authenticity, uniqueness, continuity | Identity theft/takeover |
| Principal credentials | Confidentiality, revocability | Unauthorised control |
| Persistent state | Confidentiality, integrity, availability | Disclosure, loss, tampering |
| Runtime memory/devices | Confidentiality, integrity | Secret extraction, execution tampering |
| Snapshots/manifests | Integrity, provenance | Rollback, clone, restore corruption |
| Execution lease/epoch | Uniqueness, monotonicity | Split-brain writes |
| Host manifest | Authenticity, freshness | Malicious/incompatible placement |
| Migration journal | Integrity, durability | Ambiguous authority transfer |
| Build artefacts/dependencies | Provenance, integrity | Supply-chain compromise |
| Audit records | Integrity, confidentiality | Repudiation or data leakage |

## Adversaries

Unauthenticated network attacker; malicious peer or host; compromised host administrator; compromised guest process; malicious/compromised operator; storage attacker; supply-chain attacker; insider. Capabilities include intercept/replay/redirect/delay/flood, lie about capabilities, inspect guest memory, tamper with storage, retain stale copies, misuse delegated privileges and compromise build inputs.

## Trust boundaries

1. Principal to control plane: credentials, authorisation and scope.
2. Control plane to host: host authentication, capability claims and admission.
3. Host to runtime: hypervisor isolation, memory and device access.
4. Runtime to storage: durability, encryption and integrity.
5. Snapshot/restore: manifest authentication, version validation and clone control.
6. Migration: network, journal, fencing and authority commit.
7. Seat to machine: input/output and peripheral attachment.
8. Source/build pipeline to deployed image: provenance and signing.

A conventional QEMU host administrator can inspect guest memory and storage. Without confidential-computing support, Ọ̀run MUST NOT claim guest plaintext confidentiality from a malicious host operator.

## Threats and required mitigations

| Threat | Required mitigation |
|---|---|
| Identity theft | Independent machine authority; explicit clone workflow |
| Unauthorised control | Scoped authorisation, expiry, revocation and audit |
| Replay | Nonces, operation IDs, epochs and expiry |
| Split brain | Enforced fencing and one authoritative epoch |
| Malicious host | Authenticated capability manifest; disclose host trust limits; optional attestation |
| Snapshot tampering | Content digests, authenticated manifest, encryption and restore validation |
| Data disclosure | Encryption at rest/in transit; separate key custody |
| Rollback | Monotonic generation, signed journal and explicit rollback authorisation |
| Denial of service | Timeouts, bounded queues, retry/recovery and documented availability limits |
| Incompatible restore | Versioned compatibility profile and fail-closed preflight |
| Key loss/compromise | Rotation, revocation, recovery and incident process |
| Supply-chain compromise | Pinned inputs, provenance, digest/signature verification and dependency review |
| Audit evasion | Protected audit records, redaction and access control |

## Required controls

Default deny for identity-bound/remote operations. Authenticate principals, hosts and machine authority separately. Authorise each operation against Machine ID, principal, scope and epoch. Use reviewed cryptographic libraries. Encrypt state and transfer payloads as required. Authenticate manifests and verify every digest before restore. Reject stale epochs and unsupported mandatory versions. Keep secrets out of command lines, environment dumps, logs and ordinary snapshots. Use least privilege. Record security transitions with operation ID and principal attribution. Preserve failure evidence without secrets.

## Residual risks

A compromised conventional host/hypervisor can inspect guest memory and influence execution. Denial of service cannot be eliminated. Key loss may make a machine unrecoverable without a deliberate recovery authority. Live migration, cross-architecture translation, hardware attestation and key escrow are unresolved. No cryptographic identity format or fencing implementation is approved by this draft.

## Review gates

Before remote multi-host migration, approve identity/key design, host trust/attestation, state encryption, anti-rollback, fencing, recovery, audit and supply-chain provenance. Test malicious host claims, stale epochs, copied snapshots, interrupted transfer, credential revocation and key-loss recovery.