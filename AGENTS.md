# Agent operating instructions — Ọ̀run

This file is the repository-level operating contract for automated and human agents. It supplements, and does not silently replace, the normative policies and specifications linked below.

## 1. Read before changing

For any non-trivial task, first inspect the relevant source and tests, then consult the applicable canonical documents:

- [Project scope](docs/PROJECT_SCOPE.md) and [ontology](docs/ONTOLOGY.md)
- [Roadmap](docs/ROADMAP.md), [milestones](docs/plan/MILESTONES.md) and [workstreams](docs/WORKSTREAMS.md)
- [Execution status](docs/EXECUTION_STATUS.md) and [technical-debt register](docs/technical-debt/REGISTER.md)
- [Architecture decisions](docs/decisions/README.md) and relevant specifications under `docs/specifications/`
- [Contributing](CONTRIBUTING.md) and the policies under `policies/`
- [Engineering acceptance](docs/engineering/ACCEPTANCE.md) when changing code, tests or CI

When instructions conflict, follow this order: explicit task/owner direction; security and image-reuse policies; accepted ADRs and normative specifications; engineering/contribution policies; roadmap and status notes. Do not infer approval from a draft or an implementation.

## 2. Engineering and change SOP

1. **Establish the working state.** Check the current branch, working tree, latest commit, relevant open issue and current CI runs before editing. Do not overwrite unrelated work.
2. **Work to the golden path.** Implement the smallest complete, useful capability first. Avoid speculative abstractions, unrelated refactors and infrastructure work that does not unblock the requested product capability.
3. **Preserve architectural boundaries.** Keep logical machine identity separate from host identity and runtime; distinguish authoritative, persistent, volatile, derived, secret and host-bound state; keep seats independent of machine identity. Make ownership, trust boundaries, failure behaviour, rollback and recovery explicit.
4. **Use established security primitives.** Do not invent cryptography or weaken host verification, confinement, authentication, integrity checks or fail-closed behaviour to make a test pass. Never commit credentials, private keys, tokens, secret-bearing images or real personal data.
5. **Test at the layer that owns the behaviour.** Run the focused tests first, then the relevant Basic, Integration, Engineering, host-protocol or guest acceptance gates. A host test, cross-compile, package build, mock or specification is not proof of live guest behaviour. A blocked check is not a pass.
6. **Read the evidence, not merely the badge.** Inspect the relevant CI job logs and artifacts. Classify infrastructure, cache, toolchain, package, protocol, filesystem, harness and code failures separately; establish root cause before changing code. Record exact run IDs, revisions and outcomes. Superseded/cancelled runs are not failures unless their logs establish a defect.
7. **Keep documentation in step with behaviour.** Update the relevant specification, ADR, ontology, README, roadmap, milestone/workstream record and debt register when the change materially affects them. Distinguish implemented, tested, accepted, planned, blocked and owner-decision states.
8. **Close only on evidence.** A task or milestone is complete only when its stated exit criteria pass and the evidence is recorded. Do not turn an intention, draft, successful build or partial test into an acceptance claim.
9. **Report economically.** Do the work rather than narrating every operation. Report the result, changed paths/commit, material tests and remaining blockers. Do not bury unresolved failures in a generic “CI green” statement.

### Branching and promotion

- Follow [CONTRIBUTING.md](CONTRIBUTING.md) and [the branching policy](policies/BRANCHING.md): substantive workstream implementation belongs on a dedicated `workstream/<id>-<description>` branch; promote only a coherent, validated milestone directly to `main`.
- Do not create pull requests. If repository protection prevents the prescribed direct promotion, stop and report the constraint; do not force-push or create a PR.
- Do not create extra branches for trivial documentation/administrative edits. For such narrow changes, use the current operator-directed workflow and keep the change isolated.
- Do not merge unfinished work or silently discard/rewrite another contributor's changes.

## WS-10 guest syscall-dispatch investigation

