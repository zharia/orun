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

**Status: Redox boots locally with persistent guest state; WS-10 SFTP guest acceptance remains pending.** The operator has confirmed functioning Redox userspace and persistence across restart; automated clean-runner boot verification remains a separate gate.

WS-10 uses the native Redox scheme adapter and the blocking libssh2 transport. Guest run [#50317077183](https://github.com/zharia/orun/actions/runs/50317077183) proved package installation, host-key rejection, authentication, SFTP initialisation, scheme registration, directory listing, symlink confinement and remote reads. It failed at file creation because Redox/Ion includes POSIX creation-mode bits in the low twelve bits of `openat` flags; the adapter's accepted mask omitted those bits and returned `EOPNOTSUPP` before the backend was called. The diagnosis is confirmed by the daemon trace, not inferred from the transport.

The adapter and backend now propagate file and directory creation modes, regression tests cover those modes and unsupported flags, and the guest verifier captures post-failure diagnostics and detects explicit Ion pipeline/redirection errors without mistaking prompt redraws for command completion. The consolidated adapter/host acceptance [#50322294546](https://github.com/zharia/orun/actions/runs/50322294546) passed adapter tests, Cookbook patch validation, the complete OpenSSH backend contract, Redox cross-compilation and daemon configuration/secret tests. Basic Testing [#50322375959](https://github.com/zharia/orun/actions/runs/50322375959) and Integration Testing [#50322375870](https://github.com/zharia/orun/actions/runs/50322375870) also passed. The earlier rustfmt discrepancy and profile-root test-fixture mistake were corrected before this green batch. The guest workflow is gated behind manual dispatch or the single dated acceptance-sentinel push; ordinary code pushes do not trigger it, and the run is bounded to 30 minutes. The one consolidated guest run [#50323343521](https://github.com/zharia/orun/actions/runs/50323343521) restored the cache, built/published the package and passed the host OpenSSH contract, but the verifier falsely matched Ion's prompt redraw while typing the first preflight `ls` command. The daemon was never started and no SFTP operation was attempted. The verifier now waits for its explicit completion marker or Ion's pipeline/redirection error. The verifier correction passed Basic Testing [#50324743466](https://github.com/zharia/orun/actions/runs/50324743466) and Integration Testing [#50324743536](https://github.com/zharia/orun/actions/runs/50324743536). The consolidated guest acceptance [#50325386705](https://github.com/zharia/orun/actions/runs/50325386705) now passes image verification, package build/publication, installation, host-key rejection, authentication, scheme registration, remote listing/read, symlink confinement and guest write/read-back. It then exposes a real rename failure: Redox `mv` returns `EINVAL` (`Invalid input`) and the renamed file is absent. The cause is now traced to Redox relibc's `renameat2`: it passes `RENAME_NOREPLACE` (`0x01`) through to `frenameat`, while the scheme rejected every non-zero flag. The scheme now accepts that flag and retains the backend's no-overwrite guarantee; unknown flags remain rejected. Adapter tests cover ordinary and no-replace dirfd-relative rename, and the guest verifier checks every command's exit status. The host OpenSSH contract then exposed a separate dangling-symlink metadata defect: `metadata()` followed the symlink for its final `LSTAT`, turning a valid dangling link into `ENOENT`. It now validates the followed target for confinement but performs `LSTAT` on the canonical directory entry, preserving symlink metadata without permitting an escape. A further host run exposed the complementary POSIX replacement case: libssh2's ordinary `SSH_FXP_RENAME` flags are not transmitted to OpenSSH's SFTP v3 server, so `RenameFlags::OVERWRITE` cannot replace an existing destination. Replacement now uses OpenSSH's `posix-rename@openssh.com` extension over a dedicated SFTP channel; no-replace continues to use standard SFTP rename. The extension channel now drives libssh2's nonblocking EAGAIN state machine with bounded partial-read/write loops, rather than relying on blocking I/O (the Redox session remains nonblocking). Unit tests cover partial I/O across `WouldBlock`; the host contract checks both rename modes, dangling-link metadata and root confinement. The consolidated host batch is now green: adapter tests, OpenSSH replacement/no-replace contract, Redox cross-compilation and daemon configuration/secret tests passed in [#50330187133](https://github.com/zharia/orun/actions/runs/50330187133); Basic Testing [#50330206732](https://github.com/zharia/orun/actions/runs/50330206732), Integration Testing [#50330206474](https://github.com/zharia/orun/actions/runs/50330206474), and Engineering Acceptance [#50330115040](https://github.com/zharia/orun/actions/runs/50330115040) also passed. The final guest run [#50330690121](https://github.com/zharia/orun/actions/runs/50330690121) built the package and passed image verification, host OpenSSH and repository publication, but stopped before package installation: the new command-exit checker treated the verifier's intentional pre-install `ls` (which asserts that the daemon is absent from the base image) as an unexpected failure. The same verifier also contains intentional non-zero checks for outside-root and dangling symlink reads. `run_command` now accepts explicit expected exit statuses (2 for the pre-install missing-binary check; 1 for the two expected read failures) while keeping zero as the default for every other command. This was a verifier defect, not an SFTP runtime failure. The expected-status correction passed Basic Testing [#50331961482](https://github.com/zharia/orun/actions/runs/50331961482), Integration Testing [#50331762483](https://github.com/zharia/orun/actions/runs/50331762483), and Engineering Acceptance [#50331961441](https://github.com/zharia/orun/actions/runs/50331961441); the adapter/host protocol batch [#50330187133](https://github.com/zharia/orun/actions/runs/50330187133) remains green. The TCP-only probe correction is accepted. Consolidated guest run [#50333754759](https://github.com/zharia/orun/actions/runs/50333754759) then passed package installation, wrong-host-key rejection, TCP establishment, SFTP authentication and subsystem setup, scheme registration, directory listing, symlink confinement, dangling-link handling, host-file read, guest write and read-back. It failed at the first remote rename: `mv` returned `EINVAL` (`Invalid input`). The daemon log shows the parent directory opened successfully but contains no `frenameat`/`RENAME request` trace, so the failure occurs before the scheme's rename handler or during standard-filesystem-call decoding. Host OpenSSH rename tests and adapter rename unit tests pass. Raw SQE diagnostics are now enabled under `ORUN_SFTP_DEBUG` to identify the exact kernel-to-scheme request representation. WS-10 remains unaccepted; the remaining guest contract includes rename, truncate, append, unlink and directory create/remove.

## Getting started

See [development environment](docs/DEVELOPMENT.md) for the pinned Redox preparation, build, preflight and QEMU launch commands. Nix is optional; the Redox build path requires host-managed rootless Podman, FUSE and QEMU.

## How work is organised

Work is grouped by [workstream](docs/WORKSTREAMS.md), delivered against [milestones](docs/plan/MILESTONES.md), and planned in short [sprints](docs/plan/SPRINTS.md). A milestone is complete only when its stated evidence and acceptance criteria are met. Sprint completion does not imply milestone completion.

Technical and architectural decisions belong in version-controlled documentation. Significant changes should update the relevant specification, ontology, roadmap and debt register where applicable.

## Contributing

Read [CONTRIBUTING.md](CONTRIBUTING.md) and the policies in [policies/](policies/). Contributions should be small enough to review, reproducible, tested at the appropriate level and explicit about limitations.

## Licence

The project licence has not yet been selected. No licence is implied by the presence of this repository. See [the project scope](docs/PROJECT_SCOPE.md#licensing-and-governance) for the decision to be made before external code contributions are accepted.

The next guest attempt reached real file creation, write and read-back, then exposed a rename ABI gap: Redox relibc passes `RENAME_NOREPLACE` to `frenameat`, which the adapter previously rejected. The scheme now supports that flag and ordinary POSIX overwrite semantics; directory-relative rename and collision behaviour have new regression coverage. This correction is awaiting the complete host CI batch before another guest run.