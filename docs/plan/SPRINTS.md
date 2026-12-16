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
| S00 | Repository inception | Charter, policies, ontology, planning and Nix scaffold | In progress |
| S01 | Architecture baseline | Machine/host/runtime model, lifecycle and state boundaries, threat model | Planned |
| S02 | Running Redox OS golden path | Reproducibly obtain/build, boot and operate Redox under QEMU; capture provenance and evidence | Active — pinned image built; QEMU userspace and restart-persistence verification pending |
| S03 | Ọ̀run machine foundation | Define machine identity, lifecycle and authoritative state boundaries on top of the running guest | Planned |
| S04 | Persistence and recovery | Demonstrate controlled stop/restart and recovery of authoritative machine state | Planned |

Add dated records under docs/plan/sprints/ when actually scheduled. Do not fabricate dates or completion status.
