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
| S02 | Running Redox OS golden path | Reproducibly obtain/build, boot and operate Redox under QEMU; capture provenance and evidence | Active — the installer GUI workspace defect is corrected. Build #50415412713 remains active from a cold cache; the compact-cache policy is implemented and consolidated pinned-container/provenance build #50423253019 is pending behind it with a 300-minute timeout. The prior cache archive was 11.8 GB, above GitHub's default 10 GB allowance; the cache now excludes the OCI base archive, final disk image, host Cargo registries and sccache, with Build Redox as the sole writer. Basic #50423582081, Integration #50423286815 and WS-10 host acceptance #50423252900 passed; Engineering acceptance #50423582104 passed. QEMU userspace and restart-persistence acceptance remain pending. See [execution status](../EXECUTION_STATUS.md). |
| S03 | Ọ̀run machine foundation | Define machine identity, lifecycle and authoritative state boundaries on top of the running guest | Planned |
| S04 | Persistence and recovery | Demonstrate controlled stop/restart and recovery of authoritative machine state | Planned |

Add dated records under docs/plan/sprints/ when actually scheduled. Do not fabricate dates or completion status.


## Execution update — 2026-12-19 00:35 UTC

The previous Redox cache upload was 11,815,989,905 bytes, above GitHub's default 10 GB repository allowance; the next run missed the cache. The cache now excludes the base OCI archive, final disk image, host Cargo registries and sccache. Build Redox is the only writer; WS-10 guest workflows use the canonical broad restore prefix. The compact cache has not yet been measured/restored, so this is a mitigation awaiting verification, not a closed issue. The public website browser gate caught an initial navigation `aria-expanded` initialisation defect; the layout now binds initial and swapped DOM, and Pages run #50419148458 is exercising the correction. See [execution status](../EXECUTION_STATUS.md).


## Website QA and photo-credit closure — 2026-12-19

Pages run #50419376475 passed the browser gate and deployed successfully; its desktop/mobile screenshot set was inspected. The homepage, Why and security-operations photo credits are now verified and displayed adjacent to their imagery. The Why-page parallax image was replaced with a source-verified photograph, and the expanded browser suite checks image loading, credits, reduced-motion page fade and mobile navigation. The expanded Pages run #50420799641 passed, deployed the final site and uploaded ten screenshots; the artifact was inspected and manual visual acceptance is complete.
