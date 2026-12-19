# Sprint planning and records

## Cadence
Two weeks is the initial planning default, not a commitment to ship regardless of evidence.

## Sprint plan
Record sprint ID and dates (or unscheduled status), target milestone, primary outcome, selected issues/workstreams, dependencies, risks, exclusions, acceptance criteria and validation commands.

## Sprint review
Record completed outcomes with commit/issue/test links; incomplete work and reasons; regressions and new debt; milestone status against exit criteria; and the next objective. Do not silently roll unfinished work into a claimed success.

## Initial sequence
| Sprint | Focus | Intended outcome | Status |
|---|---|---|---|
| S00 | Repository inception | Charter, policies, ontology, planning and initial development scaffold | Complete — repository structure, policies, planning and initial platform baseline are established |
| S01 | Architecture baseline | Machine/host/runtime model, lifecycle and state boundaries, threat model | Active — ADR-0001/0002 accepted; threat model and baseline specifications drafted; owner/security review and licence approval remain open |
| S02 | Running Redox OS golden path | Reproducibly obtain/build, boot and operate Redox under QEMU; capture provenance and evidence | **Golden-path acceptance passed; provenance residual remains open.** Build #50477156823 produced the pinned image; Boot Verification #50483152360 passed login, ordinary commands, filesystem write/read and persistence across QEMU restart. Build cache restore/save succeeded in the producer, but the guest consumer reported a cache miss; TD-012 tracks a smaller reusable cache. The uploaded build evidence lacked the package manifest because the previous nested-Git collector aborted; the collector and fixture are corrected, but no OS rebuild is authorised merely to regenerate provenance. See [execution status](../EXECUTION_STATUS.md). |
| S03 | Ọ̀run machine foundation | Define machine identity, lifecycle and authoritative state boundaries on top of the running guest | Planned |
| S04 | Persistence and recovery | Demonstrate controlled stop/restart and recovery of authoritative machine state | Planned |

Add dated records under docs/plan/sprints/ when actually scheduled. Do not fabricate dates or completion status.


## Execution update — 2026-12-19 00:35 UTC

The previous Redox cache upload was 11,815,989,905 bytes, above GitHub's default 10 GB repository allowance; the next run missed the cache. The cache now excludes the base OCI archive, final disk image, host Cargo registries and sccache. Build Redox is the only writer; WS-10 guest workflows use the canonical broad restore prefix. The compact cache has not yet been measured/restored, so this is a mitigation awaiting verification, not a closed issue. The public website browser gate caught an initial navigation `aria-expanded` initialisation defect; the layout now binds initial and swapped DOM, and Pages run #50419148458 is exercising the correction. See [execution status](../EXECUTION_STATUS.md).


## Website QA and photo-credit closure — 2026-12-19

Pages run #50419376475 passed the browser gate and deployed successfully; its desktop/mobile screenshot set was inspected. The homepage, Why and security-operations photo credits are now verified and displayed adjacent to their imagery. The Why-page parallax image was replaced with a source-verified photograph, and the expanded browser suite checks image loading, credits, reduced-motion page fade and mobile navigation. The expanded Pages run #50420799641 passed, deployed the final site and uploaded ten screenshots; the artifact was inspected and manual visual acceptance is complete.


## Execution update — 2026-12-19 11:50 UTC (historical snapshot)

Sprint S02's Redox/QEMU acceptance gate is complete: Build Redox #50477156823 and independent Boot Verification #50483152360 prove a running userspace and restart persistence. TD-010 remains a separate provenance residual because the build artifact omitted the package manifest; the collector correction is under Basic CI and will be exercised on a future explicitly authorised image build. WS-10 live guest acceptance remains active in #50482122384 and is not complete until the full filesystem/security matrix passes. The image rebuild prohibition is normative: ordinary code, documentation, CI and test changes use the existing published image and never run the full OS build.


## Current execution reconciliation — 2026-12-19 12:10 UTC

- S02's hosted Redox/QEMU acceptance is complete. The existing image passed independent login, userspace, filesystem write/read and restart-persistence checks. No further image build is required for the remaining WS-10 work.
- The actual image package-manifest provenance defect remains under TD-010; the collector and synthetic regression fixture are corrected, but the baseline image is not rebuilt solely to regenerate metadata.
- WS-10 host acceptance passed. The first guest run timed out during prerequisite/package toolchain bootstrap. Sentinel rerun #50484386552 restores the cached source/build tree, verifies and consumes the published image, and has a 120-minute limit. Its package build and guest matrix remain unverified until the workflow finishes.
- S03–S06 remain future implementation work. Specifications and ADRs define constraints; they do not constitute implementation. M0 remains blocked on explicit owner licence and security-risk decisions.
