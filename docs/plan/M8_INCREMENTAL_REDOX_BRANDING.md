# M8 — Incremental Ọ̀run branding for the Redox operating system

**Status:** Implementation underway; no branded image or visual layer has been accepted.
**Target:** the pinned Redox x86-64 guest image built by this repository.
**Design authority:** [Ọ̀run Design Identity](../design/IDENTITY.md) and [Redox guest branding implementation specification](../design/REDOX_GUEST_BRANDING.md).
**Baseline:** the currently accepted, unbranded Redox image remains the rollback image and the reference for behavioural equivalence.

## Objective

Progressively apply the Ọ̀run identity throughout the Redox guest operating system through a cacheable, repeatable, auditable build pipeline. Branding must be introduced in independently verifiable layers, without destabilising the development environment, changing host configuration, weakening guest security, or forcing a complete Redox rebuild for every visual adjustment.

The guest desktop is Orbital with OrbUtils; COSMIC is the host desktop. COSMIC application ports in the guest are separate application surfaces and must be themed only through mechanisms those applications actually support.

The result is a coherent operating environment, not merely a wallpaper replacement. The scope includes boot/login presentation, desktop background, launcher and system utilities, supported application surfaces, icons and system assets. Kernel, drivers, filesystem semantics, package trust, networking, authentication and development tooling are not branding surfaces and must remain functionally unchanged unless a separately approved technical change requires otherwise.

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
| L3 — Orbital/OrbUtils packages | Pinned upstream source, narrow patches, package recipes and build flags; built package artefacts | Only the affected source, patch, recipe or dependency fingerprints |
| L4 — application themes | Per-application supported theme/configuration, icons and package assets | Only the relevant application/theme mapping and dependencies |
| L5 — image composition | Exact package set, L2 overlay, selected L3/L4 packages and pinned base image state | Any composed filesystem/package input changes |
| L6 — verification and provenance | Final image, manifests, SBOM, checksums, test results and source/build metadata | Any final image or evidence input changes |

A layer cache key must include at minimum:
- layer schema/version;
- target architecture and relevant build configuration;
- exact upstream source revisions;
- hashes of patches, recipes, scripts, configuration and generated inputs;
- hashes of all dependency-layer manifests;
- toolchain/container image digest and relevant build flags.

The cache manifest must record the key, source inputs, output paths, output hashes, creation workflow/run, and validation result. Cache restore must validate the manifest schema and every output hash before use. A missing or invalid cache entry is a cache miss, not a build failure. Cache publication occurs only after the layer's validation succeeds.

Use GitHub Actions cache or an equivalent content-addressed store for disposable build outputs. Keep cache scopes separated by operating system, architecture and trust boundary. Do not use pull-request-controlled cache writes as trusted release inputs. Do not put private signing material in cache archives or build artefacts.

## Progressive delivery stages

### Stage 0 — establish and protect the baseline

- Capture the accepted image checksum, exact Redox/kernel revisions, effective configuration, package inventory and existing boot/guest acceptance evidence.
- Record the existing build cache structure and current cache keys.
- Add a machine-readable branding input manifest and a versioned layer-manifest schema.
- Add fast checks for manifest validity, asset dimensions/format, palette-token consistency, patch applicability and cache-key determinism.
- Prove that these checks do not invoke the OS image build.

**Exit:** baseline is immutable and recoverable; layer fingerprints are deterministic; host environment is unchanged.

### Stage 1 — install the identity asset bundle

- Produce one continuous field of Deep Azure-dyed figured timber at suitable resolutions: near-black blue recesses, rich Azure ridges, irregular natural figure and restrained satin highlights. Brown walnut with a blue accent is explicitly non-conformant.
- Include canonical palette tokens, licensed fonts/icons and asset provenance.
- Install the wallpaper at the path actually consumed by OrbUtils, without replacing upstream files outside the repository-owned overlay.
- Preserve upstream defaults as fallback if the branded asset is absent or fails validation.

**Exit:** asset package is independently built, cached, hash-verified and visible in a disposable Redox guest. A wallpaper-only change does not rebuild the base OS or toolchain.

### Stage 2 — theme login and core desktop utilities

