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
| `docs/specifications/storage/REDOX_SFTP_CLIENT_SCHEME.md` | WS-10 architecture, credential handling, SSH authentication, path confinement and live guest acceptance contract |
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

**Status: Redox local boot is established; automated persistence and WS-10 live SFTP acceptance remain open.**

The latest full guest SFTP attempt [#50341183777](https://github.com/zharia/orun/actions/runs/50341183777) reached the live SFTP scheme and passed package installation, deliberate host-key rejection, TCP reachability, SSH authentication, SFTP initialisation, scheme registration, directory listing, symlink confinement, dangling-link handling, host-file reading and guest write/read-back. It failed at remote rename with `EINVAL`. The verifier was subsequently improved to continue through the complete filesystem matrix and preserve per-operation evidence, so a single failure will no longer hide the status of truncate, append, unlink, mkdir or rmdir.

**Root cause identified:** the guest image used kernel revision `260f55f076d2fe62c03ec30c1378ca7546336c73`, which predates `StdFsCallKind::Frenameat = 15` and `Flinkat = 16`. The kernel rejected the standard filesystem call before forwarding it to the userspace scheme. The adapter-level workaround was removed; the pinned kernel source is now `24b4775f12f23b2fe3b86c31085fa1cc8edec52a`.

The first corrected image build [#50344650215](https://github.com/zharia/orun/actions/runs/50344650215) reached its original 30-minute limit before producing a disk image. The Redox base container export succeeded, but the source/build cache save failed because the live sccache directory changed while the cache archive was being created. Follow-up build [#50349038770](https://github.com/zharia/orun/actions/runs/50349038770) consequently found no compatible cache and is rebuilding the container/toolchain from a cold start under the corrected 210-minute timeout. The workflow now excludes the mutable sccache directory from future cache snapshots so a timed-out build cannot invalidate the resumable cache. The prior guest workflow selected the older successful image because it matched the Redox source configuration, but its historical build evidence had no kernel-revision provenance; the checksum passed and the subsequent ABI check correctly rejected it. The guest resolver now inspects build evidence before selecting an image and skips legacy artifacts unless their recorded kernel revision matches the pinned kernel. A successful main-branch image build automatically triggers one consolidated guest acceptance run; ordinary code pushes do not boot QEMU. The image build script records that revision in `run.env`; the build workflow's cache fingerprint recorder has also been aligned with the full build-input fingerprint.

The next acceptance is one consolidated run against the newly built, provenance-verified image. It must establish package installation and authentication, confinement, host/guest file interoperability, absolute and relative rename, truncate, append ordering, unlink, mkdir and rmdir. The separate Redox boot verifier must also demonstrate bootloader selection, userspace command execution and restart persistence. **Neither gate is claimed complete until its machine-readable evidence is green.**


## Current execution update — 2026-12-19

The extended image build [#50349038770](https://github.com/zharia/orun/actions/runs/50349038770) completed its 210-minute job without producing an image. This was a real source-build failure, not a timeout: the upstream `installer-gui` Cargo manifest is nested under the separately built `installer` package. The existing host-tools patch makes the parent installer an explicit Cargo workspace root, while the GUI package is deliberately excluded from that parent package. Cargo consequently refused to build `gui/Cargo.toml` because it detected the parent workspace but the GUI package was not a member. The ordinary installer package itself compiled successfully.

The correction extends `0003-fstools-cargo-workspace-boundary.patch` to give `installer/source/gui/Cargo.toml` its own explicit `[workspace]` boundary, matching the existing treatment of the installer and RedoxFS packages. Patch validation and Basic CI now guard this exact path. The build workflow's cache invalidation has also been narrowed: a change to Ọ̀run's Redox target configuration discards compiled outputs, while local recipe/kernel patches retain the large compatible build tree and rely on Cookbook's dependency fingerprints to rebuild affected packages. This preserves the reusable cache produced by #50349038770 instead of needlessly repeating the multi-hour toolchain build.

The run successfully exported the OCI base container and saved its run-scoped cache (the cache archive completed at 100%; the earlier sccache archive failure belongs to #50344650215, not this run). It uploaded build diagnostics but no disk-image artifact. Both automatic post-build workflows were therefore correctly skipped because the build conclusion was failure; no QEMU boot or guest SFTP acceptance occurred. The next image build must pass before either acceptance gate can execute.



The host-tools workspace correction is cache-aware: `prepare.sh` hashes the patch and invalidates only the cached `build/fstools` Make target when the hash differs, preserving `build/fstools-target`, the compiler/toolchain and the rest of the Redox build. `build.sh` records the patch hash in `run.env` and writes the marker only after a successful image build. This prevents a restored cache from silently skipping the modified `fstools.mk` recipe.

## Getting started

See [development environment](docs/DEVELOPMENT.md) for the pinned Redox preparation, build, preflight and QEMU launch commands. Nix is optional; the Redox build path requires host-managed rootless Podman, FUSE and QEMU.

## How work is organised

Work is grouped by [workstream](docs/WORKSTREAMS.md), delivered against [milestones](docs/plan/MILESTONES.md), and planned in short [sprints](docs/plan/SPRINTS.md). A milestone is complete only when its stated evidence and acceptance criteria are met. Sprint completion does not imply milestone completion.

Technical and architectural decisions belong in version-controlled documentation. Significant changes should update the relevant specification, ontology, roadmap and debt register where applicable.

## Contributing

Read [CONTRIBUTING.md](CONTRIBUTING.md) and the policies in [policies/](policies/). Contributions should be small enough to review, reproducible, tested at the appropriate level and explicit about limitations.

## Licence

The project licence has not yet been selected. No licence is implied by the presence of this repository. See [the project scope](docs/PROJECT_SCOPE.md#licensing-and-governance) for the decision to be made before external code contributions are accepted.


The independent boot verifier also exposed a stale-image selection defect: run [#50352677228](https://github.com/zharia/orun/actions/runs/50352677228) selected the historical image because its source configuration matched, then correctly rejected it because the build evidence did not contain the pinned kernel revision. It failed before QEMU and did not test the guest. The resolver now filters candidate builds by source configuration, exact kernel provenance, successful build status and unexpired image/evidence artifacts before downloading the disk image. Basic and Integration Testing include regression guards for this selection contract. M1 and WS-10 remain open until the current compatible image build and their respective guest acceptance runs pass.

### Guest acceptance cache hand-off — 2026-12-19

The WS-10 guest workflow now restores the Build Redox cache using the same broad `redox-build-${runner.os}-` prefix as the image builder. It no longer assumes that the Redox target configuration hash is the first cache-key component; the builder's key also fingerprints local patches and build scripts. On a restored cache, only a changed Redox target configuration invalidates compiled outputs. Application, recipe and kernel-patch changes are left to Cookbook's package fingerprints, preserving the expensive toolchain and base build for the post-image SFTP acceptance run.
