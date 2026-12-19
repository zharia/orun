# M8 — Incremental Ọ̀run branding for the Redox operating system

**Status:** Implementation underway; no branded image or visual layer has been accepted.
**Target:** the pinned Redox x86-64 guest image built by this repository.  
**Design authority:** [Ọ̀run Design Identity](../design/IDENTITY.md) and [Redox guest branding implementation specification](../design/REDOX_GUEST_BRANDING.md).  
**Baseline:** the currently accepted, unbranded Redox image remains the rollback image and the reference for behavioural equivalence.

## Objective

Progressively apply the Ọ̀run identity throughout the Redox guest operating system through a cacheable, repeatable, auditable build pipeline. Branding must be introduced in independently verifiable layers, without destabilising the development environment, changing host configuration, weakening guest security, or forcing a complete Redox rebuild for every visual adjustment.

The guest desktop is Orbital with OrbUtils; COSMIC is the host desktop. COSMIC application ports in the guest are separate application surfaces and must be themed only through mechanisms those applications actually support.

## Non-negotiable engineering constraints

1. **No host mutation.** Branding builds run in an isolated, disposable build workspace/container. They must not alter the host desktop, shell configuration, installed packages, credentials, developer files or running services.
2. **Pinned inputs.** Pin Redox, kernel, Cookbook, OrbUtils/Orbital sources, toolchains, recipes, patches, theme assets and generators by immutable revision or cryptographic digest. Floating branches and unverified downloads are forbidden in release builds.
3. **Repeatable output.** Fix build timestamps where supported (SOURCE_DATE_EPOCH), normalise archive ordering/ownership/permissions, record generator versions and inputs, and verify that equivalent clean builds produce matching output hashes. Where upstream tools prevent bit-for-bit reproducibility, identify and quantify the nondeterministic fields rather than claiming reproducibility.
4. **Content-addressed caching.** Cache each build layer by the complete fingerprint of its transitive inputs, not by commit SHA alone. A cache hit is valid only after manifest and checksum verification.
5. **Layer isolation.** A change to a wallpaper must not invalidate compiler/toolchain or unrelated package caches. A launcher patch must rebuild only the affected package and downstream image composition. Kernel/toolchain layers are invalidated only by their own inputs.
6. **No cache trust.** Caches are performance aids, never trust roots. Verify every restored artifact; reject malformed, incomplete or mismatched entries and rebuild that layer. Never cache signing private keys, credentials, tokens or secret environment files.
7. **Preserve package security.** Retain upstream package signature and hash verification. Branding must not disable signature checks, relax repository trust, add unsigned runtime repositories, weaken permissions, or introduce privileged helper paths.
8. **Atomic promotion and rollback.** Build into a new versioned output directory. Do not overwrite the accepted image or active development image in place. Promote only after all gates pass; retain the previous accepted image and its provenance for rollback.
9. **No incidental OS rebuilds.** Documentation, asset linting, theme-token validation, patch applicability tests and host-side checks must not dispatch a full OS-image build. The manual Build Redox workflow remains the sole image producer and requires a task-specific reason.
10. **Honest scope.** Do not claim that an application is themed unless its actual rendered surfaces have been verified. Unsupported or inaccessible surfaces remain explicitly recorded.

## Incremental build architecture

Implement a dependency graph of independently cacheable layers. Each layer has an input manifest, deterministic build command, output manifest, validation command and cache key derived from all direct and transitive inputs.

| Layer | Inputs and outputs | Invalidation boundary |
|---|---|---|
| L0 — pinned base | Redox/kernel revisions, target config, toolchain, Cookbook and build scripts; validated base build state | Only changes to base OS/toolchain/build-system inputs |
| L1 — identity bundle | Canonical token manifest, fonts, icons, wallpaper sources, image generator and licences; immutable asset bundle | Only identity tokens, source assets, licences or generator changes |
| L2 — filesystem overlay | Repository-owned filesystem configuration, directories, metadata and installed identity bundle | Overlay configuration or L1 bundle changes |
| L3 — Orbital/OrbUtils packages | Pinned upstream source, narrow patches, package recipes and package artefacts | Only package source, patch, recipe or required dependency changes |

