# Redox build provenance specification

**Status:** Implemented in the build workflow; end-to-end evidence verification pending the next image build.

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

- `.github/workflows/build-redox.yml` is `workflow_dispatch` only. It has no `push`, `pull_request`, schedule or `workflow_run` trigger. Every dispatch requires a task-specific `build_reason`; the operator must deliberately choose to run it.
- Boot and guest acceptance workflows may run after an explicitly dispatched successful image build, or by explicit manual dispatch. Ordinary source pushes cannot start them.
- Guest acceptance resolves the latest successful, unexpired image artifact whose Redox configuration and pinned kernel ABI match the current checkout. It downloads that image and verifies its SHA-256 against the build evidence before booting or modifying a test copy.
- The canonical image is the `redox-x86_64-desktop-<build-run-id>` workflow artifact, retained for 30 days. Build evidence is retained separately. Consumers must use the resolver and checksum verification; they must not invoke `scripts/redox/build.sh` or `make all`.
- The resumable Actions cache is for Redox source/build-tool state and package compilation only. It is not authority to rebuild the OS. Guest jobs may restore it to build the Ọ̀run SFTP package; they must use the published disk-image artifact as their guest base.
- If no compatible, unexpired image artifact exists, acceptance must fail with a clear missing-image diagnostic. It must not silently fall back to a full OS build. A new image requires a separate, explicit Build Redox dispatch with a stated reason.
- A failed QEMU or SFTP test is not grounds to rebuild the OS. Re-run the test against the same image unless the failure is demonstrated to arise from an OS-image defect and the task explicitly authorises an image change.

Basic CI statically enforces the absence of push triggers on the image-build and guest-acceptance workflows, the required build reason, the artifact-download path and the prohibition on invoking the full image-build script from guest workflows. This is a release-control rule, not merely a performance preference.