- Patch the pinned OrbUtils login and launcher surfaces using small, reviewable patches.
- Use semantic Ọ̀run tokens mapped to actual source-level colours; preserve legibility and contrast.
- Keep patch application idempotent and fail closed when the expected upstream context changes.
- Package the changes through the pinned Cookbook path or a documented maintained source overlay.
- Keep an unmodified package fallback and make the branding package removable without cascading removal of unrelated desktop dependencies.

**Exit:** login and launcher are visually verified; keyboard operation, authentication, session start, focus, menus and accessibility remain functional.

### Stage 3 — theme remaining supported system surfaces

- Inventory actual Orbital/OrbUtils surfaces and map each to an explicit supported theme mechanism.
- Apply the identity to settings, file management, terminal and other bundled utilities where source or toolkit support exists.
- Keep application working canvases dark and legible; do not put wood textures behind working content.
- Record unsupported surfaces and upstream limitations instead of introducing global hacks.

**Exit:** every claimed surface is visually inspected and has a corresponding functional smoke test.

### Stage 4 — theme bundled applications

- Inventory bundled applications and classify their toolkit, theme mechanism and ownership.
- Add per-application mappings only where upstream support exists; avoid pretending a COSMIC/GTK theme controls Orbital or unrelated toolkit surfaces.
- Preserve native application functionality, keyboard navigation, file associations, clipboard, terminal I/O and accessibility.
- Cache each application package/theme layer independently.

**Exit:** the supported application inventory is branded and tested; unthemed applications are explicitly listed.

### Stage 5 — consolidate, verify and promote

- Compose a branded image from the pinned base plus validated layers.
- Generate final package inventory, asset manifest, SBOM where supported, source provenance and SHA-256 checksums.
- Boot under the existing QEMU golden path and verify actual login and desktop rendering.
- Run the accepted boot/userspace, persistence, package-signature, networking and WS-10 guest acceptance suites against the candidate image.
- Compare baseline and candidate behaviour for security-sensitive and operational invariants.
- Promote atomically only after all mandatory gates pass; retain the prior accepted image.

**Exit:** candidate is reproducible to the declared level, cache hits are proven, all required acceptance tests pass, rollback is tested and evidence is published.

## Stability and security acceptance matrix

| Area | Required evidence |
|---|---|
| Host development environment | Before/after inventory or isolated-runner proof shows no host package, desktop, shell, service, credential or developer-file mutation |
| Boot and login | QEMU boot, login/session start, clean shutdown and restart pass |
| Desktop operation | Orbital compositor, launcher, background, menus, keyboard focus and window operations work |
| Core applications | Terminal, file manager and each application claimed as branded pass their existing smoke tests |
| Filesystem and persistence | Existing read/write and restart-persistence acceptance passes |
| Networking | Existing guest networking checks pass |
| Package integrity | Signature and package-hash verification remain enabled and pass |
| WS-10 | Existing live guest SFTP/security/filesystem acceptance passes unchanged |
| Permissions and privilege | No unexplained privilege, ownership, mode or executable-path changes; no new ambient capabilities |
| Accessibility | Contrast, focus visibility, keyboard operation, scaling and diacritics are checked on rendered output |
| Cache correctness | Exact-key cache hit is demonstrated; corrupt/missing cache is rejected and rebuilt; changed-layer invalidation is tested |
| Reproducibility | Two clean builds from identical pinned inputs produce matching hashes, or documented upstream nondeterminism is isolated |
| Rollback | Previous accepted image boots and remains selectable after candidate rejection |

A visual change is not allowed to waive or weaken an existing acceptance test. Any failure in an existing security or operational gate blocks promotion, not the developer's unrelated work: the candidate is discarded and the accepted image remains in use.

## Workflow and developer-experience requirements

- Keep the current manual Build Redox workflow as the only path that creates a full OS image.
- Split fast validation, asset packaging, package builds, image composition, QEMU visual/functional acceptance and promotion into independently reusable jobs or scripts.
- Use explicit job outputs and manifests to pass artefacts; do not infer success from cache presence or filenames.
- Reuse validated base/toolchain/package layers. Do not rerun the entire OS build because a branding asset or one desktop package changed.
- Provide concise scripts with clear logs and failure summaries. Each script must support a dry-run or plan mode where practical.
- A cache miss must transparently build the missing layer; a cache hit must report the exact key and validated outputs.
- Keep expensive image creation opt-in and explain why it is required.
- Do not let visual-only CI failures block unrelated documentation or host development checks; do not let a branding success bypass mandatory OS/security acceptance.
- Never run multiple writers against the same build tree or cache destination. Use isolated workspaces and atomic cache publication.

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

