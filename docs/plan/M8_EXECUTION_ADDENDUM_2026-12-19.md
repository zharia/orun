# M8 execution addendum — isolated OrbUtils package build

**Date:** 2026-12-19  
**Branch:** `main`  
**Scope:** M8 L3 package compilation boundary.  
**Image policy:** the accepted Redox image is immutable; no image build or image replacement is performed by this workflow.

## Implemented

The Redox build-system documentation defines `make r.{recipe}` as the single-recipe build target. The OrbUtils recipe name in the pinned checkout is `orbutils`, so the package-only target is `make r.orbutils`. This builds the recipe and its package dependencies without invoking the full image target. The upstream build documentation distinguishes this from `make image` and `make all`.

- Added `scripts/redox/build-orbutils-package.sh`. It requires a non-blank explicit package-build reason, validates the pinned Redox checkout, reuses the existing rootless Podman build container/toolchain where available, and invokes only `make r.orbutils`.
- The package script reuses `prepare.sh`, so the OrbUtils recipe is pinned to `8ac499e054924b3445effe2c26ef4245b91e99cb` and receives the fail-closed Orun source transformation before compilation.
- The script records the compiler output and SHA-256 hashes of produced package archives. It fails if the recipe command reports success but no package archive exists.
- Added the manual-only **Build OrbUtils package** workflow. It restores/saves the compatible Redox build cache, compiles the package, and uploads package/evidence artifacts. The final disk image is explicitly excluded from cache and is not an output of this workflow.
- Added a dedicated Basic Testing workflow guard to ensure the package path invokes `r.orbutils`, requires explicit authorization and contains no full-image build target.
- The existing full OS image build remains separately manual and requires its own explicit reason.

## Regression correction

