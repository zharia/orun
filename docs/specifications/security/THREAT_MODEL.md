# Ọ̀run initial threat model

- Status: Draft for architecture/security review; not an approved security case
- Scope: machine identity, lifecycle authority, host execution, persistent state, snapshots, recovery, transfer, control plane and seats
- Review boundary: this model records current assumptions and required controls. It does not claim that the controls are implemented or that the platform is safe for hostile-host execution.

## 1. Security objectives

1. **Identity continuity:** a Machine ID remains bound to the same logical machine across runtime replacement and compatible-host transfer.
2. **Single-writer authority:** no two runtimes can concurrently commit authoritative machine state.
3. **State integrity:** only complete, authenticated and policy-authorised state generations may become authoritative.
4. **Confidentiality:** machine data, credentials, snapshots and authority material are disclosed only to authorised principals and explicitly trusted execution environments.
5. **Authorised lifecycle:** create, start, stop, snapshot, restore, migrate, clone and retire operations are authenticated, scoped, replay-resistant and auditable.
6. **Fail-closed compatibility:** unsupported or unverifiable host, device, ABI and state-format requirements prevent activation or authority transfer.
7. **Recoverability:** interrupted operations reconcile to one durable outcome without silently losing the last committed generation or reviving stale authority.
8. **Local operability:** ordinary local operation does not depend on an always-available remote coordinator; any offline authority model must still preserve the single-writer invariant.

These objectives are intended requirements. They are not present-day implementation guarantees.

## 2. System and security-relevant components

- **Machine authority:** cryptographic authority associated with a logical machine and used to authorise identity-bound transitions.
- **Principal and delegation policy:** owners, operators and service identities with bounded permissions.
- **Control plane:** lifecycle API, policy evaluation, durable operation journal, authority epoch/lease coordination and host admission.
- **Host:** physical or virtual execution provider, including its administrator, hypervisor, firmware, devices, local storage and network.
- **Runtime instance:** one execution of a machine on one host; contains volatile state and may hold a time-bounded or epoch-bound execution capability.
- **Persistent-state store:** block/object/file storage holding authoritative generations, manifests and snapshots.
- **Snapshot/transfer path:** manifest generation, encryption, integrity verification, transport and restore.
- **Compatibility evaluator:** checks host capability manifests, runtime/ABI requirements, device bindings and state-format support.
- **Seats:** terminal/GUI interaction endpoints and their input/output channels.
- **Build and release chain:** source repositories, pinned upstream inputs, toolchains, package repositories, build containers, CI identities and release artifacts.

## 3. Assets and security impact

| Asset | Security property | Impact if compromised |
|---|---|---|
| Machine ID and identity binding | Authenticity, uniqueness, continuity | Impersonation, cloning, loss of continuity |
| Machine authority keys | Confidentiality, integrity, availability | Unauthorised lifecycle transitions or permanent loss of control |
| Principal credentials and delegation | Confidentiality, scope, revocation | Privilege escalation and takeover |
| Execution epoch/fencing state | Integrity, monotonicity, freshness | Split-brain and stale writes |
| Authoritative persistent generations | Confidentiality, integrity, durability | Data disclosure, corruption or loss |
| Snapshot manifests and content | Authenticity, integrity, anti-rollback | Restore of forged, incomplete or stale state |
| Encryption keys and key-recovery material | Confidentiality, recoverability | Data exposure or unrecoverable machine |
| Host capability/attestation evidence | Authenticity, freshness | Placement on an unsuitable or malicious host |
| Lifecycle and migration journal | Integrity, durability, ordering | Ambiguous recovery and authority duplication |
| Seat credentials and I/O channels | Authentication, isolation | User-session takeover or input/output disclosure |
| Build inputs and release artifacts | Provenance, integrity | Supply-chain compromise and persistent guest compromise |
| Audit records | Integrity, availability, attribution | Undetected misuse and inability to investigate |

## 4. Trust boundaries

1. **Principal ↔ control plane:** caller identity, delegation scope, request freshness and authorisation.
2. **Control plane ↔ authority store:** durable ordering, compare-and-swap/transaction semantics, epoch monotonicity and journal integrity.
3. **Control plane ↔ host:** host authentication, capability claims, resource admission and attestation.
4. **Host administrator/hypervisor ↔ runtime:** memory, CPU state, virtual devices, console, debugging and introspection.
5. **Runtime ↔ persistent storage:** block/object integrity, durability acknowledgement, encryption and stale-generation rejection.
6. **Source host ↔ target host:** authenticated transfer, manifest verification, target quarantine and authority fencing.
7. **Machine ↔ seat:** seat authentication, channel isolation, attach/detach authority and clipboard/device exposure.
8. **Build system ↔ upstream supply chain:** source pinning, dependency provenance, signing keys and artifact publication.
9. **Guest ↔ external services:** network identity, credentials, broker/storage APIs and remote service trust.

