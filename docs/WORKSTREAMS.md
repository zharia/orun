# Workstreams

| ID | Workstream | Scope | Primary outputs |
|---|---|---|---|
| WS-01 | Foundations & reproducibility | Nix, toolchains, QEMU, Redox image provenance, build and run evidence | Reproducible development and a demonstrably running Redox OS golden path |
| WS-02 | Machine model & identity | Identity, ownership, lifecycle, ontology | Identity model, lifecycle API and invariants |
| WS-03 | Runtime & host integration | QEMU, host adapters, resource admission | Runtime manager and compatibility |
| WS-04 | State & persistence | State taxonomy, snapshots, storage, restore | Versioned state formats and recovery |
| WS-05 | Transfer & decentralisation | Trust, discovery, placement, migration | Secure restart-based migration |
| WS-06 | Seats & devices | Terminal/GUI attachment, input/output, devices | Detachable interaction and device contracts |
| WS-07 | Security & assurance | Threat models, authorisation, isolation, tests | Security specifications and assurance |
| WS-08 | Operations & observability | Logs, diagnostics, metrics, runbooks | Operator tooling |
| WS-09 | Documentation & governance | Specifications, ADRs, ontology, policies, licence | Maintained project knowledge |
| WS-10 | Redox SFTP integration | Native outbound SFTP filesystem scheme and inbound SFTP server; SSH/SFTP interoperability, authentication, confinement and lifecycle | Secure remote filesystem mounts and authenticated SFTP access from Redox OS |

## Coordination

Every issue should identify one primary workstream and milestone. Cross-stream dependencies must be explicit. Security and documentation are cross-cutting responsibilities. Status is evidence-based: proposed, active, blocked or complete. A scaffold is not a completed workstream.

WS-10 is tracked in [issue #5](https://github.com/zharia/orun/issues/5) and implemented on `workstream/ws-10-redox-sftp`. It depends on the pinned Redox scheme and networking APIs; SFTP remains optional and MUST NOT become a prerequisite for the Redox golden path. Its security work is coordinated with WS-07, operational evidence with WS-08, and specifications/ADRs with WS-09.
