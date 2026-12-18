# Ọ̀run

> **The computer is no longer a place.**

Ọ̀run is an open project exploring a different conception of the computer: a persistent computational entity whose identity, state and capabilities are not bound to one physical machine.

A computer should be able to inhabit different compatible hosts, preserve its identity as it moves, and present different interfaces without becoming a different computer. The hardware is an execution substrate, not the definition of the machine.

Ọ̀run aims to make that proposition practical through a secure, decentralised and migratable virtual-computer platform, initially grounded in [Redox OS](https://www.redox-os.org/).

[Project scope](docs/PROJECT_SCOPE.md) · [Roadmap](docs/ROADMAP.md) · [Architecture](docs/architecture/README.md) · [Design identity](docs/design/IDENTITY.md) · [Website visual implementation](docs/design/WEBSITE.md) · [Decisions](docs/decisions/README.md) · [Contributing](CONTRIBUTING.md) · [Engineering acceptance](docs/engineering/ACCEPTANCE.md)

---

## What is Ọ̀run?

**Basic description:** Ọ̀run is a platform for creating, running, preserving and moving virtual computers independently of the physical hosts on which they execute.

**Full description:** Ọ̀run treats a computer as an enduring computational identity rather than a particular collection of hardware. It seeks to separate the logical machine—the identity, operating environment, persistent state, services and declared capabilities—from the host that temporarily supplies processor time, memory, storage and devices. A compatible host should be able to take over that machine, subject to explicit compatibility, security and state-transfer constraints.

The project is not simply another virtual-machine manager, cloud desktop or container runtime. Those technologies are useful implementation references and potential components, but Ọ̀run's central concern is the continuity and autonomy of the computer itself: what makes it the same computer when its physical embodiment changes?

The first golden path is a usable Redox OS instance running under QEMU on x86-64. Success means reaching functioning Redox userspace, accessing a console or terminal, executing guest commands and demonstrating basic filesystem operation. A build artefact, QEMU process or early boot message is not enough. Ọ̀run machine identity, persistent-state ownership, recovery and host migration are subsequent capabilities, each with its own acceptance gate.

## Run the latest Redox image locally

On CachyOS/Arch Linux x86-64, install `github-cli`, `jq`, `curl`, `unzip`, `qemu-desktop` and `edk2-ovmf`, authenticate with `gh auth login`, then run:

```sh
bash scripts/redox/boot-latest.sh --download-only
bash scripts/redox/boot-latest.sh
```

The launcher uses 2 GiB RAM, four virtual CPUs, UEFI, a graphical VGA display and E1000 networking through QEMU user-mode NAT. The guest disk is persistent; newer builds do not silently replace it. Use `--update-image` to archive the existing disk and explicitly install a newer image.

See [Local Redox QEMU node](docs/specifications/runtime/LOCAL_REDOX_QEMU_NODE.md) for installation, networking, persistence and operational details.

## Why the name Ọ̀run?

**Ọ̀run** is a Yoruba word commonly translated as *heaven* or *the spiritual/invisible realm*, with meanings and usage that are richer than a single English gloss. The name is chosen for its resonance with a realm of existence that is not reducible to the immediately visible or physical.

That association reflects the project's central proposition: a computer need not be identical with the physical place or hardware in which it happens to run. Its enduring identity can persist while its manifestation changes.

The spelling and diacritics are intentional. In technical identifiers, paths, package names and environments that cannot reliably represent the characters, use the ASCII form `orun`. Do not silently alter the canonical project name `Ọ̀run` in human-facing material. The name is an inspiration, not a claim to represent Yoruba culture or religious tradition; cultural and linguistic accuracy should be treated respectfully and verified with knowledgeable speakers.

## Why this matters: making the world better

Computing infrastructure is powerful, but much of it remains tied to expensive, geographically concentrated and provider-controlled hardware. When a host fails, a provider changes terms, a service is discontinued or a user loses access to a machine, the user's computational life can become difficult to recover or move.

Ọ̀run is intended to contribute to a more resilient and equitable computing landscape:

- **User sovereignty:** make it easier for people and organisations to retain control of their computational environments and data.
- **Portability and exit:** reduce dependence on a single hardware vendor, cloud provider, datacentre or geographic location.
- **Resilience:** make recovery and relocation of computing entities a first-class engineering concern rather than an improvised disaster-recovery exercise.
- **Longevity:** allow software environments and services to outlive individual machines and hardware generations, within explicit compatibility limits.
- **Accessibility:** create opportunities to use compatible, under-utilised or locally available compute rather than requiring every workload to remain attached to a premium centralised service.
- **Open infrastructure:** build on open standards and open-source components, document interfaces, and avoid unnecessary proprietary lock-in.
- **Privacy and autonomy:** support local-first operation and minimise the need to entrust every computation to a remote platform.

These are design goals, not claims that the project has already achieved them. Security, energy use, hardware compatibility, network availability and operational complexity can all constrain the benefits. The project must measure its actual effects and be candid about trade-offs.

## Guiding principles

1. **Identity outlives embodiment.** A host is not the machine's identity.
2. **State is explicit.** Define what is persistent, volatile, reproducible, transferable and host-bound.
3. **Security before convenience.** Migration and remote control must not become mechanisms for identity theft or unauthorised execution.
4. **Local operation remains meaningful.** Decentralisation must not merely rename dependence on a central control plane.
5. **Compatibility is declared, not presumed.** CPU, device, kernel, ABI and state-format constraints must be explicit.
6. **Prefer interoperable foundations.** Reuse established protocols and components where they meet the requirements.
7. **Prove capabilities incrementally.** Demonstrate boot, persistence, recovery and transfer before promising transparent mobility.
8. **Document decisions and their evidence.** Architecture should evolve through recorded reasoning, not accidental convention.

## Initial technical direction

- **Operating-system foundation:** [Redox OS](https://www.redox-os.org/).
- **Initial execution target:** QEMU, x86-64.
- **First golden path:** a functioning Redox OS x86-64 guest under QEMU, with usable console/terminal access and basic filesystem operation. SFTP is optional auxiliary tooling, not the golden path.
- **Redox build environment:** upstream rootless Podman workflow as the initial candidate, subject to validation and pinned inputs.
- **Development environment:** Nix flakes as an optional common tooling shell, not the Redox build substrate.
- **Architecture:** separate machine identity and lifecycle from host-specific execution resources; define explicit state and compatibility boundaries before implementing migration.
- **Future capabilities:** attachable GUI seats, additional architectures including RISC-V, restart-based transfer, and eventually live migration where correctness and security can be demonstrated.

This is an architectural direction, not a declaration that these capabilities are implemented. See [scope](docs/PROJECT_SCOPE.md), [architecture overview](docs/architecture/README.md) and [roadmap](docs/ROADMAP.md).

## Repository map

| Path | Purpose |
|---|---|
| `docs/PROJECT_SCOPE.md` | Vision, objectives, boundaries and success criteria |
| `docs/ROADMAP.md` | Phased delivery roadmap and exit criteria |
| `docs/ONTOLOGY.md` | Canonical vocabulary and conceptual relationships |
| `docs/WORKSTREAMS.md` | Parallel areas of responsibility |
| `docs/design/IDENTITY.md` | Comprehensive brand, visual language, materials, colour, geometry and interface design specification |
| `docs/plan/MILESTONES.md` | Milestone definitions and completion gates |
| `docs/plan/SPRINTS.md` | Sprint cadence, planning and review records |
| `docs/decisions/` | Architecture decision records |
| `docs/specifications/` | Technical specifications and protocols |
| `docs/specifications/runtime/REDOX_QEMU_GOLDEN_PATH.md` | Operational definition and evidence requirements for the first golden path |\n| `docs/specifications/runtime/REDOX_SFTP_CLIENT_SCHEME.md` | WS-10 architecture, credential handling, SSH authentication, path confinement and live guest acceptance contract |
| `docs/architecture/` | Architecture models and system boundaries |
| `docs/technical-debt/REGISTER.md` | Known gaps, risks and deferred work |
| `policies/` | Engineering, security, documentation and release policies |
| `flake.nix` | Optional development shell |
| `config/redox.env` | Pinned Redox build-system source and target configuration |
| `scripts/redox/` | Prepare, build, preflight and launch the Redox guest |\n| `tests/redox/verify-sftp-guest.py` | Live Redox guest SFTP acceptance verifier |
| `scripts/ci/` | Fast shell checks and honest integration-harness reporting |
| `CONTRIBUTING.md` | Contribution and change workflow |

## Project status

**Status: Redox boots locally with persistent guest state; SFTP client scheme under active integration.** The operator has confirmed functioning Redox userspace and that a file survives shutdown and restart on the persistent guest disk. The automated clean-runner boot verification remains a separate acceptance gate. WS-10 has a native scheme adapter and daemon using the blocking libssh2 transport. The complete host OpenSSH contract passes, and the Redox scheme adapter cross-compiles; the libssh2 daemon package build and live guest acceptance remain outstanding. The earlier guest-workflow harness defects (missing package-repository URL and root-owned diagnostic files) were corrected, and the cache-miss fallback now prepares the pinned Redox checkout. Run [#50272237547](https://github.com/zharia/orun/actions/runs/50272237547) then passed source preparation, native daemon/package compilation and signed repository publication, but failed the host OpenSSH directory round-trip: the client treated normal directory EOF as a transport failure because `LIBSSH2_ERROR_FILE` was incorrectly defined as `-31` rather than `-16`, the session error ssh2-rs returns when `File::readdir` reaches EOF. The constant and EOF match are now corrected; host integration, Redox cross-compilation and daemon configuration/secret tests have since passed in [run #50307885422](https://github.com/zharia/orun/actions/runs/50307885422). The unmodified Redox guest run [#50307885305](https://github.com/zharia/orun/actions/runs/50307885305) restored the pinned build cache, installed the native package, authenticated to the pinned OpenSSH host and read remote files, but failed on the first guest-to-host file write with `EOPNOTSUPP` (`Operation not supported on transport endpoint`). The host OpenSSH contract still passes; the defect is in the Redox guest filesystem write path or its SFTP operation mapping. The first diagnostic rerun [#50310776166](https://github.com/zharia/orun/actions/runs/50310776166) reproduced the same failure; its daemon log contained no libssh2 `File::write` error, so the failure appears to occur before that backend call. The latest code adds explicit scheme `openat`, successful-open and write-dispatch traces, with follow-up guest run [#50311040819](https://github.com/zharia/orun/actions/runs/50311040819) queued to identify the precise failing layer. WS-10 remains unaccepted. The guest acceptance job remains bounded to 30 minutes; the earlier cache failure was not a protocol failure. Roadmap items remain incomplete until supported by code, tests and recorded evidence.

## Getting started

See [development environment](docs/DEVELOPMENT.md) for the pinned Redox preparation, build, preflight and QEMU launch commands. Nix is optional; the Redox build path requires host-managed rootless Podman, FUSE and QEMU.

## How work is organised

Work is grouped by [workstream](docs/WORKSTREAMS.md), delivered against [milestones](docs/plan/MILESTONES.md), and planned in short [sprints](docs/plan/SPRINTS.md). A milestone is complete only when its stated evidence and acceptance criteria are met. Sprint completion does not imply milestone completion.

Technical and architectural decisions belong in version-controlled documentation. Significant changes should update the relevant specification, ontology, roadmap and debt register where applicable.

## Contributing

Read [CONTRIBUTING.md](CONTRIBUTING.md) and the policies in [policies/](policies/). Contributions should be small enough to review, reproducible, tested at the appropriate level and explicit about limitations.

## Licence

The project licence has not yet been selected. No licence is implied by the presence of this repository. See [the project scope](docs/PROJECT_SCOPE.md#licensing-and-governance) for the decision to be made before external code contributions are accepted.