## Implementation sequence

1. Establish canonical identity tokens, licensing and a deterministic asset manifest.
2. Build and validate the L1 identity bundle without touching the guest.
3. Compose and validate L2 in a disposable filesystem tree, with strict path, hash, ownership and mode checks.
4. Pin OrbUtils and implement only narrow, source-context-checked visual changes.
5. Compose a disposable image candidate, boot it under QEMU, inspect rendered surfaces and run operational/security acceptance.
6. Promote atomically only after all required gates pass; preserve rollback.

## Visual acceptance principles

- Use the ink-black / dark Azure / cool-horizon palette and the approved figured-wood identity.
- Keep application working surfaces dark and legible; do not put wood textures behind working content.
- Do not claim support for an application surface until it has been inspected in the guest.
- Preserve keyboard navigation, focus visibility, scaling, accessibility and native application behaviour.

## Required validation and promotion gates

| Area | Required evidence |
|---|---|
| Host development environment | No host package, desktop, shell, service, credential or developer-file mutation |
| Boot and login | QEMU boot, login/session start, clean shutdown and restart |
| Desktop operation | Orbital compositor, launcher, background, menus, keyboard focus and window operations |
| Core applications | Terminal, file manager and each application claimed as branded pass smoke tests |
| Filesystem and persistence | Existing read/write and restart-persistence acceptance |
| Networking | Existing guest networking checks |
| Package integrity | Signature and package-hash verification remain enabled and pass |
| WS-10 | Existing live guest SFTP/security/filesystem acceptance remains unchanged |
| Permissions and privilege | No unexplained privilege, ownership, mode or executable-path changes |
| Cache correctness | Exact-key cache hit; corrupt/missing cache rejected; changed-layer invalidation tested |
| Reproducibility | Two clean builds match, or upstream nondeterminism is isolated and documented |
| Rollback | Previous accepted image remains selectable and boots after candidate rejection |

A visual change cannot waive an existing acceptance test. A candidate that fails an operational or security gate is discarded; unrelated host development work may continue.

## Workflow requirements

- Keep the current manual Build Redox workflow as the only path that creates a full OS image.
- Split fast validation, asset packaging, package builds, image composition, QEMU acceptance and promotion into independently reusable jobs/scripts.
- Pass artefacts using explicit manifests and job outputs; never infer success from cache presence or filenames.
- Reuse validated base/toolchain/package layers. A wallpaper change must not trigger a full OS rebuild.
- Provide concise scripts, useful logs, failure summaries and dry-run/plan modes where practical.
- A cache hit must report the exact key and validated outputs; a cache miss must build the missing layer.
- Keep expensive image creation opt-in and explain why it is required.
- Never run multiple writers against the same build tree or cache destination.

## Required deliverables

1. Versioned machine-readable brand token and asset manifest.
2. Versioned layer-manifest schema and deterministic fingerprint implementation.
3. Isolated, cacheable build scripts for L1–L6, with dependency-aware invalidation.
4. Repository-owned Redox filesystem overlay and narrow pinned OrbUtils/Orbital patches.
5. Properly licensed wallpaper, icon and font assets with provenance.
6. Automated fast validation and cache-integrity regression tests.
7. Manual image-build workflow decomposed into independently reusable stages.
8. QEMU visual and functional verification evidence.
9. Updated design, architecture, build, security, development and rollback documentation.
10. Execution-status evidence showing baseline preservation, exact cache-hit proof, clean-build reproducibility result and final acceptance.

## Implementation record

As of 2026-12-20, the host-only L1/L2 and L3 preparation pipeline is implemented on `main`, but no branded image or guest visual acceptance is accepted.

