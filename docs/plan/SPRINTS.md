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
| S02 | Reproducible boot | Pinned Redox/QEMU golden path and diagnostics | Planned |
| S03 | Operational machine | Unattended terminal-first operation and persistence baseline | Planned |
| S04 | Identity and lifecycle | Machine identity and tested lifecycle operations | Planned |

Add dated records under docs/plan/sprints/ when actually scheduled. Do not fabricate dates or completion status.
