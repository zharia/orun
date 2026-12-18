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
| TD-010 | Redox build inputs are not yet fully hermetic | A pinned source revision alone does not guarantee a reproducible image | Pin container digest and package/toolchain inputs; evaluate source-built cookbook path and mirror provenance | Open |\n| TD-011 | Live Redox SFTP guest acceptance not yet demonstrated | Host-level tests do not prove Redox-side package installation, SSH authentication, scheme registration or filesystem semantics | Run the main-branch guest acceptance workflow and inspect its console, OpenSSH and package-repository evidence; fix any protocol or filesystem defects before closure | In progress — run [#50272237547](https://github.com/zharia/orun/actions/runs/50272237547) passed pinned source preparation, native package compilation and signed repository publication, then failed host OpenSSH directory enumeration. The host test exposed an incorrect `LIBSSH2_ERROR_FILE` constant: it was set to -31 (SFTP protocol error), while ssh2-rs `File::readdir` returns `Session(-16)` for normal EOF. The constant and match are corrected. Host acceptance [#50307885422](https://github.com/zharia/orun/actions/runs/50307885422) passed the complete OpenSSH contract, Redox cross-compilation and daemon configuration/secret tests; live guest acceptance run [#50307885305](https://github.com/zharia/orun/actions/runs/50307885305) is running; cache restoration is in progress and guest acceptance remains unproven. The 30-minute workflow bound remains |

Each entry should have evidence, impact, workstream, proposed resolution and status. Close only when the underlying risk is resolved, not merely documented.