A security review must not collapse Machine ID, Principal ID, Host ID, Runtime ID, Snapshot ID, Migration ID and Seat ID into one credential or identifier.

## 5. Adversaries and capabilities

### In-scope adversaries

- Unauthenticated remote network attacker able to observe, delay, replay, reorder or drop traffic.
- Authenticated but over-privileged or compromised principal attempting to exceed delegated scope.
- Compromised seat or guest process attempting to access another seat, machine or host resource.
- Malicious or compromised storage provider able to read, replay, corrupt, omit or reorder stored objects.
- Malicious or compromised host administrator/hypervisor able to inspect or alter guest execution unless hardware protections explicitly prevent it.
- Compromised peer or target host attempting to impersonate capabilities or retain a stale runtime.
- Compromised CI worker, package mirror, build dependency or signing credential.
- Operator error, including restoring the wrong image, reusing authority material or bypassing compatibility checks.

### Capabilities assumed

An adversary may control network timing and availability; submit malformed, duplicated or stale requests; possess a copied disk image or snapshot; compromise one principal or one host; exploit implementation defects; and exploit weak configuration or supply-chain inputs.

### Initial exclusions

Physical invasive attacks, unknown hardware side channels, compromise of the cryptographic primitives themselves and nation-state compromise of every independent trust root are not solved by this initial design. Exclusion does not mean these risks are impossible; it means they require separate analysis before high-assurance deployment.

## 6. Explicit trust assumptions and limits

- **Host confidentiality:** a conventional hypervisor host is trusted with the plaintext and live memory of the guest unless a supported confidential-computing design is implemented and independently attested. Disk encryption alone does not protect memory from a malicious host.
- **Host integrity:** a host may deny service. It must not be allowed to unilaterally redefine Machine ID, issue authority epochs or declare itself compatible without an independently verifiable policy decision.
- **Authority store:** automatic failover and migration require a durable, strongly ordered authority primitive (for example, a linearizable compare-and-swap or equivalent fencing service). A timeout or expired heartbeat alone does not prove that a source runtime has stopped.
- **Storage:** remote or host-local storage is not trusted for integrity merely because it is reachable. Authenticated manifests and content verification are required.
- **Cryptography:** use established protocols and reviewed libraries. No custom cryptographic algorithms, key exchange or signature formats.
- **Offline operation:** local-first operation is a product objective, but offline operation cannot bypass single-writer fencing. If authority cannot be established, the machine may remain available in a read-only or stopped mode rather than risk split-brain.

These assumptions create an important design tension: a fully malicious host cannot be trusted with guest confidentiality, while local operation and portable recovery must remain useful. The initial implementation must state which hosts are trusted and reject stronger security claims until confidential execution and attestation are designed.

## 7. Threat register and required controls

