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
| `docs/specifications/runtime/REDOX_QEMU_GOLDEN_PATH.md` | Operational definition and evidence requirements for the first golden path |
| `docs/specifications/runtime/REDOX_SFTP_CLIENT_SCHEME.md` | WS-10 architecture, credential handling, SSH authentication, path confinement and live guest acceptance contract |
| `docs/architecture/` | Architecture models and system boundaries |
| `docs/technical-debt/REGISTER.md` | Known gaps, risks and deferred work |
| `policies/` | Engineering, security, documentation and release policies |
| `flake.nix` | Optional development shell |
| `config/redox.env` | Pinned Redox build-system source and target configuration |
| `scripts/redox/` | Prepare, build, preflight and launch the Redox guest |
| `tests/redox/verify-sftp-guest.py` | Live Redox guest SFTP acceptance verifier |
| `scripts/ci/` | Fast shell checks and honest integration-harness reporting |
| `CONTRIBUTING.md` | Contribution and change workflow |

## Project status

**Status: Redox boots locally; WS-10 live SFTP acceptance remains pending.**

The latest consolidated guest run [#50341183777](https://github.com/zharia/orun/actions/runs/50341183777) passed package installation, deliberate host-key rejection, TCP reachability, SSH authentication, SFTP initialisation, scheme registration, directory listing, symlink confinement, dangling-link handling, host-file reading and guest write/read-back. It failed at remote rename with `EINVAL`; the verifier stopped there, so truncate, append, unlink and directory create/remove remain unverified.

The root cause is the kernel embedded in the cached Redox image, not the adapter or SFTP transport. The image was built with kernel revision `260f55f076d2fe62c03ec30c1378ca7546336c73`, whose `StdFsCallKind` does not define `Frenameat = 15` or `Flinkat = 16`. The kernel's `UserScheme::translate_std_fs_call` rejects the unknown kind before forwarding the request to the userspace scheme; this matches the absence of any rename-handler or SFTP rename trace. The pinned `redox-scheme 0.12.0` parser already decodes `Frenameat` and dispatches to `SchemeSync::frenameat`. The prior adapter-level `translate_std_fs_call` workaround was therefore misplaced and has been removed.

The kernel source pin is now updated to `24b4775f12f23b2fe3b86c31085fa1cc8edec52a`, which defines both standard-call kinds. The Redox image build is bounded to 30 minutes, and its cache fingerprint now includes the local Redox patches and build scripts so the changed kernel recipe is rebuilt without an indiscriminate cold build. The bounded image rebuild is now running as [#50344650215](https://github.com/zharia/orun/actions/runs/50344650215). It restored the compatible Redox source/build cache and the cached base container before entering the image build. The workflow timeout is 30 minutes; the build evidence records the exact kernel source revision, and the guest workflow now refuses any base image whose recorded kernel revision does not match the required pin. Only after that image is available will one consolidated guest acceptance exercise rename, truncate, append, unlink, mkdir and rmdir together. No further guest run is being launched against the old kernel image.

Adapter/host acceptance [#50344564451](https://github.com/zharia/orun/actions/runs/50344564451), Integration Testing [#50344564462](https://github.com/zharia/orun/actions/runs/50344564462), Basic Testing [#50345225642](https://github.com/zharia/orun/actions/runs/50345225642), and Integration Testing [#50345225462](https://github.com/zharia/orun/actions/runs/50345225462) all passed. Engineering Acceptance [#50344191545](https://github.com/zharia/orun/actions/runs/50344191545) also passed. The bounded image rebuild [#50344650215](https://github.com/zharia/orun/actions/runs/50344650215) is still running with the restored compatible cache. Earlier host-side fixes remain in place: creation-mode propagation; dangling-symlink metadata without weakening root confinement; SFTP v3 no-replace rename; OpenSSH `posix-rename@openssh.com` replacement; bounded nonblocking partial I/O; and explicit expected statuses for verifier negative cases.

## Getting started

See [development environment](docs/DEVELOPMENT.md) for the pinned Redox preparation, build, preflight and QEMU launch commands. Nix is optional; the Redox build path requires host-managed rootless Podman, FUSE and QEMU.

## How work is organised

Work is grouped by [workstream](docs/WORKSTREAMS.md), delivered against [milestones](docs/plan/MILESTONES.md), and planned in short [sprints](docs/plan/SPRINTS.md). A milestone is complete only when its stated evidence and acceptance criteria are met. Sprint completion does not imply milestone completion.

Technical and architectural decisions belong in version-controlled documentation. Significant changes should update the relevant specification, ontology, roadmap and debt register where applicable.

## Contributing

Read [CONTRIBUTING.md](CONTRIBUTING.md) and the policies in [policies/](policies/). Contributions should be small enough to review, reproducible, tested at the appropriate level and explicit about limitations.

## Licence

The project licence has not yet been selected. No licence is implied by the presence of this repository. See [the project scope](docs/PROJECT_SCOPE.md#licensing-and-governance) for the decision to be made before external code contributions are accepted.
