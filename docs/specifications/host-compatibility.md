# Host compatibility specification

- Status: Draft for architecture review

## Purpose

A host is compatible only when it satisfies the machine's declared execution and state requirements. Compatibility is a preflight decision backed by a versioned profile, not a guess based on CPU family or successful process creation.

## Compatibility profile

A profile MUST identify:
- CPU architecture, endianness, required ISA extensions and ABI;
- page size, memory minimum and address-space requirements;
- guest kernel and userspace ABI requirements;
- virtual device models and required features;
- storage format, block size, durability and encryption capabilities;
- network model and required connectivity;
- runtime/hypervisor requirements and isolation properties;
- state-format versions and snapshot features;
- security requirements such as measured boot, key storage or attestation when required.

Each field is mandatory, optional or host-local. Substitutions are permitted only when semantics and conformance tests are defined.

## Outcomes

- Exact: all mandatory requirements are met.
- Compatible with reconstruction: execution is supported after declared host-bound resources are re-provisioned or derived state is rebuilt.
- Incompatible: a mandatory requirement is absent, unsupported or unverifiable.

Only Exact or explicitly approved Compatible with reconstruction may proceed. Incompatible MUST fail before source shutdown or authority transfer.

## Admission

The host presents an authenticated capability manifest. The control plane validates provenance, freshness, resource availability and policy, compares the profile field by field and records the decision. A host MUST NOT self-assert a capability requiring independent measurement or attestation. Unverified capability is unavailable.

Target resources are reserved or revalidated immediately before activation. If compatibility changes, activation aborts.

## Migration constraints

CPU and ABI compatibility alone are insufficient. Device state, storage semantics, encryption keys, kernel/userspace versions and state-format versions must also be checked. Live migration has additional constraints and is deferred.

## Failure modes

Stale/forged manifests, resource exhaustion, device mismatch, missing key provider, unsupported state format, CPU feature mismatch, expired attestation and un-reprovisionable host-bound resources all fail closed.

## Conformance

Test exact, reconstruction-compatible and incompatible profiles; stale manifests; missing capabilities; resource exhaustion between preflight and start; state-version mismatch; device re-binding; and rejection before source authority is relinquished.