- Canonical brand tokens are versioned in `config/branding/brand.json`.
- `config/branding/layers.json` defines L1 identity-bundle and L2 filesystem-overlay inputs and their dependency.
- `scripts/redox/branding.py` validates the identity/layer graph and computes deterministic transitive SHA-256 fingerprints.
- `scripts/redox/branding-cache.py` atomically seals artifact inventories and rejects cache entries with mismatched fingerprints, missing/extra files, changed hashes or symlinks.
- L1 uses `scripts/redox/generate-wallpaper.py` to create original deterministic 1920×1080 RGB PNG artwork. The asset bundle contains canonical tokens, login/wallpaper assets and provenance/checksums.
- L2 is an explicit allowlisted, data-only overlay. It verifies each L1 source against its manifest and stages files with recorded hashes, sizes, owner/group and 0644 mode. It does not chown, write to host system paths or merge into a Redox image.
- L3 pins OrbUtils source `8ac499e054924b3445effe2c26ef4245b91e99cb` and applies narrow, idempotent patches for the launcher/login palette and PNG wallpaper fallback.
- The isolated package workflow has compiled the pinned OrbUtils recipe and produced a verified `stage.pkgar`. A cache seed was saved, but a subsequent exact-key cache hit remains unproven.

### Disposable L1/L2 candidate staging

Engineering acceptance stages a disposable L1/L2 candidate after the fast acceptance manifest passes. It independently verifies the exact L1-manifest binding, every L2 file hash and mode, and the explicit not-installed boundary. The published candidate manifest records `staged-not-installed`, `image_included=false`, and `image_composition_performed=false`.

Candidate artifact `orun-disposable-branding-candidate-50552777262` (artifact ID `17336175732`, nine files) was independently inspected. It contains three L1 assets and three L2 payload files; the L2 manifest binds the exact L1 manifest hash, all staged file hashes and 0644 modes match, and the ZIP SHA-256 is `b943796e77bca80e90812a6505f9d549c914641687e9cdbb115dc086a414b4b1`. This closes host-side candidate staging only.

### L3 source patch correction

Source inspection found that the wallpaper fallback patch initially emitted literal escaped newline text into generated Rust. The patcher and regression test were corrected, including the TOML-to-Python escaping boundary. Basic Testing `#50553382410` and Integration Testing `#50553382389` passed on the correction lineage. A real OrbUtils package rebuild remains the authoritative compile check.

### L2 path-confinement hardening and follow-up

The overlay composer now rejects symlinks in every component of L1 manifest and asset paths, malformed/duplicate manifest entries, invalid SHA-256 digests and duplicate L2 destination paths. Regression tests cover intermediate-directory traversal, symlinked manifest and duplicate destinations.

The first fresh run exposed a diagnostic-contract defect in the symlinked-manifest regression: the composer rejected the symlink but reported only “not a regular file”, while the test required an explicit symlink diagnostic. Corrected the error classification so a final-component symlink is reported distinctly. A further boundary audit found that resolving the bundle root before checking it erased evidence that the caller supplied a symlink; the composer now preserves the lexical bundle path until the root is checked. It also rejects a symlinked output root before resolving it, preventing writes through an output-directory symlink. Added dedicated bundle-root and output-root symlink regression tests.

Basic Testing `#50553805049` failed only at the symlink diagnostic assertion; all other tests in that run passed, including intermediate-directory traversal and duplicate-target rejection. Engineering acceptance `#50553805173` failed for the same shared acceptance-framework test failure; documentation-link validation passed. WS-10 host/adapter acceptance `#50553775196` passed. The correction is committed separately; fresh Basic and Engineering acceptance runs must pass before this hardening is considered validated.

### Outstanding gates

- Fresh Basic and Engineering acceptance after the final L2 path-root correction.
- Exact-key OrbUtils package cache restore (requires a new authorised manual package-workflow dispatch; the available GitHub connection does not expose workflow dispatch, and the manual authorisation boundary remains intact).
- Composition against a disposable Redox base image, QEMU visual/functional acceptance, guest operational/security acceptance and rollback verification.
- No full OS build was run. The accepted image remains unchanged at SHA-256 `701dfc4e53060287d5362902577bb581e6349c2ba3c5d9dad54e40ee741da374`.