The first expanded regression run (#50536946487) caught a TOML parsing failure in the test fixture. The fixture incorrectly escaped a literal shell variable with a backslash, which TOML does not permit in a multiline basic string. The fixture now writes the literal `${COOKBOOK_STAGE}` shell variable directly, parses the complete generated recipe with Python's TOML parser, executes the embedded source patch against source fixtures, and verifies repeat-application idempotence. The source patch itself was not the cause of this fixture failure.

The earlier Engineering acceptance run (#50536946475) also reported a failure in `acceptance-framework-tests`; the documentation-links check passed. This is tracked separately from the M8 fixture correction and is not claimed resolved.

## Validation state

- The prior CI run established that the layer fingerprints resolve independently and the L1/L2/L3 manifest/cache and asset regression suites pass; the OrbUtils recipe test was the failing test corrected here.
- The isolated package workflow and its Basic Testing boundary guard are committed, but the package workflow has not yet been dispatched. **No package compilation success is claimed.**
- QEMU visual inspection, launcher/login interaction checks, and full guest operational/security acceptance remain outstanding.
- Accepted image SHA-256 remains `701dfc4e53060287d5362902577bb581e6349c2ba3c5d9dad54e40ee741da374`. No OS image build was started.

## Next gates

1. Run Basic Testing and Engineering acceptance on the corrected test and workflow boundary.
2. Dispatch **Build OrbUtils package** with a task-specific reason; inspect the produced archive, build log, package manifest and hashes.
3. If compilation passes, integrate the package into a disposable candidate image only under an explicitly authorised image-build task, then perform QEMU visual and functional acceptance.
4. Do not promote or replace the accepted image until the M8 acceptance matrix passes.


## Package-only preparation hardening (follow-up)

A review of the actual preparation path identified two hidden prerequisites that would have undermined the claimed package-only isolation:

1. `prepare.sh` originally required host `/dev/fuse` and `fusermount` even though a Cookbook package build does not mount or assemble a disk image.
2. The first package script bootstrapped the container toolchain only when the `redox-base` image was already present. A cold cache therefore had no explicit container-image bootstrap path.

Both are corrected. `prepare.sh` now applies host FUSE checks only to normal image-building preparation; the package script sets `ORUN_PACKAGE_ONLY=1`. The package script explicitly invokes the Redox build system's documented `build/container.tag` target on a cold cache, or `container_touch` for a restored image, then validates/bootstraps the persistent container toolchain before running `make r.orbutils`. This preserves the boundary: container preparation and a single recipe build, not filesystem mounting, image assembly or OS-image replacement. The package workflow cache key now includes the preparation script, and Basic CI guards both conditions.

The Redox build-system reference documents `build/container.tag` as the container bootstrap target and `make r.recipe` as the isolated recipe build. The manual workflow still has not been dispatched; these changes improve the executable path but do not constitute a successful compilation. Basic Testing and Engineering acceptance passed on the preceding revision; fresh runs triggered by these follow-up commits are pending.


## Cookbook archive-path correction (follow-up)

A further review against the Redox Build System Reference found that the package script's first archive check searched the recipe source directory. Cookbook places the recipe package at `recipes/<recipe>/target/<TARGET>/stage.pkgar` and may publish packages into the selected build configuration's `build/<ARCH>/<CONFIG>/pkg/` directory. The previous check could therefore reject a successful compilation, or fail to collect the actual artifact.

The script now inventories both Cookbook output locations, writes a deterministic `package-archives.list`, fails closed if neither contains an archive, and hashes every discovered archive. The manual workflow uploads both the recipe target tree and configuration package output. Basic CI now guards the output locations and shell syntax. This is a code-path correction; the in-flight package run used the preceding revision and cannot validate this fix. A fresh package run on the corrected `main` revision remains necessary. No full image build was invoked; the accepted image remains unchanged.

## Cold-cache toolchain cost — investigated and made explicit

The live package run [#50537851496](https://github.com/zharia/orun/actions/runs/50537851496) revealed why the job appeared to be building the operating system. The job was not assembling a Redox disk image, but the upstream single-recipe Make rule is not dependency-free: `r.%` depends on `prefix` and the Cookbook/fstools target. The pinned project configuration deliberately sets `PREFIX_BINARY=0` and `REPO_BINARY=0` because the hosted runner cannot retrieve the upstream prebuilt toolchain/packages from `static.redox-os.org` (HTTP 403). Consequently, a cold cache builds the cross-compilation prefix from source, including binutils, GCC, LLVM and relibc, and builds recipe dependencies from source before it can compile OrbUtils. The log explicitly shows Cookbook fetching `host:binutils-gdb`, `host:gcc13`, `host:llvm21` and `relibc`.

This is a substantial toolchain bootstrap, not a full OS image build. The job does not invoke `make all`, `make image`, Redox filesystem assembly, or QEMU; the accepted `harddrive.img` is excluded from the cache and remains untouched. The first cache seed is necessarily expensive under the current hosted-runner network constraint. Once the workflow completes and saves the compatible build tree, subsequent runs can reuse `build/prefix` and the package build container, leaving the actual OrbUtils recipe and its changed dependencies as the incremental work.

The script now invokes `make prefix` as a visibly separate phase before `make r.orbutils`, with the selected `PREFIX_BINARY` mode in the log. The workflow/job title now accurately describes both toolchain bootstrap and package compilation; Basic CI guards the explicit phases and configuration. This is an observability and naming correction, not a claim that the toolchain can be skipped on a cold cache. The in-flight run predates this change and does not validate the new explicit phase logging.

**Remaining optimisation:** determine whether a reliable, authenticated/mirrored source for Redox's prebuilt prefix can replace the hosted-runner 403 path. Until then, retain the source-built, pinned toolchain and persistent cache rather than silently switching to unverified binaries or rebuilding the full OS image.

## Follow-up: full transcript capture and cold-cache runtime

The first package attempt remains active and is still compiling GCC's Redox-targeted libgcc objects; its latest available log excerpt is from 21:13 UTC and it has not reached the OrbUtils recipe or evidence-upload steps. This confirms that the cold-cache prefix build is the dominant cost. Basic Testing #50540372127 and Engineering acceptance #50540372122 both passed on revision `f5b33b509d33a8b38dc7c8c64bcd06edce48e90f`. The earlier WS-10 host acceptance run #50540313527 also passed.

Two operational defects were addressed for the next package attempt. First, the script previously began its `build.log` capture only around the final prefix/recipe `make` commands, leaving preparation, container bootstrap and toolchain-install failures outside the retained transcript. Logging now begins before prerequisites and captures the entire script, so the always-uploaded evidence contains the complete execution trail. Second, the package workflow's 180-minute timeout was too restrictive for a cold source-built GCC/LLVM prefix; it is now six hours, the GitHub-hosted job maximum. The timeout change does not make the build cheaper; it prevents premature termination of a valid first cache seed. Basic CI guards both changes.

These changes affect future runs only. The active run was started against an earlier commit and cannot exercise the improved logging or timeout. Do not claim a branded OrbUtils package exists until the job reaches archive discovery, checksum generation and artifact upload. The accepted OS image remains unchanged.


## Live build status reconciliation — 2026-12-19 21:30 UTC

Manual package run [#50537851496](https://github.com/zharia/orun/actions/runs/50537851496) remains marked `in_progress`, with the `Compile isolated OrbUtils package` step still active. Its latest retrievable log line is 21:13:41 UTC and shows GCC's Redox-targeted libgcc objects; it has not reached the OrbUtils recipe, archive inventory, checksum generation, cache save or artifact upload. The run was launched from `bafcfd52151dcdc8e6c65a655fd11f3c7f9def90`, where the workflow timeout was 180 minutes and the package script did not yet contain the final full-transcript and Cookbook-output discovery corrections. It cannot validate the current `main` implementation.

The current package path on `main` has the corrected output inventory (`recipes/gui/orbutils/target/` and `build/$ARCH/$CONFIG/pkg/`), SHA-256 generation for every discovered archive, full-script transcript capture, an explicit `make prefix` phase and a six-hour cold-cache budget. The older run is being left intact as the existing cache-seed attempt; no second expensive compile was started. A fresh manual workflow dispatch with a task-specific reason is still required to validate the current revision. The connected GitHub tooling available in this session can inspect Actions runs and logs but does not expose workflow-dispatch writes. I did not weaken the explicit manual authorisation boundary by adding an implicit push trigger.

The earlier `acceptance-framework-tests` failure in [#50536946475](https://github.com/zharia/orun/actions/runs/50536946475) is superseded by the passing Engineering acceptance run [#50540372122](https://github.com/zharia/orun/actions/runs/50540372122). Integration Testing [#50541843170](https://github.com/zharia/orun/actions/runs/50541843170) passed on its recorded revision. Basic Testing [#50541869344](https://github.com/zharia/orun/actions/runs/50541869344) and Engineering acceptance [#50541869323](https://github.com/zharia/orun/actions/runs/50541869323) were still pending when checked; their outcomes remain unverified.

**Acceptance remains open:** no branded package archive/hash has been verified, and no QEMU visual or guest functional acceptance has occurred. The accepted Redox image SHA-256 remains `701dfc4e53060287d5362902577bb581e6349c2ba3c5d9dad54e40ee741da374`. The package workflow does not invoke `make image`/`make all`, and the accepted disk image remains untouched.


## Package build completed; evidence portability corrected — 2026-12-20

The stale in-progress entry above is superseded by the completed manual run [#50537851496](https://github.com/zharia/orun/actions/runs/50537851496). All job steps passed. The log confirms `cook orbutils - successful`, package repository publication, a successful cache save, and upload of artifact `orun-branded-orbutils-50537851496` (ID `17334871641`; 204,188,247 bytes; 726 files). Extracted artifact inspection found the recipe package at `.cache/redox/recipes/gui/orbutils/target/x86_64-unknown-redox/stage.pkgar` (14,931,222 bytes). Its actual SHA-256 equals the evidence file's recorded value: `1f73153e50d2eaf79a6ff1409d62a9918a4d3641cd0fb906f02626f857135feb`. Provenance identifies Redox revision `099f7e44f8a2c97f491c6de1acb9621e9c9db035` and OrbUtils revision `8ac499e054924b3445effe2c26ef4245b91e99cb`. The cache save transferred 5,379,376,455 bytes under key `redox-build-v2-Linux-1160a2f144da6aabcef4ac6f094b03f4f917040760d2ea91ede4563aa1371aea-50537851496-1`.

The archive evidence audit found that the manifest used absolute runner paths. Corrected `scripts/redox/build-orbutils-package.sh` to store Cookbook-checkout-relative archive paths and compute checksums from the checkout root. Added a focused regression test at `tests/engineering/test_orbutils_package_evidence.py`. Commits: `470a5a208045691a9961a5fea5374e6786f7e231` and `fe058a26fbb73f19f7036ba772239c4ebe863f1c`. The previous successful run predates this portability correction; Basic CI must validate the correction before it is accepted.

Basic Testing [#50542388145](https://github.com/zharia/orun/actions/runs/50542388145) and Engineering acceptance [#50542388158](https://github.com/zharia/orun/actions/runs/50542388158) passed on the documentation revision preceding the portability fix. Exact-key cache reuse has not yet been demonstrated. The package build did not invoke `make image`/`make all`, did not modify `harddrive.img`, and did not boot QEMU. Visual/functional guest acceptance and rollback verification remain open; preserve accepted image SHA-256 `701dfc4e53060287d5362902577bb581e6349c2ba3c5d9dad54e40ee741da374`.


### CI status for portable evidence correction — 2026-12-20

Engineering acceptance [#50551697304](https://github.com/zharia/orun/actions/runs/50551697304) passed on the documentation-complete revision `7474c21f5df14d3899e7c1804ca89e9f0edc0b04`. Integration Testing [#50551658511](https://github.com/zharia/orun/actions/runs/50551658511) passed on the immediately preceding revision containing the script and regression test. Basic Testing [#50551697273](https://github.com/zharia/orun/actions/runs/50551697273) is still in progress at `Validate shell automation`; the new focused test stage has not yet run. Therefore the relative-path correction is committed but not yet fully accepted by Basic CI. Do not close the M8 evidence-portability item until Basic Testing completes successfully.


## Current package-only validation — 2026-12-20

The corrected manual workflow was dispatched on `main` at commit `27e83cdd5a4fd5be935d3b98d263b8c7419f599d`. Run [#50555390748](https://github.com/zharia/orun/actions/runs/50555390748) completed successfully. Its job log confirms:

- The pinned Redox toolchain/container bootstrap completed and the isolated `make r.orbutils` recipe ran; Cookbook reported `cook orbutils - successful`.
- The Orun OrbUtils recipe transformation was applied. The package installed the `background`, `orblogin`, `viewer`, and `launcher` executables into its staged package tree.
- The package evidence step completed, the reusable cache was saved, and the package/evidence artifact uploaded successfully.
- Artifact: `orun-branded-orbutils-50555390748`, ID `17336548609`, 203,667,001 bytes. Artifact ZIP SHA-256: `b1c9418af075582e16d88c12a03a1a2544467464bbed0a61cbf4fed2b79a6e1e`.

### Cache result — seed, not yet exact-hit acceptance

The workflow restored the older run-scoped cache through the broad fallback prefix, not an exact key. It then saved the restored/updated cache under the new deterministic key:

```
redox-build-v2-Linux-5d4a88c1247ef5d4ef01a2c422ac8b3925ad4a27c65a35f5329922f2392434bc
```

The save completed successfully. This is the required seed for the corrected cache key, but it is **not** evidence of an exact-key restore. Exact-hit acceptance requires a second package-only dispatch with unchanged inputs and a log line reporting `Cache hit for exact key` (or the equivalent `cache-hit=true`). The GitHub integration available during this execution can inspect runs but does not expose workflow-dispatch writes, so that second dispatch remains an operator action. The workflow remains manual-only; no automatic trigger was added.

Basic Testing [#50555362446](https://github.com/zharia/orun/actions/runs/50555362446) and Integration Testing [#50555362573](https://github.com/zharia/orun/actions/runs/50555362573) also passed on the same commit.

### Image boundary and remaining M8 work

This successful run did not invoke `make image`, `make all`, image filesystem assembly, or QEMU. The accepted image checksum remains `701dfc4e53060287d5362902577bb581e6349c2ba3c5d9dad54e40ee741da374`. The L1/L2 candidate remains a verified host-side overlay, not a bootable image; the package artifact is compiled but not installed into a guest. M8 therefore remains open pending exact-key cache-hit proof, a separately staged disposable candidate using a copy of the accepted image (never the accepted original), and QEMU visual/functional acceptance plus rollback evidence.


### Downloaded artifact integrity check

Downloaded artifact `17336548609` and independently inspected its ZIP contents. The ZIP's computed SHA-256 matches the Actions artifact digest above. The evidence inventory contains the checkout-relative entry `recipes/gui/orbutils/target/x86_64-unknown-redox/stage.pkgar`; its companion checksum records `1f73153e50d2eaf79a6ff1409d62a9918a4d3641cd0fb906f02626f857135feb`. Recomputing SHA-256 over the extracted 14,931,222-byte `stage.pkgar` produced the identical value. The evidence `run.env` records the pinned Redox and OrbUtils revisions, `full_image_build=not-invoked`, and the accepted image checksum. This verifies artifact transport integrity and package archive/evidence consistency; it does not constitute installation or guest execution acceptance.


## Disposable candidate composition path implemented — 2026-12-20

The next M8 blocker was the absence of a safe route from the staged L1/L2 assets and compiled OrbUtils package to a bootable candidate. The accepted image build log for [Build Redox #50477156823](https://github.com/zharia/orun/actions/runs/50477156823) establishes that the 650 MiB image is GPT-partitioned and that the RedoxFS filesystem occupies partition 3. Its provenance bundle records the exact RedoxFS host-tool source checkout at `581378a4d6f4e2750478c1d010a65cdaca24cf03`.

Added `scripts/redox/compose-branding-candidate.py` and the manual-only workflow `.github/workflows/compose-branding-candidate.yml`. The workflow defaults to the accepted baseline image run `50477156823` and branded package run `50555390748`; both run IDs are explicit inputs and can be changed only by an operator dispatch. It:

1. Downloads the accepted image, its provenance/checksum evidence and the branded OrbUtils package artifact.
2. Checks the accepted image against the fixed approved digest `701dfc4e53060287d5362902577bb581e6349c2ba3c5d9dad54e40ee741da374`, and checks Redox/OrbUtils source revisions and the package archive hash against their evidence.
3. Builds the host-side RedoxFS mount tool from the exact RedoxFS commit recorded in the accepted image's nested-checkout provenance.
4. Generates L1 assets and validates the L2 composition manifest.
5. Creates a byte-for-byte verified copy of the accepted image, maps only GPT partition 3 from that copy, mounts that RedoxFS partition, and installs the exact declared OrbUtils stage files and L2 assets.
6. Unmounts and detaches the candidate partition, verifies the original image digest is unchanged, and records candidate/package/file hashes and provenance.
7. Places the candidate at the existing QEMU verifier's expected path and runs its two-boot userspace/filesystem/persistence acceptance.

The composer fails closed on an unexpected base digest, output collision, invalid partition geometry, unexpected package/overlay files, symlinks, incorrect modes, missing kernel, checksum mismatch or mount/cleanup failure. It writes only the new output image; it never invokes `scripts/redox/build.sh`, `make all` or `make image`.

**Important qualification:** this is a disposable acceptance candidate, not a package-manager promotion. It copies the package's declared staged files into the guest filesystem without updating the guest package database. The evidence labels this explicitly. It is suitable for testing the visual/runtime result; it is not yet the production installation/promotion mechanism.

Added `tests/engineering/test_branding_candidate.py` for exact staged-file/mode validation, symlink rejection and GPT partition geometry. Basic CI now runs these tests, compiles the composer and asserts that the candidate workflow is manual-only and cannot invoke the OS image builder. The workflow has been corrected to valid YAML; its execution has not yet been dispatched. The current Basic Testing and Integration Testing runs are tracked against the latest commit; their results must be checked before calling the implementation CI-accepted.

### Still open

- Dispatch **Compose disposable Orun branding candidate** and confirm composition plus two-boot QEMU acceptance.
- Capture a graphical desktop screenshot and inspect wallpaper, login, launcher colours and actual Orbital presentation; serial/userspace boot acceptance alone is not visual acceptance.
- Verify rollback by retaining the original baseline artifact and checking its digest after candidate testing.
- Prove exact-key package-cache reuse with a second unchanged package-only workflow run.
- Replace direct staged-file copying with a package-manager-aware installation/promotion path before any production image is published.

The accepted baseline remains immutable. No full OS build or candidate composition has been executed by this implementation commit.


## GPT partition identity hardening — 2026-12-20

A final code review found that the candidate composer's GPT lookup used a suffix comparison (`endswith("3")`). That could misidentify partition 13 as partition 3 if the GPT entries were ordered with partition 13 first. Replaced it with an exact numeric-boundary match and an ambiguity rejection. The partition-geometry regression fixture now places partition 13 before partition 3, so it fails under the former implementation and selects the intended RedoxFS partition under the corrected implementation.

The change is isolated to disposable candidate composition; it does not alter the accepted image, package contents or OS build path. CI runs for the corrected code are recorded in the execution status and must complete before this increment is marked CI-accepted. The manual candidate-composition workflow remains undispatched, so guest composition, two-boot QEMU and visual acceptance remain open.
