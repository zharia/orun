# Redox build provenance specification

**Status:** Pinned image build and checksum verified; the current build's container package-manifest capture was incomplete. The collector has been corrected and is covered by a synthetic fixture; a new Redox image build is not authorised or required for this verification.

## Purpose

Make the Redox build environment attributable and repeatable enough to diagnose drift. A successful image build must identify the exact upstream source revision, patch set, container base, package repository snapshot, installed build-container packages and resulting image checksum.

## Pinned inputs

| Input | Source of truth | Policy |
|---|---|---|
| Redox source | `config/redox.env` | Exact Git commit `099f7e44f8a2c97f491c6de1acb9621e9c9db035`; checkout is detached and patched deterministically. |
| Redox patches | `patches/redox/*.patch` | Ordered patch series; each patch is checked before application. |
| Build container base | `patches/redox/0005-pin-debian-build-container.patch` | Debian Trixie linux/amd64 manifest pinned to `sha256:1c2fd3096624441883bc13fd646c376664b3ee8a990fde0f6246e567349512e9`. |
| Debian packages | Same patch | APT sources are replaced with Debian and Debian Security snapshots at `20261218T000000Z`; moving Trixie repositories are not used by the build container. |
| Build architecture/configuration | `config/redox.env` | `x86_64`, `desktop`, with binary package/repository downloads disabled as documented in the config. |

## Preflight

`scripts/ci/test-redox-container-patch.sh` runs in Basic CI before the image-build gate. It:

1. Fetches the Containerfile from the exact Redox source commit.
2. Runs `patch --dry-run` and applies the pinned-container patch in a temporary directory.
3. Verifies the immutable Debian manifest digest and both Debian snapshot references.
4. Fetches the `trixie`, `trixie-updates` and `trixie-security` Release metadata from the selected snapshot.

This is a small network preflight; it does not compile Redox or launch QEMU.

## Captured build evidence

After the build command returns (including a failed build, when the base image exists), `scripts/redox/build.sh` invokes `scripts/redox/capture-container-provenance.sh`. The helper records under `.orun/evidence/container-provenance/`:

- resulting `redox-base` image ID, digest, repository digests, creation metadata and root filesystem layer hashes;
- the exact `FROM` references and SHA-256 of the patched Containerfile;
- the pinned Redox source revision, recursive submodule status, nested Git checkout URLs/revisions/dirty counts, and SHA-256 hashes for cookbook `recipe.toml` and `Cargo.lock` files;
- the parent image inspection when it remains in the local Podman store;
- `/etc/os-release`, APT source configuration and a sorted `dpkg-query` package/version manifest;
- installed compiler/build-tool versions;
- capture status and non-fatal diagnostic output.

The helper runs the metadata collection container with `--network=none`, redacts embedded user information from Git remote and package-source URLs before writing artifacts, and never fails the image build merely because provenance capture is unavailable. The complete `.orun/evidence/` directory is uploaded as the run's build-evidence artifact. The build run environment also records the Redox revision, kernel revision, patch hashes, host OS/tool versions, container ID and Containerfile hash.

## Guarantees and limits

**Guaranteed by the current design once the next build passes:**

- the Redox source tree and local patch series are revision-addressable;
- the build container's Debian base manifest is immutable for the x86_64 build;
- Debian package candidates are resolved from a fixed timestamped snapshot;
- the installed build-container package/toolchain manifest and resulting image identity are retained with build evidence;
- the final disk image is separately checksummed and uploaded.

**Not yet fully hermetic:**

- the GitHub-hosted `ubuntu-24.04` runner image and its host-side Podman/tool versions remain provider-managed; their observed versions are recorded but not immutable;
- non-Git external downloads and every transitive cookbook source are not yet emitted as a single standards-based SBOM; nested Git checkouts, recipe hashes and lockfile hashes are captured, but this is not a complete source inventory;
- provenance artifacts have finite retention (build evidence 30 days; disk image 30 days).

These remaining limitations must not be described as a fully hermetic or reproducible build. The current mitigation closes the mutable Debian base-tag and unrecorded container-package-manifest gaps; complete host-runner and transitive-source provenance remains tracked in TD-010.

## Acceptance

TD-010 can be reduced only after a successful Build Redox run demonstrates:

1. the patch preflight passes against the pinned Redox commit;
2. the container builds successfully from the digest-pinned base and fixed APT snapshot;
3. `.orun/evidence/container-provenance/` contains the image identity, Containerfile hash, package manifest and tool versions;
4. the evidence artifact is uploaded and retrievable alongside the image checksum;
5. a subsequent build can identify the same base digest and package manifest when inputs are unchanged.


## Debian snapshot transport and package trust

The pinned Debian snapshot is accessed over HTTP during the minimal base-container bootstrap. Debian's archive security model authenticates the signed Release metadata and package hashes independently of the transport; the source stanzas explicitly pin `Signed-By: /usr/share/keyrings/debian-archive-keyring.pgp`, and APT signature verification remains enabled. This avoids requiring a CA bundle before the first package installation. The build dependency list installs `ca-certificates` from that authenticated snapshot so subsequent HTTPS source/tool downloads inside the build container have the normal system trust store.

The preflight fetches the exact pinned snapshot Release files and verifies that the upstream Containerfile patch selects the same immutable timestamp for Debian, updates and security. It also rejects APT trust bypasses such as `trusted=yes`, `AllowUnauthenticated` or `AllowInsecureRepositories`. Do not revert to HTTPS for the bootstrap unless the minimal image is independently provisioned with a verified CA bundle; do not disable TLS verification or APT signature checks.

## Mandatory image build and reuse policy

**Default rule: do not build or rebuild the Redox operating-system image.** A new full image build is permitted only when the task explicitly requires a changed guest OS image, such as a change to the pinned Redox source/configuration, kernel, base-container/toolchain, OS-level patch or image composition. A task involving Ọ̀run host code, SFTP application code, package recipes, tests, documentation, CI, website content or workflow maintenance does not by itself authorise a full OS rebuild.

Enforcement:

- `.github/workflows/build-redox.yml` is `workflow_dispatch` only. It has no `push`, `pull_request`, schedule or `workflow_run` trigger. Every dispatch requires a task-specific `build_reason`; the operator must deliberately choose to run it. The workflow passes this reason to `build.sh`, which refuses to run if `ORUN_BUILD_REASON` is absent and records the accepted value as `build_authorization_reason` in `run.env` and in the workflow summary.
- Boot and guest acceptance workflows may run after an explicitly dispatched successful image build, or by explicit manual dispatch. Ordinary source pushes cannot start them.
- Guest acceptance resolves the latest successful, unexpired image artifact whose Redox configuration and pinned kernel ABI match the current checkout. It downloads that image and verifies its SHA-256 against the build evidence before booting or modifying a test copy.
- The canonical image is the `redox-x86_64-desktop-<build-run-id>` workflow artifact, retained for 30 days. Build evidence is retained separately. Consumers must use the resolver and checksum verification; they must not invoke `scripts/redox/build.sh` or `make all`.
- The resumable Actions cache is for Redox source/build-tool state and package compilation only. It is not authority to rebuild the OS. Guest jobs may restore it to build the Ọ̀run SFTP package; they must use the published disk-image artifact as their guest base.
- If no compatible, unexpired image artifact exists, acceptance must fail with a clear missing-image diagnostic. It must not silently fall back to a full OS build. A new image requires a separate, explicit Build Redox dispatch with a stated reason.
- A failed QEMU or SFTP test is not grounds to rebuild the OS. Re-run the test against the same image unless the failure is demonstrated to arise from an OS-image defect and the task explicitly authorises an image change.

Basic CI statically enforces the absence of push triggers on the image-build and guest-acceptance workflows, the required build reason, the artifact-download path and the prohibition on invoking the full image-build script from guest workflows. This is a release-control rule, not merely a performance preference.


## Verified image and provenance findings — 2026-12-19