| ID | Threat / abuse case | Required controls | Residual risk / evidence |
|---|---|---|---|
| T-01 | Machine ID spoofing or host-derived identity | Independent Machine ID; signed identity binding; separate Host/Runtime IDs | Key custody and identity recovery remain design decisions |
| T-02 | Snapshot or disk image cloned and booted twice | Explicit clone operation with new identity, or quarantine; single-writer epoch; authority not stored as reusable plaintext in ordinary image | A compromised authority root can still authorise malicious clones |
| T-03 | Two runtimes commit concurrently | Monotonic execution epoch; fencing enforced at the authoritative write boundary; durable authority journal | Requires a concrete fencing primitive and partition tests |
| T-04 | Replayed lifecycle/migration request | Unique operation ID, nonce, expiry, current-state precondition, epoch binding and idempotent result | Clock skew and offline replay policy need specification |
| T-05 | Rollback to stale snapshot or authority metadata | Monotonic generation/epoch, signed manifest, anti-rollback policy and trusted latest-generation record | Recovery after authority-store loss requires a defined root of trust |
| T-06 | Snapshot disclosure or tampering | Authenticated encryption, per-object digest, signed manifest, least-privilege access and key separation | A malicious active host may still inspect plaintext |
| T-07 | Malicious storage omits/reorders/corrupts blocks | Content-addressed or digest-verified objects; immutable committed generations; completeness checks | Availability remains dependent on replicas/backups |
| T-08 | Malicious host lies about compatibility | Authenticated capability manifest, freshness, provenance and attestation where required; fail closed on unverifiable fields | Attestation coverage and vendor trust remain open |
| T-09 | Host compromise reads guest RAM or credentials | Explicit host trust classification; minimise secrets in guest; use confidential-computing only with supported attestation | No confidentiality guarantee on an untrusted conventional host |
| T-10 | Source resumes after migration commit | Atomic authority epoch change; stale epoch rejected by storage/control plane; durable migration journal | Must test delayed source packets and partition healing |
| T-11 | Partial migration or restore leaves ambiguous authority | Idempotent phases, durable intent/result records, target quarantine, reconciliation and recovery states | Recovery controller itself becomes security-critical |
| T-12 | Principal credential theft or privilege escalation | Scoped delegation, short-lived credentials, revocation, step-up for destructive operations and audit | Recovery of a compromised owner identity needs policy |
| T-13 | Seat hijack or cross-seat access | Per-seat identity, channel isolation, explicit attach permissions, detach revocation and no implicit machine ownership | Input devices, clipboard and GUI forwarding need separate review |
| T-14 | Device passthrough leaks host authority or state | Explicit device capability allowlist, isolation/IOMMU where applicable, host-bound classification and detach cleanup | Device-specific DMA and firmware risks remain |
| T-15 | Supply-chain compromise | Pinned source/dependency revisions, checksums/signatures, reproducible or attestable builds, protected release credentials and artifact provenance | Mutable upstream build inputs remain a known residual risk until hermeticity improves |
| T-16 | Denial of service or resource exhaustion | Per-principal quotas, bounded queues, admission control, rate limits, timeouts and backpressure | Availability cannot be guaranteed against a controlling host/network |
| T-17 | Secret leakage through logs, crash dumps or snapshots | Redaction, secret-file permissions, no secrets in command lines/env, dump policy and snapshot exclusion rules | Debugging features may reintroduce leakage |
| T-18 | Operator restores wrong machine or target | Machine ID and generation displayed/verified, explicit confirmation for destructive actions, signed manifests and audit | Human error remains possible; recovery tooling must be clear |

## 8. Security invariants

1. Knowing a Machine ID, possessing a disk image or controlling a host does not by itself grant machine ownership or authority.
2. No stale execution epoch may commit authoritative state after a newer epoch is committed.
3. No target runtime becomes authoritative before identity, manifest, integrity and compatibility verification.
4. An ambiguous authority-transfer result leaves the machine stopped/quarantined until reconciliation.
5. Secrets are not included in ordinary snapshots or logs unless a separately approved, encrypted recovery design requires them.
6. Unsupported or unverifiable mandatory compatibility properties fail closed.
7. Lifecycle and migration operations are attributable, idempotent and durably journalled.
8. A host failure or network partition must not cause two authoritative runtimes.
9. A retired Machine ID is not silently reused.
10. Security-sensitive code paths have negative tests as well as success-path tests.

## 9. Required security testing

- Identity: forged binding, duplicate identity, unauthorised clone and key-recovery abuse.
- Authority: stale epoch writes, simultaneous activation, delayed packets, split network and coordinator restart.
- Replay: duplicate operation ID, expired nonce, reordered requests and old signed manifest.
- Storage: truncated, reordered, substituted and corrupted objects; missing block; stale generation.
- Snapshot/restore: wrong Machine ID, unsupported format, invalid signature, missing key and partial restore.
- Host admission: stale or forged capability manifest, missing required device, resource exhaustion after reservation and failed attestation.
- Migration: failure injection before and after every durable phase, target loss after commit and stale source reappearance.
- Seats/devices: unauthorised attach, revoked seat, cross-seat I/O, device detach and DMA isolation.
- Supply chain: dependency substitution, checksum mismatch, unsigned release artifact and compromised build identity.
- Operations: audit completeness, secret redaction, backup restore and incident recovery.

Tests must use synthetic identities and data. Do not put real keys, credentials or private machine state in CI artifacts.

## 10. Operational requirements

- Security-relevant lifecycle and authority changes produce structured audit events with actor, Machine ID, operation ID, prior/new epoch, result and reason; secret payloads are excluded.
- Logs and metrics must distinguish authentication failure, authorisation failure, compatibility rejection, integrity failure, fencing rejection and ordinary availability failure.
- Backups must be encrypted, integrity-checked and periodically restore-tested.
- Key rotation, revocation, recovery, operator break-glass and incident response require documented procedures before production use.
- Security exceptions are explicit, scoped, time-bounded, auditable and recorded as residual risks.

## 11. Open design decisions

The following are not settled by this threat model and require ADRs before implementation:

