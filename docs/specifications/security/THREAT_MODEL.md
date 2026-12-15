# Initial threat-model register

- Status: Draft / incomplete
- Scope: conceptual risks for machine identity, host execution, persistence and migration
- This document is not a completed security analysis.

## Assets
Machine identity and authority; persistent machine data; runtime integrity; host credentials and keys; snapshots and transfer artifacts; control-plane credentials; seat and device access.

## Trust boundaries
Guest versus host; machine versus runtime; host versus peer; control plane versus data plane; principal versus machine identity; storage versus execution; attached seat versus machine.

## Initial adversary capabilities to analyse
Malicious or compromised host; unauthorised peer; network attacker; compromised principal credentials; replay of stale snapshots or transfer requests; malicious storage provider; local unprivileged process attempting privilege escalation; accidental operator error.

## Threats requiring explicit mitigations
Identity theft or cloning; replay and rollback; split-brain execution; unauthorised state disclosure or modification; malicious host substitution; transfer interruption and partial commit; key loss or compromise; device and seat privilege escalation; denial of service.

## Required next work
Define attacker capabilities and exclusions, trust assumptions, cryptographic and key-custody requirements, isolation boundaries, security invariants, recovery semantics and testable mitigations. Review this model before implementing remote transfer or decentralised placement.