Build Redox [#50477156823](https://github.com/zharia/orun/actions/runs/50477156823) completed successfully in 483 seconds and published the x86_64 desktop image (681,574,400 bytes). Its recorded Redox source revision is `099f7e44f8a2c97f491c6de1acb9621e9c9db035`; its kernel source revision is `24b4775f12f23b2fe3b86c31085fa1cc8edec52a`; its image SHA-256 is `701dfc4e53060287d5362902577bb581e6349c2ba3c5d9dad54e40ee741da374`. The image and checksum were downloaded and independently verified by Boot Verification [#50483152360](https://github.com/zharia/orun/actions/runs/50483152360).

**Evidence shortcoming discovered:** the uploaded build artifact contains `run.env`, `image.sha256`, `build.log`, `source-revision.txt`, `nested-checkouts.tsv` and `git-submodules.txt`, but it does not contain `capture-status.txt`, `recipe-and-lockfile-sha256.txt` or `container-manifest.txt`. The nested checkout collector encountered root-owned Git working trees created inside Podman; its unguarded `git status` caused the pipeline to exit before the package inventory stage. The old build script swallowed that best-effort collector exit, so the image succeeded while the provenance artifact silently lacked the manifest.

The collector is corrected to use read-only `git -c safe.directory=<exact-checkout>` operations, create the status file before collection, tolerate unavailable submodule metadata, always emit recipe/lock hashes and record a failed package-manifest capture explicitly. The package manifest is required to be non-empty. Basic CI now runs a synthetic nested-Git/Podman fixture that checks credential redaction, source revisions, image identity, package versions, toolchain output and capture status. This correction does not alter Redox source, kernel, image composition or the existing disk image.

The current image will not be rebuilt merely to regenerate missing metadata. The corrected collector's real-container output remains unverified until a future task explicitly authorises a new image build. TD-010 therefore remains partially open. The provider-managed GitHub runner and a unified transitive cookbook source SBOM also remain residual provenance limitations.

The same successful image build restored a compatible cache archive of 14,877,738,546 bytes and saved a new archive of 14,878,510,430 bytes. The build evidence says `container_image_reused=false`: the source/build cache was restored, but the Redox OCI build container itself was recreated. Guest acceptance uses the separately published disk-image artifact and does not invoke the OS build.


## Publication gate

A successful image build is not publishable unless the provenance collector exits successfully and produces the required container package manifest, source/recipe/lockfile inventory, and capture-status records. `scripts/redox/build.sh` enforces this: collector failure after a successful `make all` fails the build before the image can be published. Failed builds still attempt best-effort provenance capture so diagnostic evidence is retained. This guard does not authorise a new image build; it applies only when a future task explicitly requires one.


### Guest cache availability

The Build Redox producer successfully restored and saved a 14.8 GB compressed cache archive, but WS-10 guest run [#50482122384](https://github.com/zharia/orun/actions/runs/50482122384) reported `Cache not found` for its exact and prefix keys. The archive is above the nominal 10 GB Actions cache allowance and is not reliably available to consumers. Both the initial guest run [#50482122384](https://github.com/zharia/orun/actions/runs/50482122384) and the 120-minute retry [#50484386552](https://github.com/zharia/orun/actions/runs/50484386552) reported a cache miss. The guest therefore has to bootstrap package-build dependencies from the pinned Redox source; this is distinct from the disk image, which it downloads and verifies as a published artifact. Cache compaction and a verified consumer hit are tracked as TD-012. No OS rebuild is permitted as a cache-recovery mechanism.


The producer's cache manifest has now been narrowed to exclude pinned `recipes/**/source` checkouts while retaining compiled target state, and its diagnostics report top-level and per-recipe source/target sizes. Basic CI verifies that restore and save use the same exclusions. This is a prospective mitigation only: the current guest consumer still has no demonstrated cache hit, and the reduced archive size can be confirmed only on a future explicitly authorised image build. The existing disk image remains reusable independently of this source/build cache.


## Cache boundaries and reuse

The reusable source/build cache is not the Redox OS image. It retains compiled Cookbook/toolchain outputs needed to build Ọ̀run packages, while excluding recipe source checkouts, mutable sccache contents (while retaining the `build/podman` container `/root` toolchain home), and the final disk image. The image is published as its own immutable artifact with SHA-256 and kernel provenance. Guest acceptance resolves, downloads and verifies that artifact independently of the source/build cache.

Build Redox and the WS-10 guest consumer share an identical cache path manifest. The guest consumer may seed a cache after a successful SFTP package build; a cache miss only affects package compilation time. It must never fall back to a full OS image build. The cache remains unverified until the workflow reports a real restored key and its matched-key/size evidence.