- Machine authority key hierarchy, algorithm suite, signing envelope, custody, rotation, revocation and recovery.
- Whether one owner or multiple co-owners are supported and how delegation is revoked offline.
- The authority/fencing store and its availability, consistency and local-first failure semantics.
- Host attestation roots, confidential-computing support and the minimum trusted-host profile.
- Snapshot encryption-key ownership, escrow/recovery and whether any authority material may be restored.
- Seat authentication, terminal/GUI forwarding and device permissions.
- Audit retention, privacy, tamper-evidence and operator access.
- Supply-chain trust roots and the required reproducibility level for release artifacts.

## 12. Review and acceptance

This is an initial threat model for architecture review, not a certification or proof of security. Before M0 can close, reviewers must validate the trust assumptions, prioritise the threat register, assign owners to high-risk controls and record accepted residual risks. Before remote transfer, automated failover or decentralised placement is enabled, the identity, fencing, host-trust and recovery decisions above must be accepted and backed by conformance tests.



## 13. Initial review prioritisation

The following is a provisional review order based on the potential impact described above. It is not a likelihood estimate, risk acceptance or claim that mitigations are implemented.

| Priority | Threats | Reason for review order | Required decision/evidence before enabling the capability |
|---|---|---|---|
| Critical | T-02, T-03, T-05, T-10, T-11 | Duplicate authority, stale writes, rollback and ambiguous transfer can corrupt or fork the logical machine | Select the authority/fencing primitive; define durable epoch semantics; test partitions, delayed source reappearance and interrupted commit/recovery |
| High | T-01, T-04, T-06, T-08, T-09, T-12, T-15, T-17 | Identity takeover, replay, disclosure, malicious hosts, credential compromise and supply-chain compromise can undermine the trust model | Define identity/key custody, request freshness, encryption/key recovery, host trust profile, contributor/release controls and secret handling |
| Medium | T-07, T-13, T-14, T-16, T-18 | Storage availability, seat/device isolation, resource exhaustion and operator error can cause serious but more bounded failures | Specify provider guarantees, seat/device permissions, quotas/backpressure and explicit recovery confirmation |

Priority is intentionally not a numeric risk score: likelihood and exposure depend on the eventual deployment model, which has not yet been selected.

## 14. M0 review record

| Review item | Current evidence | Status |
|---|---|---|
| Initial platform decision | Accepted ADR-0001; Nix is clarified as optional development tooling, while the Redox image build uses rootless Podman | Accepted |
| Machine/host identity boundary | Accepted ADR-0002; machine identity is independent of host and runtime identity | Accepted |
| Architecture index | docs/architecture/README.md links the ADR index, accepted baseline decisions and this threat model | Updated |
| Threat model content | Assets, adversaries, trust boundaries, trust assumptions, 18 threat cases, required controls, invariants, test requirements and operational requirements are recorded above | Draft complete; owner/security review pending |
| Critical residual risks | Authority/fencing primitive, identity key custody/recovery, malicious-host confidentiality and supply-chain trust roots remain open design decisions | Not accepted |
| Project licence and contribution terms | Proposed ADR-0005 recommends Apache-2.0 and DCO; no LICENSE has been added | Owner decision required |

M0 must not be marked complete merely because these documents exist. It requires an explicit owner decision on the project licence/contribution model and an owner/security review that accepts, rejects or assigns the listed residual risks. The review must not imply that unimplemented controls are already effective.

## Owner/security review disposition register — 2026-12-19

**Status: draft for review; no residual risk below is accepted.** The threat model records required controls and trust assumptions, not implemented guarantees. The following decisions must be made by the owner/security reviewer before M0 can close:

| Decision | Required review outcome | Current status |
|---|---|---|
| Authority and fencing primitive | Select the durable, strongly ordered primitive; define epoch/lease issuance, revocation, source fencing, offline behaviour and split-brain recovery. Heartbeat expiry alone is insufficient. | Open — design decision and proof required |
| Machine identity key custody and recovery | Define generation, hardware/software custody, signing format, rotation, revocation, backup/recovery authority, cloning and loss-of-key behaviour. | Open — identity specification remains draft |
| Malicious-host confidentiality | Explicitly decide whether the host administrator/hypervisor is trusted with plaintext guest memory, or require a supported confidential-computing/attestation design before claiming host confidentiality. Disk encryption alone is insufficient. | Open — conventional host trust assumption only |
| Supply-chain trust roots | Pin/verify build-container digest and package source snapshot; define signing identities, runner trust, dependency provenance, artifact verification and compromise response. | Open — hermeticity debt TD-010 remains |
| Threat register disposition | For every high/critical case, record accept/mitigate/defer, accountable owner, evidence, compensating controls and review date. | Open — no blanket acceptance |

A review is complete only when every high/critical residual has an explicit disposition and accountable owner, and the owner records approval of the threat model version. An unreviewed draft, passing host tests or a successful image build does not satisfy this requirement.
