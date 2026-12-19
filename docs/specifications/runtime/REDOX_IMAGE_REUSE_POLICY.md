# Redox image build and reuse policy

**Normative rule:** Do not build or rebuild the Redox operating-system image unless the task explicitly requires a changed OS image.

## Grandfathered baseline image

The currently reused image from Build Redox run `50477156823` predates this manual-only enforcement and was produced by the former push-triggered workflow. It is retained as a read-only, checksum- and kernel-verified baseline for the current QEMU and WS-10 acceptance work. Its historical trigger is not precedent for future builds. Every image created after this policy takes effect must come from `workflow_dispatch` and carry a non-empty `build_authorization_reason` in its evidence. The underlying `scripts/redox/build.sh` independently refuses to run unless `ORUN_BUILD_REASON` is set, so bypassing the workflow does not bypass the authorisation gate.

## What does not authorise a rebuild

None of the following, alone, authorises a full Redox image build:

- changes to Ọ̀run host-side Rust code or SFTP client/daemon code;
- package recipe or package repository changes;
- unit, integration, QEMU, SFTP or acceptance-test changes;
- CI workflow, shell automation, documentation or website changes;
- a failed test, failed workflow, cache miss or a desire to obtain fresher CI evidence.

## What may authorise a rebuild

A new image may be built only where the requested task expressly requires an OS-image change: pinned Redox source/configuration, kernel, OS-level patch, base build-container/toolchain or guest image composition. The task must state that requirement. The operator must then manually dispatch **Build Redox** and supply its required `build_reason`.

## Image lifecycle

1. **One explicit producer:** `.github/workflows/build-redox.yml` is manual-dispatch-only. It has no push, pull-request, schedule or workflow-run trigger. A non-empty task-specific reason is mandatory.
2. **Canonical reusable image:** a successful build publishes `redox-x86_64-desktop-<run-id>` plus its provenance/checksum evidence. The image and corresponding build-evidence artifacts are both retained for 30 days and published together.
3. **Consumers do not build the OS:** boot and guest SFTP workflows resolve the latest successful, unexpired artifact compatible with the pinned Redox configuration and kernel ABI. They download the image and verify SHA-256 before use.
4. **Fail closed:** if no compatible artifact exists or its checksum/provenance is invalid, the consumer stops and reports the missing/incompatible image. It must not invoke the OS build as a fallback.
5. **Reuse on test failure:** rerun the failed acceptance job against the same image. Rebuild only if an OS-image defect is established and a task explicitly authorises that image change.
6. **Separate package compilation:** guest SFTP workflows may restore the resumable Redox source/toolchain cache to compile Ọ̀run's package and dependencies. That is not an OS-image build. They must not call `scripts/redox/build.sh` or `make all`.
7. **Explicit cached-image boot rerun:** `.github/workflows/redox-boot-verification.yml` may also be invoked by changing only `tests/redox/boot-verification-trigger`. Basic CI asserts this is its sole push path. This runs QEMU against the latest compatible published image; it cannot trigger the Build Redox workflow.
8. **Explicit cached-image WS-10 rerun:** `.github/workflows/ws10-redox-sftp-guest.yml` may also be invoked by changing only `tests/redox/ws10-guest-acceptance-trigger`. Basic CI asserts this is its sole push path. It may compile the SFTP package against the restored source/toolchain cache and test it in the published image, but cannot build the OS image.

## Enforcement

Basic CI statically checks that the image producer and guest workflows have no push trigger, that image builds require an explicit reason, that downstream verification downloads the published image, and that guest workflows do not invoke the full image-build command. These checks are mandatory regression guards.
