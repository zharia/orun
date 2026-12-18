# Technical debt and unresolved engineering questions

This register includes deliberate deferrals and gaps. It is not a defect list for code that does not yet exist.

| ID | Item | Impact | Planned resolution | Status |
|---|---|---|---|---|
| TD-001 | Project licence and governance undecided | External contributions and redistribution ambiguous | ADR and licence review before external contributions | Open |
| TD-002 | Machine identity format and key custody undefined | Identity continuity/recovery cannot be safely implemented | Threat model and identity specification | Open |
| TD-003 | State boundaries not specified | Snapshot and migration correctness cannot be established | State taxonomy and persistence specification | Open |
| TD-004 | Host compatibility model undefined | Transfer target eligibility uncertain | Compatibility profile specification | Open |
| TD-005 | Threat model not written | Security requirements incomplete | Complete before remote transfer/decentralised control | Open |
| TD-006 | Redox/QEMU guest userspace and persistence not yet demonstrated | M1 remains incomplete; an image build does not prove a usable guest | Execute the separate QEMU boot verifier, inspect console/evidence and repeat from a clean supported environment | In progress — pinned x86-64 desktop image built successfully; rootless Podman/FUSE prerequisites validated; QEMU console and restart-persistence verifier implemented, execution pending |
| TD-007 | Migration transaction and split-brain prevention undefined | Duplicate or lost authoritative state | Transfer protocol and failure-state model | Open |
| TD-008 | Nix shell is a baseline, not a verified Redox toolchain | Target dependencies may be missing | Validate against actual build workflow | Open |
| TD-009 | Unicode brand may not be supported by every tool | Inconsistent display/identifiers | Use Ọ̀run in prose and ASCII orun in technical identifiers | Accepted constraint |
| TD-010 | Redox build inputs are not yet fully hermetic | A pinned source revision alone does not guarantee a reproducible image | Pin container digest and package/toolchain inputs; evaluate source-built cookbook path and mirror provenance | Open |\n| TD-011 | Live Redox SFTP guest acceptance not yet demonstrated | Host-level tests do not prove Redox-side package installation, SSH authentication, scheme registration or filesystem semantics | Run the main-branch guest acceptance workflow and inspect its console, OpenSSH and package-repository evidence; fix any protocol or filesystem defects before closure | In progress — the earlier harness defects (missing `--repo-url` and root-owned evidence) were corrected. Run [#50041848912](https://github.com/zharia/orun/actions/runs/50041848912) failed in the old workflow revision because the restored cache lacked `.cache/redox/.git`; all package and guest steps were skipped. Current workflow code treats this as a cache miss and fetches the pinned source, but its 30-minute timeout may be insufficient for a cold toolchain bootstrap. No subsequent live-guest pass is recorded; do not mark accepted |

Each entry should have evidence, impact, workstream, proposed resolution and status. Close only when the underlying risk is resolved, not merely documented.
