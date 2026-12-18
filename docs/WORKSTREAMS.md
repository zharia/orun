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
| WS-10 | Redox SFTP client scheme | Mount remote SFTP filesystems locally through Redox's native scheme interface; SSH transport, authentication, host verification and mount lifecycle | Secure, usable local mounts of remote SFTP directories |

## Coordination

Every issue should identify one primary workstream and milestone. Cross-stream dependencies must be explicit. Security and documentation are cross-cutting responsibilities. Status is evidence-based: proposed, active, blocked or complete. A scaffold is not a completed workstream.

WS-10 is tracked in [issue #5](https://github.com/zharia/orun/issues/5) and integrated into `main` from `workstream/ws-10-redox-sftp`. Its architecture and acceptance contract are documented in [Redox SFTP client scheme](specifications/runtime/REDOX_SFTP_CLIENT_SCHEME.md). It is strictly an outbound SFTP client: Redox applications access remote filesystems through a locally mounted Redox scheme. It MUST NOT provide an SFTP server, accept inbound SFTP sessions, or expose any local filesystem to remote clients. SFTP remains optional and MUST NOT become a prerequisite for the Redox golden path. Its security work is coordinated with WS-07, operational evidence with WS-08, and specifications/ADRs with WS-09. The main-branch guest acceptance workflow builds and signs the daemon package repository, serves it to an unmodified Redox guest, installs the package, and exercises host-key pinning, password authentication, filesystem operations and path confinement. The workflow runs a real host-side OpenSSH protocol contract before guest boot, queues rather than cancels an active guest acceptance run, validates and saves fingerprinted Redox build caches, and preserves host/guest diagnostics. Guest acceptance is deliberately gated: ordinary code pushes do not run QEMU; the workflow can be dispatched manually or triggered by the single dated sentinel `tests/redox/acceptance-trigger-20261218` after implementation and host CI are complete. The change-aware engineering acceptance framework is documented in [Engineering acceptance](engineering/ACCEPTANCE.md). WS-10 remains incomplete until the updated workflow passes against the live Redox guest and its evidence bundle confirms every assertion.
