# Milestones

Milestones are capability gates. Dates are omitted until dependencies and uncertainty are understood. Status is current as of 2026-12-19; detailed run evidence is maintained in [Execution status](../EXECUTION_STATUS.md).

| ID | Milestone | Workstreams | Current state | Completion gate |
|---|---|---|---|---|
| M0 | Project definition | WS-09, WS-07 | **Open — owner/security approval** | Scope, governance, ontology, threat model and architecture baseline approved |
| M1 | Running Redox OS golden path | WS-01, WS-03, WS-08 | **Hosted CI accepted; local reproduction/provenance open** | Clean documented setup launches a usable Redox x86-64 guest under QEMU; userspace, filesystem write/read, restart persistence and provenance are evidenced |
| M2 | Machine identity and lifecycle | WS-02, WS-03, WS-07 | Planned | Stable identity and lifecycle survive runtime restart; invariants tested |
| M3 | Persistent state and recovery | WS-04, WS-07, WS-08 | Planned | Consistent snapshot/restore with integrity verification and interruption tests |
| M4 | Secure restart-based migration | WS-03, WS-04, WS-05, WS-07 | Planned | Machine moves to a second compatible host without identity or persistent-state loss; fencing and recovery demonstrated |
| M5 | Detachable seats | WS-06, WS-02 | Planned | Terminal and initial GUI seats attach/detach without redefining identity |
| M6 | Decentralised placement | WS-05, WS-07, WS-08 | Planned | Peer discovery and policy-controlled placement without mandatory central control |
| M7 | Live-migration research gate | WS-03, WS-04, WS-05, WS-07 | Planned | Feasibility report, supported envelope and explicit go/no-go decision |
| **M8** | **Incremental Ọ̀run branding for Redox** | **WS-01, WS-03, WS-08** | **L1/L2 assets and overlay implemented; L3 OrbUtils pin/patch/fingerprint implemented; isolated package-build workflow added; cold-cache cross-toolchain bootstrap identified; full execution transcript captured; six-hour first-seed budget set; package compilation and guest acceptance outstanding** | Pinned, layered and cacheable branding build produces a visually verified Redox guest; only changed layers rebuild; clean-build reproducibility and exact-key cache reuse are evidenced; existing boot, persistence, package-integrity, networking and WS-10 acceptance pass; host development environment remains untouched; prior accepted image is retained and rollback is tested |

## M8 specification

The complete scope, staged delivery plan, layer dependency graph, cache contract, security constraints, stability matrix and completion gates are defined in [M8 — Incremental Ọ̀run branding for Redox](M8_INCREMENTAL_REDOX_BRANDING.md). The platform-specific visual implementation is further constrained by [the Redox guest branding specification](../design/REDOX_GUEST_BRANDING.md) and the canonical [design identity](../design/IDENTITY.md).

The package-only compilation boundary and current validation state are recorded in [M8 execution addendum — isolated OrbUtils package build](M8_EXECUTION_ADDENDUM_2026-12-19.md). This is deliberately separate from the manual full-image build. The package workflow invokes the pinned Cookbook single-recipe target; it does not build or replace the accepted disk image.

M8 is deliberately incremental. A wallpaper change must not rebuild the compiler or base OS; a launcher patch must rebuild only its package and downstream image composition. Cache entries are verified performance artefacts, never trust roots. Branding builds are isolated from the host and cannot replace the accepted image until all operational and security gates pass.

## Governance

Each milestone requires scope, dependencies, acceptance criteria and evidence. Close it only when its gate is demonstrated. Split milestones that are too broad to validate. Link GitHub issues to milestones and workstreams. This file is the durable project index; do not infer implementation from a specification or draft.