- Treat a successful host adapter test and Redox cross-compile as compile/API evidence only; they do not prove that the live Redox syscall path invokes a given `SchemeSync` callback.
- For every guest filesystem operation under acceptance, correlate the guest syscall result with daemon callback-entry diagnostics and the resulting SFTP protocol request. If the syscall returns an error and no callback-entry diagnostic exists, investigate the pinned kernel/relibc/redox-scheme dispatch path and the installed package source revision before changing transport/backend code.
- Preserve callback-entry diagnostics at the earliest adapter boundary. A test that only observes an errno cannot establish which layer generated it.
- When a guest failure identifies a defect class (flags, descriptor kinds, path resolution, errno translation or syscall dispatch), audit the complete shared translation boundary and every caller before changing code. Do not stop after repairing the first observed syscall. Enumerate sibling operations and valid flag/descriptor forms, repair the common abstraction, and add positive and negative regression coverage for each affected operation. Run host/Redox adapter acceptance and the complete guest matrix only after the class-level repair is assembled.
- The WS-10 guest run [#50520925226](https://github.com/zharia/orun/actions/runs/50520925226) is the reference failure: 25 filesystem checks passed and six failed (rename EINVAL, mkdir EINVAL, dependent rmdir ENOENT); the expected rename/mkdir callback diagnostics were absent. See [execution status](docs/EXECUTION_STATUS.md) and [issue #5](https://github.com/zharia/orun/issues/5).

## WS-10 guest syscall-dispatch investigation

- Redox `mkdir` is represented by an `openat` request with `O_CREAT | O_EXCL | O_DIRECTORY`, mode bits, and no `O_ACCMODE` bits. Do not reject this valid directory-create request as an invalid file access mode. Validate access mode only for ordinary file opens and directory opens that actually request a descriptor.
- The reference guest flags were `0x1b0001ed`: `O_CREAT | O_EXCL | O_DIRECTORY | O_CLOEXEC`, mode `0755`, access mode zero. The prior adapter rejected it before MKDIR; the fix and a focused adapter regression test are in WS-10.
- Redox `mv`/relibc `renameat2` opens parent directories with `O_DIRECTORY | O_CLOEXEC` and no `O_ACCMODE` bits. Guest [#50525315814](https://github.com/zharia/orun/actions/runs/50525315814) proved the zero-access-mode correction: absolute rename reached `Frenameat`, issued SFTP RENAME and passed readback. Preserve the rule that zero access bits mean read-only for existing directories; retain write-mode rejection.
- The same guest trace exposed a second adapter assumption: relative filesystem operations use Redox relibc's CWD capability, an `O_STAT`/O_PATH-like directory descriptor. The adapter created an `OpenStatRecord` for this request, but shared `resolve_at` accepted only `OpenDirectoryRecord`. Relative lookup therefore failed before `Frenameat`. Accept stat-only handles only when captured metadata identifies a directory; reject file and non-directory stat handles with ENOTDIR. This shared resolver serves `openat`, `unlinkat` and `frenameat`, so validate the whole family.
- The next guest run [#50526431850](https://github.com/zharia/orun/actions/runs/50526431850) confirmed the stat-dirfd correction: relative source lookup succeeded, but `mv` returned EINVAL before the parent-directory OPEN/Frenameat callback. Redox relibc opens the rename parent as `.` relative to its CWD capability. Normalize harmless `.` components in `RemotePath` and `SchemePath`; continue rejecting `..` to preserve confinement. Test the actual sequence `openat(cwd_stat, ".", O_DIRECTORY | O_CLOEXEC)` followed by `frenameat` on the resulting parent handles. Preserve callback-entry diagnostics for `openat`/`unlinkat` before path resolution.
- Production adapter correction commit: `2993cc458309889390ea7ac44afa495bc02adb02`; stat-dirfd regression commit: `bc806f5721e18179a4daf51d1f761af69ba99861`; dot-normalization core/adapter commits: `f14003d35b22ea3c8777c5aa0c4be0d1635af3b9` and `8f169ed6707428e2137039fe2f4200840305c63c`. Tests cover relative `openat`, `unlinkat` and `frenameat` through `O_STAT | O_DIRECTORY | O_CLOEXEC`, `openat(cwd, ".", O_DIRECTORY | O_CLOEXEC)`, the subsequent relative `frenameat`, rejection of a stat-only regular file as dirfd, and `..` traversal. The Cookbook package source pin tracks the latest crate-source commit, currently `8f169ed6707428e2137039fe2f4200840305c63c`.
- Do not change SFTP rename/backend semantics unless the callback is reached and the backend reports a rename failure. The earlier parser/MULTIPLE_IDS hypothesis remains unsupported.
- Guest [#50527179252](https://github.com/zharia/orun/actions/runs/50527179252) passed the complete 22-check matrix, including absolute and relative rename/readback. Evidence bundle: `ws10-redox-sftp-guest-evidence-50527179252`. Host OpenSSH protocol integration passed (1/1 stage; three Rust integration tests). Image SHA-256 remains `701dfc4e53060287d5362902577bb581e6349c2ba3c5d9dad54e40ee741da374`, kernel revision `24b4775f12f23b2fe3b86c31085fa1cc8edec52a`.
- The guest TCP preflight accepts curl receive statuses 1 or 56 only, and still requires the explicit `Connected`/`Established connection` marker. Reuse the checksum-verified image; no OS rebuild.

## 3. Redox image and cache SOP — mandatory

**Never build or rebuild the Redox OS image merely because code, package recipes, tests, CI, documentation or the cache changed.**

- The canonical reusable baseline is Build Redox run [#50477156823](https://github.com/zharia/orun/actions/runs/50477156823), SHA-256 `701dfc4e53060287d5362902577bb581e6349c2ba3c5d9dad54e40ee741da374`.
- Independent QEMU userspace and restart-persistence acceptance passed in [#50483152360](https://github.com/zharia/orun/actions/runs/50483152360).
- All boot and WS-10 guest acceptance jobs must resolve, checksum-verify and reuse a compatible published image. If none is available or provenance/ABI checks fail, fail closed; do not build an image as fallback.
- A new image requires an explicit task that changes the OS image inputs and a manual **Build Redox** dispatch with a specific, non-empty reason. The build script independently enforces `ORUN_BUILD_REASON`.
- Guest workflows may compile Ọ̀run's package and recursive dependencies against the pinned Redox toolchain/cache. They must not invoke `scripts/redox/build.sh`, `make all` or any full OS-image build.
- Cache keys are not integrity evidence. Keep restore/save path manifests identical within a cache namespace; preserve the container `/root` toolchain home; exclude mutable sccache, pinned recipe source archives/checkouts and the separately published disk image as specified by [the reuse policy](docs/specifications/runtime/REDOX_IMAGE_REUSE_POLICY.md). Claim a cache hit or archive size only when completed logs prove it.

- **Package signing keys are secrets.** Redox Cookbook's `build/id_ed25519.toml` is a private `pkgar` signing key. Never cache it, upload it as an artifact or print it. New broad caches must exclude it and its public-key companion; guest compact caches must omit both. The one-time legacy guest-cache migration deletes both immediately after restore and purges the old broad cache namespaces. The dedicated [migration/purge workflow](.github/workflows/purge-legacy-redox-caches.yml) also runs after WS-10 guest completion. Treat historical cached copies as potentially exposed; see [security issue #8](https://github.com/zharia/orun/issues/8). Rotation of the public trust root embedded in the accepted image is an owner/security decision and requires explicit image-change approval. Do not rebuild the OS image without that approval.

- **WS-10 guest cache:** use `scripts/redox/sftp-cache-paths.txt` through `scripts/redox/emit-sftp-cache-paths.sh`; restore and save MUST consume the same emitted path list. It deliberately retains the Redox Git metadata/configuration, provenance markers, container `/root` toolchain, installed `prefix`, host build tools and only the SFTP dependency target trees. Do not broaden it to the desktop package tree, OCI image, final disk image, mutable sccache or package-signing keys.
- The WS-10 workflow's broad-cache restore is migration-only. Save only the compact SFTP cache, and save it whenever the source/cache fingerprint is available—even if package compilation or later guest acceptance fails—so completed toolchain work remains resumable. The compact manifest excludes signing keys, package repositories, the OCI image and final disk image. If a legacy broad cache is restored without its OCI image, remove the stale `build/container.tag` before invoking Make so the container is rebuilt. Preserve `.config` and the root Cookbook `target` tree: the former is required by cache validation, and the latter backs the cached `build/fstools.tag`. After a legacy cache is successfully validated, migrated and purged, the migration workflow dispatches one fresh guest acceptance against current `main`; it does not dispatch when no legacy cache was migrated, preventing a completion-trigger loop.

## 4. WS-10 product and security contract

WS-10 is an **outbound SFTP client scheme for Redox**: Redox applications access a remote SFTP filesystem through a locally mounted Redox scheme.

- It is not an SFTP server. It must not accept inbound SFTP sessions or expose a local filesystem to remote clients.
- Keep the existing synchronous `RemoteFileSystem` contract and the production blocking libssh2 client via Rust `ssh2` bindings. Do not introduce Tokio or an async SSH runtime without an approved architecture change.
- Use the Redox Cookbook's packaged libssh2/OpenSSL dependencies; do not silently vendor or compile private fallback copies.
- Preserve exact host-key pinning, password/secret-file protections, root confinement, symlink safety, correct POSIX mutation semantics and bounded failure behaviour.
- SFTP is optional auxiliary tooling. It must never become a prerequisite for the Redox/QEMU golden path.
- The host OpenSSH contract and adapter tests are necessary but do not replace live acceptance in an unmodified Redox guest. See [the SFTP specification](docs/specifications/storage/REDOX_SFTP_CLIENT_SCHEME.md) and [acceptance guide](docs/engineering/ACCEPTANCE.md).
- **Redox pkgutils semantics are not POSIX package-manager semantics.** Before using package operations in guest automation, inspect the exact pinned pkgutils source. `pkg remove` resolves reverse dependencies and may plan a broad dependent-package cascade; never use it to simulate a clean install when the target is part of the image's dependency graph. For an image-provided package, validate repository delivery with a targeted `pkg --yes update <package>` and verify the resulting installed state/content (for example, a pre/post executable digest), not merely the CLI exit status: the pinned pkg CLI can print an error and still return zero.

## 5. Current milestone and open-work register

This is a concise agent-facing snapshot, not a replacement for the timestamped [execution status](docs/EXECUTION_STATUS.md), [roadmap](docs/ROADMAP.md) or [debt register](docs/technical-debt/REGISTER.md). Reconcile those records and live CI before acting on this snapshot.

### Accepted

- **M1 — Redox/QEMU golden path:** accepted against the published image. QEMU userspace, ordinary guest operation, filesystem write/read and restart persistence have independent CI evidence.
- **Website:** browser QA, screenshot inspection and Pages deployment passed in [#50420799641](https://github.com/zharia/orun/actions/runs/50420799641).
- **WS-10 host-side acceptance:** host adapter/libssh2 acceptance passed in [#50485393006](https://github.com/zharia/orun/actions/runs/50485393006), [#50499771925](https://github.com/zharia/orun/actions/runs/50499771925) and [#50500625576](https://github.com/zharia/orun/actions/runs/50500625576).

### Immediate active milestone

- **WS-10 live Redox guest acceptance — PASSED.** Issue [#5](https://github.com/zharia/orun/issues/5); all 22 guest checks passed in [#50527179252](https://github.com/zharia/orun/actions/runs/50527179252), including signed package/BLAKE3 verification, wrong-host-key rejection, authentication, confinement and both rename modes with readbacks. Basic Testing [#50528342649](https://github.com/zharia/orun/actions/runs/50528342649) passed on the refreshed source pin; final host acceptance [#50528342641](https://github.com/zharia/orun/actions/runs/50528342641) passed. Post-promotion Engineering acceptance [#50528621069](https://github.com/zharia/orun/actions/runs/50528621069) found rustfmt drift in the libssh2 transport and OpenSSH tests; corrected both files, refreshed the package pin, then passed Basic [#50528760826](https://github.com/zharia/orun/actions/runs/50528760826) and host acceptance [#50528760786](https://github.com/zharia/orun/actions/runs/50528760786). The verifier must never remove the image-provided `orun-sftp-daemon`: pinned pkgutils resolves reverse dependencies and may plan a desktop-wide cascade. It now temporarily disables the image's Cloudflare-protected default repository, tests the locally served signed WS-10 repository, and uses pkgutils' cURL backend to update only `orun-sftp-daemon` in the existing guest package database. It verifies the installed package BLAKE3 against signed repository metadata, confirms package registration and the binary, then restores the default repository before host-key and filesystem acceptance. This remains a disposable guest test; never rebuild the OS image.
- **Historical verifier investigation (superseded):** [#50513377799](https://github.com/zharia/orun/actions/runs/50513377799) exposed package archive retrieval and serial-console parsing defects. These were subsequently corrected; the final live guest matrix passed in [#50527179252](https://github.com/zharia/orun/actions/runs/50527179252). Ureq fetched repository metadata but archive retrieval failed with `failed to lookup address information`; pinned pkg-cli returned zero despite aborting. A subsequent disposable-sysroot approach was rejected after inspection of pinned pkgutils established that guest `pkg` operates on the guest root regardless of shell cwd. The current hermetic approach disables the Cloudflare-protected `50_redox` repository for the test, updates only the SFTP daemon from the local signed repository with `pkg --curl --yes update orun-sftp-daemon`, verifies the installed package BLAKE3 against signed metadata, and restores the default repository. Guest run [#50518735015](https://github.com/zharia/orun/actions/runs/50518735015) reused the checksum-verified accepted image, built/published the package and passed host OpenSSH acceptance. It failed only when the verifier parsed signed TOML from a serial console: ANSI/prompt redraw control sequences broke a line-anchored BLAKE3 regex although the expected hash was present. The parser now strips ANSI CSI/OSC sequences and matches the TOML field independently of terminal line boundaries. Basic Testing [#50518735014](https://github.com/zharia/orun/actions/runs/50518735014) predates this parser correction; latest Basic and guest reruns must pass before advancing WS-10. Basic Testing [#50519496584](https://github.com/zharia/orun/actions/runs/50519496584) passed with a regression fixture for ANSI-wrapped TOML metadata. Corrected guest acceptance [#50519550293](https://github.com/zharia/orun/actions/runs/50519550293) and matching Basic [#50519550265](https://github.com/zharia/orun/actions/runs/50519550265) passed. The guest job is restoring its compact build cache before live acceptance. Do not advance WS-10 until live package-state/hash verification, host-key rejection, scheme registration and filesystem matrix pass. The accepted OS image has not been rebuilt.
- **TD-012 — compact SFTP guest cache:** migration [#50509069762](https://github.com/zharia/orun/actions/runs/50509069762) restored the old broad cache, removed both signing-key files, validated and saved the compact cache, purged one legacy cache entry, then queued the current guest run. The guest run successfully restored that compact cache by its migration restore key. Exact-key cache-hit proof is still open; do not confuse a restore-key match with an exact cache hit.
- **TD-013 — signing-key cache mitigation:** the legacy cache migration and purge succeeded; one legacy broad cache was deleted. The private/public signing-key paths were absent before compact save. Historical copies remain potentially exposed; owner/security disposition on trust-root rotation remains open. Production key bootstrap remains an explicit security task.
- **Latest relevant checks before the verifier correction:** Basic [#50504269475](https://github.com/zharia/orun/actions/runs/50504269475), Integration [#50504045365](https://github.com/zharia/orun/actions/runs/50504045365), and Engineering Acceptance [#50503970849](https://github.com/zharia/orun/actions/runs/50503970849) passed. New checks must validate the latest verifier and static assertions before guest rerun.

### Open cross-cutting work

- **M0 — Project definition (owner/security decisions):** explicitly approve or reject the proposed licence/contribution model (ADR-0005 recommends Apache-2.0 and DCO); review the threat model and explicitly accept, reject or assign residual security risks. Agents must not make these decisions or imply approval.
- **TD-010 — build provenance (partially mitigated):** existing image checksum and core source/kernel/toolchain provenance are verified, but its artifact lacks the package/container manifest and capture-status files. The collector and synthetic nested-checkout fixture are corrected; real-container output, provider-managed runner identity and complete transitive Cookbook SBOM remain open. Do not rebuild the existing image solely to regenerate metadata.
- **M1 residual reproducibility:** independently reproduce the documented procedure from a clean, supported local host environment. Hosted CI acceptance is complete; this separate host reproduction is not.
- **TD-002 / M2 — machine identity and lifecycle:** review/decide authority, key custody, rotation, revocation, recovery, clone/delegation semantics; specify and implement machine identity, ownership and lifecycle separately from host identity; prove lifecycle restart continuity.
- **TD-003 / M3 — persistence and recovery:** review state ownership/taxonomy; implement consistent durable snapshots, integrity/version checks and interrupted-write/partial-restore recovery.
- **TD-004 / M4 — secure restart-based migration:** approve compatibility/admission and host trust model; implement transfer to a second compatible host with identity continuity, fencing and split-brain prevention; fault-inject stale, malicious and interrupted transfers.
- **TD-007 / M4 — migration transaction:** choose the authority store/CAS primitive; implement monotonic epochs, durable transaction journal and recovery/conformance tests.
- **M5 — detachable seats:** define terminal/GUI seat and device ownership; demonstrate attach/detach without changing machine identity.
- **M6 — decentralised placement:** define discovery, peer trust and policy-controlled placement without mandatory central control; test the supported envelope.
- **M7 — live-migration research gate:** produce a feasibility report, consistency/compatibility envelope and explicit go/no-go decision before implementation.
- **TD-005 — threat model:** owner/security review and disposition remain pending.
- **TD-013 — package signing key and repository trust:** historical broad caches included a private Cookbook signing key. Initial purge [#50503235919](https://github.com/zharia/orun/actions/runs/50503235919) succeeded and found zero matching legacy cache entries; the active old guest run may still create one more, which the workflow-run migration will process on completion. Owner/security review must decide whether the embedded trust root needs rotation. Production package repositories require authenticated, pinned key bootstrap rather than same-origin HTTP/TOFU.
- **TD-001 — licence/governance:** owner decision remains pending.
- **TD-008/009:** accepted constraints, not open tasks (Nix is optional tooling; use Ọ̀run in prose and `orun` in technical identifiers).

## 6. Milestone discipline

Milestones are capability gates, not calendar promises. Current canonical definitions are in [docs/plan/MILESTONES.md](docs/plan/MILESTONES.md):

| Milestone | Capability | Current state |
|---|---|---|
| M0 | Project definition, governance and security baseline | Open — owner/security approval |
| M1 | Running Redox OS golden path | Accepted in hosted CI; clean local-host reproduction and full provenance capture remain open |
| M2 | Machine identity and lifecycle | Planned |
| M3 | Persistent state and recovery | Planned |
| M4 | Secure restart-based migration | Planned |
| M5 | Detachable seats | Planned |
| M6 | Decentralised placement | Planned |
| M7 | Live-migration research gate | Planned |

Advance a milestone only when its exit criteria are demonstrated and evidence is linked. A specification, design draft, passing unit test or partial workflow does not close a milestone.

## 7. Canonical record ownership

- Normative behaviour and acceptance: `docs/specifications/`
- Architecture choices and rationale: `docs/decisions/` (numbered ADRs)
- Canonical concepts: `docs/ONTOLOGY.md`
- Milestone capability gates: `docs/plan/MILESTONES.md`
- Delivery sequencing: `docs/ROADMAP.md`
- Workstream scope/coordination: `docs/WORKSTREAMS.md`
- Current run-by-run evidence: `docs/EXECUTION_STATUS.md`
- Unresolved risk and deferred engineering: `docs/technical-debt/REGISTER.md`
- Engineering/test procedure: `docs/engineering/ACCEPTANCE.md` and `policies/`

When a task changes status, update the canonical record(s) in the same change. Keep this file concise enough to be useful to agents; link to detailed records rather than duplicating long histories.


## Cache and Redox image reuse invariant

- The accepted Redox disk image is immutable for package/adapter work. Never invoke `scripts/redox/build.sh` or dispatch `Build Redox` unless the task explicitly changes the OS image and the owner authorises that build with a task-specific reason.
- WS-10 guest acceptance must download the existing compatible image artifact and verify its checksum/kernel provenance. It may build/publish the SFTP package and update that package in a disposable guest; it must not build a new Redox disk image.
- Compact guest-cache keys must be stable across ordinary commits and derive from build inputs (Redox configuration, build scripts, Cookbook recipes/patches and lockfiles), not `github.sha`. Keep the legacy compact prefix only as a migration fallback.
- Cache the host-side `redox-base` OCI package-build container as a checksummed archive inside the compact manifest; load it only after Podman prerequisites are installed. Do not confuse this OCI build container with the Redox disk image.
- Exclude signing keys, mutable sccache, package repository outputs and the final `harddrive.img` from the compact cache. Preserve and inspect exact cache-key/hit evidence; a restore-key match is not an exact hit.