As of 2026-12-19, the first host-only foundation is implemented on `main`:

- Canonical brand tokens are versioned in `config/branding/brand.json`.
- `config/branding/layers.json` defines L1 identity-bundle and L2 filesystem-overlay inputs and their dependency.
- `scripts/redox/branding.py` validates the identity/layer graph and computes deterministic transitive SHA-256 fingerprints.
- `scripts/redox/branding-cache.py` atomically seals artifact inventories and rejects cache entries with mismatched fingerprints, missing/extra files, changed hashes or symlinks.
- Focused tests are part of Basic CI; the accepted Redox image has not been modified or rebuilt.

These are primitives, not completed L1/L2 build stages: no branded asset bundle has yet been packaged, no overlay has been applied, and no cache has yet been saved/restored by a workflow. The next stage is to package real, licensed identity assets and then apply them to a disposable composition root with path/ownership/mode validation. OrbUtils package work remains separate from the filesystem overlay.


### L1/L2 implementation record — 2026-12-19

The next two stages now have executable host-side implementations:

- L1: `scripts/redox/generate-wallpaper.py` generates original deterministic 1920×1080 RGB PNG artwork (continuous Deep Azure-dyed figured timber with near-black blue recesses and Azure ridges). `scripts/redox/branding.py build-assets --output DIR` packages it with the canonical token manifest and a provenance/checksum manifest. The output directory must be empty and outside the source checkout.
- L2: `config/branding/overlay/overlay.json` is an explicit allowlist. `scripts/redox/compose-branding-overlay.py --bundle L1 --output DIR` verifies the L1 checksums, rejects unsafe paths/symlinks/undeclared files and modes, and stages a data-only overlay plus a composition manifest. Intended ownership is recorded but host ownership is never changed.
- Layer fingerprints now include the generator, overlay mapping and composition code. Basic CI runs tests for deterministic generation, dimensions, provenance, output isolation, staged paths/modes and tamper rejection.

**Known integration gap:** the generated PNG is staged at `/usr/share/ui/background.png`, while the pinned OrbUtils system fallback is `/usr/share/ui/background.jpg`. PNG is supported for user-selected backgrounds, but the staged file is not yet the automatic system default. The next OrbUtils package stage must implement a pinned PNG fallback or deliver a real JPEG at the existing fallback path, then verify the displayed result in QEMU.


### OrbUtils source pin discovery

Inspection of the `recipes/gui/orbutils/recipe.toml` present in the pinned Redox build-system revision shows a Git source URL but no immutable `rev` field. Consequently, the Redox build-system commit alone does not identify the exact OrbUtils source used by a future package build. The wallpaper activation and launcher/login colour changes must not be patched into a floating checkout.

Before L3 package work, the build must establish an immutable OrbUtils commit, patch the recipe to that exact revision, and include the recipe patch plus upstream source revision in the package-layer fingerprint. The source commit discovered during repository search is not treated as the accepted-image source provenance and is not silently adopted as such. No OrbUtils source or package was modified in this tranche.

L2 is a staged overlay artefact only. It is not yet merged into a Redox filesystem image. No full OS build was run and the accepted image remains the rollback baseline.

## Out of scope

- Replacing Orbital with COSMIC or creating a new desktop shell.
- Rebranding or modifying the host COSMIC desktop as part of the guest-image build.
- Kernel, driver, filesystem, networking, authentication or package-manager redesign for cosmetic reasons.
- Unpinned upstream source, unsupported global theme injection, unsigned packages or disabling security checks.
- Replacing the accepted image before candidate acceptance.
- Rebuilding the OS for documentation-only, host-only or asset-lint changes.

## Completion definition

M8 is complete only when the staged pipeline can build the branded Redox image from pinned inputs, reuse verified caches across repeated runs, rebuild only layers affected by a change, pass all existing operational/security acceptance gates, demonstrate the actual rendered guest identity, leave the host development environment untouched, and retain a tested rollback to the accepted baseline.

