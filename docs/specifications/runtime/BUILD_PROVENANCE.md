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
- provenance artifacts have finite retention (build evidence 14 days; disk image 7 days).

These remaining limitations must not be described as a fully hermetic or reproducible build. The current mitigation closes the mutable Debian base-tag and unrecorded container-package-manifest gaps; complete host-runner and transitive-source provenance remains tracked in TD-010.

## Acceptance

TD-010 can be reduced only after a successful Build Redox run demonstrates:

1. the patch preflight passes against the pinned Redox commit;
2. the container builds successfully from the digest-pinned base and fixed APT snapshot;
3. `.orun/evidence/container-provenance/` contains the image identity, Containerfile hash, package manifest and tool versions;
4. the evidence artifact is uploaded and retrievable alongside the image checksum;
5. a subsequent build can identify the same base digest and package manifest when inputs are unchanged.


## Host TLS trust input

The upstream Podman build now receives the runner's `/etc/ssl/certs` directory as a read-only build volume through patch `0006-mount-host-ca-bundle.patch`. This is required because the Debian snapshot TLS endpoint was not trusted from inside the minimal pinned Debian base image in hosted CI. TLS verification remains enabled; APT repository signatures continue to be checked using the pinned Debian archive keyring. The patch is applied to both build-time and runtime Podman volume definitions so the same trust store is available when package tooling runs inside the container. The patch SHA-256 is recorded in `run.env`, and the base-image cache is invalidated when the patch changes.

This closes the immediate certificate-chain availability defect but introduces an explicit provider trust input. The host CA bundle is currently identified by the runner image version, not by a captured bundle digest. A successful build must record a SHA-256 of `/etc/ssl/certs/ca-certificates.crt` (or the actual host bundle used) and include it in the build fingerprint/evidence before this provenance dimension can be considered fully attributable. Do not disable TLS verification or use APT's insecure-repository options as a workaround.