A design document, a successful compilation, a wallpaper screenshot or a cache restore alone does not complete M8.


## L3 — OrbUtils source pin and visual patch

The pinned Redox build-system revision's OrbUtils recipe named the upstream Git URL but omitted an immutable source revision. The preparation step now patches that recipe to OrbUtils commit `8ac499e054924b3445effe2c26ef4245b91e99cb` and injects a narrow source patch into the Cookbook build before Cargo compilation. This is a future-build pin; it is not claimed to be the source revision embedded in the accepted image.

The source patch changes the launcher bar to Ink Black, its highlight to Steel Azure, foreground text to white, and login button colours to Steel Azure, Cool Horizon and Ink Black. It also makes the background service prefer the staged PNG while retaining the JPEG fallback. L1 now emits `login.png` at the path consumed by the login application, and L2 stages it.

The recipe patch is fail-closed on unexpected source context and idempotent for already-patched files. This closes the floating-source and wallpaper activation code gaps, but it is not package or guest acceptance evidence. A Cookbook package build and QEMU visual/functional acceptance remain required. The accepted image was not rebuilt or modified.


## L3 cache and regression hardening

The L3 fingerprint is independently addressable and includes the recipe patcher and its
regression test; L1 and L2 remain transitive dependencies. The Redox build cache key also
includes the OrbUtils recipe patcher. Regression coverage parses the patched TOML, checks
the exact pinned source revision, executes the embedded transformation against fixtures
for all three upstream source files, and proves the transformation is idempotent.


## Isolated OrbUtils package build boundary

The next package-validation step is now executable without invoking a full Redox image build. The pinned Cookbook recipe name is `orbutils`; use the documented single-recipe target `make r.orbutils`, not `make all` or `make image`. The manual-only workflow is `.github/workflows/build-orbutils-package.yml`, backed by `scripts/redox/build-orbutils-package.sh`. It requires an explicit reason, reuses the pinned checkout and build container, records the package build log and archive hashes, and rejects a nominally successful build that emitted no package archive.

The implementation and current CI/acceptance limitations are recorded in [M8 execution addendum](M8_EXECUTION_ADDENDUM_2026-12-19.md). Manual package run [#50537851496](https://github.com/zharia/orun/actions/runs/50537851496) completed successfully: the pinned OrbUtils recipe compiled, Cookbook emitted `stage.pkgar`, the workflow recorded its SHA-256, saved the Redox build cache and uploaded a 204,188,247-byte artifact containing 726 files. Artifact inspection confirmed `stage.pkgar` is 14,931,222 bytes and its SHA-256 matches `1f73153e50d2eaf79a6ff1409d62a9918a4d3641cd0fb906f02626f857135feb`. This validates the archive discovery path on the run's source revision. The accepted image remains unchanged; QEMU visual/functional acceptance and a subsequent exact-key cache-hit proof remain open.

### Package-build cold-cache boundary

The package workflow is package-only with respect to image composition, but a cold cache still needs the upstream Redox cross-compiler prefix. In the pinned Makefiles, every r.<recipe> target depends on prefix and the Cookbook/fstools target. The hosted runner cannot access the upstream prebuilt toolchain/package host (HTTP 403), so PREFIX_BINARY=0 and REPO_BINARY=0 deliberately select pinned source builds. The first run therefore compiles binutils, GCC, LLVM, relibc and any missing recipe dependencies before OrbUtils. This is not a full OS image build: no make all, make image, filesystem assembly or QEMU is invoked. The build cache retains the prefix so later runs can reuse it. The package script logs make prefix and make r.orbutils as separate phases; workflow naming reflects both. See the M8 execution addendum for the live log diagnosis.


### Disposable L1/L2 candidate staging — 2026-12-20

The Engineering acceptance workflow now stages and publishes a host-side L1/L2 candidate artifact after the fast acceptance suite passes. It builds the deterministic L1 identity bundle, composes the allowlisted L2 filesystem overlay, then independently verifies the L2 binding to the exact L1 manifest, every staged file hash and mode, and the explicit not-installed boundary. The artifact carries a candidate manifest recording both layer-manifest hashes and that no image is included or composed. This is a disposable overlay candidate, not a Redox image and not guest acceptance. The accepted image remains the rollback baseline. The latest workflow revision passed Engineering acceptance [#50552777262](https://github.com/zharia/orun/actions/runs/50552777262) and Basic Testing [#50552777241](https://github.com/zharia/orun/actions/runs/50552777241). The candidate artifact `orun-disposable-branding-candidate-50552777262` (artifact ID `17336175732`, 1,144,441 bytes) was downloaded and independently inspected: nine files, three L1 assets, three L2 payload files, exact L1-manifest binding, all three L2 SHA-256 values and `0644` modes verified. Candidate ZIP SHA-256: `b943796e77bca80e90812a6505f9d549c914641687e9cdbb115dc086a414b4b1`. Its manifest records `staged-not-installed`, `image_included=false`, and `image_composition_performed=false`. This closes the host-side L1/L2 candidate staging task, but does not constitute image composition or guest acceptance.

The acceptance framework's 30-second timeout was insufficient for the full engineering test suite: run [#50551769021](https://github.com/zharia/orun/actions/runs/50551769021) timed out during the L1 tamper-rejection test after 18 tests had passed. The manifest timeout is now 120 seconds and the framework test asserts a minimum of 120 seconds. Engineering acceptance [#50552655781](https://github.com/zharia/orun/actions/runs/50552655781) passed on the timeout-fix revision. The latest workflow changes still require a fresh green run before the candidate artifact path is accepted.
\n\n### OrbUtils wallpaper fallback patch correction — 2026-12-20

A source-level audit found that the generated OrbUtils wallpaper fallback patch emitted literal backslash-n sequences rather than actual line breaks in the Rust source. The earlier fixture asserted that both wallpaper paths appeared, but did not distinguish valid multiline Rust from a single malformed line; therefore it gave false confidence about patch correctness. Corrected the generated replacement to emit real source newlines and made the filesystem check use fully qualified `std::path::Path::new`, avoiding reliance on an upstream import. Strengthened the regression test to assert the exact multiline source and reject literal `\
` sequences; repeat-application idempotence remains checked. Fresh Basic and Integration CI are running on the corrected revisions. This resolves the host-side source-generation defect, but does not replace the required pinned Cookbook package compilation or guest rendering acceptance.


The first corrected source patch then exposed a second defect in CI: the embedded patch is stored inside a TOML multiline basic string, so TOML consumed the Python `\n` escapes before the patch script executed. The resulting Python source contained unterminated string literals. The patch template now doubles those escapes so TOML emits valid Python `\n` literals, which Python then converts to actual newlines in the generated Rust. Basic Testing [#50553382410](https://github.com/zharia/orun/actions/runs/50553382410) and Integration Testing [#50553382389](https://github.com/zharia/orun/actions/runs/50553382389) passed on commit `6c621aa5c0a34415602bfaf5ce222a708457e1c0`. The prior failures [#50553247282](https://github.com/zharia/orun/actions/runs/50553247282) and [#50553247274](https://github.com/zharia/orun/actions/runs/50553247274) are resolved at the source/test level; the Engineering acceptance workflow itself has not yet rerun on this correction. Package compilation remains outstanding.


### L2 overlay path-confinement hardening — 2026-12-20

A security review found that L2 checked only the final L1 asset path for symlinks. A symlink in an intermediate directory (for example, `usr`) could therefore redirect the read outside the supplied L1 bundle while the final file still appeared regular. Hardened the overlay composer with component-by-component path validation for both the L1 manifest and every asset. L1 manifests must now contain a non-empty assets array, unique safe relative paths, valid lowercase SHA-256 digests and regular files with no symlink component. L2 also rejects duplicate destination paths rather than silently overwriting an earlier staged file. Added regression cases for an intermediate-directory symlink escape, a symlinked asset manifest and duplicate overlay destinations. These checks protect the disposable host-side staging boundary; they do not install or compose anything into a Redox image. Basic, Integration and WS-10 CI were queued on `52081995d00679682473356efad3d9b9bfc46650`; results are pending and are not represented as passed. The pinned OrbUtils package build remains the next package-validation gate; no OS image build or accepted-image modification was performed.

### L2 overlay path-confinement follow-up — 2026-12-20

The first fresh CI run confirmed that the symlinked L1 manifest was rejected, but the diagnostic was generic (“not a regular file”), causing the regression assertion and the shared Engineering acceptance suite to fail. The composer now distinguishes a final-component symlink explicitly. A second audit found that calling `Path.resolve()` on the bundle root before checking it followed a caller-supplied symlink and defeated the root check; the output root had the analogous write-through risk. The composer now preserves the lexical L1 bundle path until checking it and rejects a symlinked output root before resolving it. Regression tests cover symlinked manifest, intermediate directory, bundle root and output root, as well as duplicate overlay destinations.

Pre-correction evidence: Basic Testing [#50553805049](https://github.com/zharia/orun/actions/runs/50553805049) failed only on the manifest diagnostic assertion; Engineering acceptance [#50553805173](https://github.com/zharia/orun/actions/runs/50553805173) failed on that same suite; WS-10 host adapter acceptance [#50553775196](https://github.com/zharia/orun/actions/runs/50553775196) passed. Composer and regression changes are committed as `0a83eab420133f7faf4a55f2c8dbd09d3898bf93` and `65f1b61fba267bf4a8dd9f9dbf55172f99c7e94b`. Fresh Basic and Engineering acceptance on the corrected revision remain required. No image composition, OS rebuild or accepted-image modification was performed.

### L2 ancestor-path confinement and mapping schema — 2026-12-20

The composer now rejects symlinks in every component of the lexical absolute L1 bundle path and L2 output path, not merely the final component or paths beneath the bundle. This closes redirection through a symlinked parent directory. It also validates the overlay mapping before creating the output tree: the mapping must be a non-empty files array; every record must be an object with non-empty source, target, mode, owner, group and purpose fields; source and target paths must be safe relative paths; and the only currently approved mode is 0644. L1 manifest JSON must be an object before schema fields are accessed.

Added regression tests for symlinked bundle ancestors, symlinked output ancestors (asserting no redirected output is created), and malformed mapping records. Implementation: `65879a348878da105496617d21a43d4f40e1941e`. Tests: `15e6ba73f502fa58277da3a25d811d867e3e5e19`.

Integration Testing [#50554284011](https://github.com/zharia/orun/actions/runs/50554284011) passed on the test commit. Basic Testing [#50554283962](https://github.com/zharia/orun/actions/runs/50554283962) was still running; patch hygiene passed, shell automation validation was in progress. Do not regard the additional tests as accepted until that run completes successfully. No image composition or OS rebuild was performed; the accepted Redox image remains unchanged.


### M8 ancestor-path acceptance correction — 2026-12-20

The first Basic Testing run on the ancestor-path/schema-validation change was cancelled when a subsequent documentation commit arrived. The replacement run exposed two stale diagnostic assertions: bundle-root and output-root tests still expected the pre-component-walk error wording. The composer correctly rejected both symlinks before access; the tests now assert the shared component-walk diagnostic. The same run found trailing whitespace in this plan, now removed. The Engineering acceptance artifact for run [#50554367680](https://github.com/zharia/orun/actions/runs/50554367680) confirms 31 of 33 acceptance tests passed; the two failures were these stale assertions. Documentation-link validation passed. Fresh Basic and Engineering acceptance runs are required after this correction. Integration Testing [#50554284011](https://github.com/zharia/orun/actions/runs/50554284011) and WS-10 host acceptance [#50554269579](https://github.com/zharia/orun/actions/runs/50554269579) passed on the implementation/test lineage. No OS image build or accepted-image modification was performed; baseline SHA-256 remains `701dfc4e53060287d5362902577bb581e6349c2ba3c5d9dad54e40ee741da374`.

### M8 cache-key and publication correction — 2026-12-20

The OrbUtils package workflow cache key contained `github.run_id` and `github.run_attempt`, so every run necessarily generated a different key. This contradicted the milestone's exact-key cache acceptance requirement. In addition, cache publication ran under `always()`, which could save a partially populated cache after failure.

The workflow now derives a stable key from the runner OS, pinned Redox configuration, build scripts, patches and the Redox build-container definition; it omits per-run identifiers and publishes only after success when the restore did not already produce an exact hit. A regression test protects both properties. The next package-only run seeds the stable key; a subsequent identical run must report `cache-hit=true` to close the exact-hit gate. This is package-only and does not invoke the OS image workflow.
