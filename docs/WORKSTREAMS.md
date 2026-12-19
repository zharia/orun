# Workstreams

The workstreams organise delivery. Their current status is evidence-based; detailed run history belongs in [Execution status](EXECUTION_STATUS.md), unresolved risks in the [technical-debt register](technical-debt/REGISTER.md), and capability gates in [Milestones](plan/MILESTONES.md).

| ID | Workstream | Scope | Current state |
|---|---|---|---|
| WS-01 | Foundations & reproducibility | Toolchains, QEMU, Redox image provenance, build/run evidence | M1 hosted golden path accepted; clean local-host reproduction and complete provenance capture remain open. |
| WS-02 | Machine model & identity | Identity, ownership, lifecycle, ontology | Specifications drafted; authority/key-custody decisions and implementation remain open. |
| WS-03 | Runtime & host integration | QEMU, host adapters, resource admission | QEMU golden path accepted; later host-admission/lifecycle capabilities remain planned. |
| WS-04 | State & persistence | State taxonomy, snapshots, storage, restore | Specification drafted; architecture review, implementation and recovery proof remain open. |
| WS-05 | Transfer & decentralisation | Trust, discovery, placement, migration | Restart-based migration and decentralised placement remain planned; design decisions and implementation evidence required. |
| WS-06 | Seats & devices | Terminal/GUI attachment, input/output, devices | Planned; seat ownership must remain independent of machine identity. |
| WS-07 | Security & assurance | Threat models, authorisation, isolation, tests | Threat model and controls documented; owner/security review and residual-risk disposition remain open. |
| WS-08 | Operations & observability | Logs, diagnostics, metrics, runbooks | CI evidence and diagnostic collection are in place; provenance gaps and operational hardening remain open. |
| WS-09 | Documentation & governance | Specifications, ADRs, ontology, policies, licence | Core documentation is maintained; licence/contribution governance still requires owner approval. |
| WS-10 | Redox SFTP client scheme | Mount remote SFTP filesystems locally through Redox's native scheme interface | **Live guest acceptance passed** [#50527179252](https://github.com/zharia/orun/actions/runs/50527179252): 22/22 checks, including absolute/relative rename and readback. Final package-pin host acceptance passed [#50528342641](https://github.com/zharia/orun/actions/runs/50528342641); Basic Testing passed [#50528342649](https://github.com/zharia/orun/actions/runs/50528342649).

## Coordination and operating boundaries

- Every issue identifies one primary workstream and milestone. Cross-workstream dependencies are explicit.
- Security and documentation are cross-cutting responsibilities. A draft specification is not an approved decision or an implemented capability.
- Workstream status is one of proposed, active, blocked or complete. Close only against the workstream's acceptance evidence.
- The current detailed status is [docs/EXECUTION_STATUS.md](EXECUTION_STATUS.md); do not append another historical narrative here.

## WS-10 — outbound SFTP client scheme

WS-10 is tracked in [issue #5](https://github.com/zharia/orun/issues/5). Its architecture and acceptance contract are in [the Redox SFTP client scheme specification](specifications/storage/REDOX_SFTP_CLIENT_SCHEME.md).

The product boundary is strict: Redox applications access remote SFTP filesystems through a local Redox scheme. It MUST NOT provide an SFTP server, accept inbound SFTP sessions, or expose a local filesystem to remote clients. SFTP is optional and MUST NOT become a prerequisite for the Redox boot golden path.

Live guest acceptance passed in [run #50527179252](https://github.com/zharia/orun/actions/runs/50527179252): all 22 guest checks passed on the unchanged checksum-verified image, including both absolute and relative rename/readback paths, package integrity verification, host-key rejection, authentication and confinement. The host OpenSSH protocol stage also passed. The last host acceptance run against the refreshed source pin is [#50528342641](https://github.com/zharia/orun/actions/runs/50528342641); Basic Testing passed [#50528342649](https://github.com/zharia/orun/actions/runs/50528342649).

### Implemented and accepted on the host

- Production transport uses blocking libssh2 through Rust `ssh2` bindings and the synchronous `RemoteFileSystem` boundary.
- Host-key pinning, protected password-file handling, path confinement, symlink checks and POSIX-like filesystem operations are implemented.
- Host OpenSSH protocol tests cover authentication, host-key rejection, file/directory operations and failure handling.
- Short writes are returned rather than replayed; ambiguous transport failures do not retry a possibly partial non-idempotent write.
- The initial profile lifecycle is single-session. Terminal transport loss leaves handles unusable; recovery requires daemon restart. In-process reconnect is deferred.
- Host adapter, daemon configuration/secrets, Cookbook patch validation and Redox-target cross-compilation passed in [WS-10 host acceptance #50499771925](https://github.com/zharia/orun/actions/runs/50499771925), [#50500625576](https://github.com/zharia/orun/actions/runs/50500625576) and refreshed acceptance [#50520901349](https://github.com/zharia/orun/actions/runs/50520901349). The refreshed run includes the descriptor-based Frename implementation. Basic Testing [#50502561012](https://github.com/zharia/orun/actions/runs/50502561012) and Integration Testing [#50502457569](https://github.com/zharia/orun/actions/runs/50502457569) passed the compact-cache and signing-key exclusion/migration checks.

### Live guest acceptance — accepted

The full guest acceptance passed in [#50527179252](https://github.com/zharia/orun/actions/runs/50527179252): 22/22 checks, zero failures. The machine-readable result and preserved evidence bundle verify package repository/signature and installed-package BLAKE3, wrong-host-key rejection, password authentication, scheme registration, directory listing, symlink confinement and dangling-link handling, stat/lstat, host-to-guest read/write, absolute and relative rename with readback/source-removal assertions, truncate, append ordering, unlink, mkdir and rmdir.

The accepted image [#50477156823](https://github.com/zharia/orun/actions/runs/50477156823) was reused unchanged: SHA-256 `701dfc4e53060287d5362902577bb581e6349c2ba3c5d9dad54e40ee741da374`, kernel `24b4775f12f23b2fe3b86c31085fa1cc8edec52a`. No OS rebuild.

The failures that led to the fix were adapter path-capability assumptions, not SFTP backend rename semantics. Existing directories opened with zero access-mode bits are read-only; `O_STAT` dirfds are accepted only when metadata identifies a directory; harmless `.` components normalize to the current directory; `..` remains rejected. Shared resolver coverage spans `openat`, `unlinkat` and `frenameat`, with positive and negative tests.

The package source pin is `3bfb538851e21a7b264b95c893e79ac301365944`. Basic [#50528949530](https://github.com/zharia/orun/actions/runs/50528949530), Engineering acceptance [#50528949490](https://github.com/zharia/orun/actions/runs/50528949490), Integration Testing [#50528949555](https://github.com/zharia/orun/actions/runs/50528949555) and host acceptance [#50528949502](https://github.com/zharia/orun/actions/runs/50528949502) all passed on promoted `main`. A second main-branch guest run [#50528621057](https://github.com/zharia/orun/actions/runs/50528621057) is still building/publishing the package; the accepted 22-check guest run above already establishes WS-10 exit criteria.

### Cache hand-off

The first compact-cache migration [#50509069762](https://github.com/zharia/orun/actions/runs/50509069762) restored the legacy broad cache, removed package-signing key files, saved a ~2.9 GB compact archive and purged one legacy broad entry. Guest [#50509361411](https://github.com/zharia/orun/actions/runs/50509361411) restored it by migration restore key (~7.8 GB uncompressed), not an exact hit.

The follow-up audit found two causes of repeated bootstrap: the compact key included `github.sha`, and the host-side Podman image store was outside the cached `/root` mount. The guest workflow now uses a v2 cache key derived from the Redox configuration, build scripts, Cookbook recipes/patches and Cargo lockfiles, so ordinary source/documentation commits no longer invalidate it. It retains the old compact prefix as a one-time restore fallback. The `redox-base` OCI image is exported as a checksummed archive under `.cache/redox/build/podman/`, restored only after Podman is installed, and included in the same compact manifest. The manifest continues to exclude signing keys, sccache, package repository output and `harddrive.img`. This OCI image is a package-build container, not the Redox OS disk image.

The guest workflow downloads the existing compatible Redox image, verifies its SHA-256 and kernel provenance, and only updates/tests the SFTP package in the disposable guest. It does not invoke `scripts/redox/build.sh`; the separate Build Redox workflow remains manual-dispatch-only. The v2 seed run [#50530619615](https://github.com/zharia/orun/actions/runs/50530619615) has passed cache restoration, prerequisite installation, base-image resolution and checksum/kernel verification; its SFTP package/dependency build is still in progress. The superseded SHA-keyed run [#50528621057](https://github.com/zharia/orun/actions/runs/50528621057) was cancelled. Basic [#50530619530](https://github.com/zharia/orun/actions/runs/50530619530) and Integration [#50530619512](https://github.com/zharia/orun/actions/runs/50530619512) passed. TD-012 stays open until this run saves the v2 cache and a subsequent run proves `cache-hit=true` for the exact same fingerprint.

## Cross-workstream dependencies

- M0 owner/security decisions gate governance and residual-risk acceptance across WS-07/WS-09.
- M2 identity/lifecycle depends on WS-02/WS-03/WS-07.
- M3 persistence/recovery depends on WS-04/WS-07/WS-08.
- M4 restart-based migration depends on WS-03/WS-04/WS-05/WS-07.
- M5 detachable seats depend on WS-06 and stable identity from WS-02.
- M6 decentralised placement depends on WS-05/WS-07/WS-08.
- M7 live-migration research depends on WS-03/WS-04/WS-05/WS-07 and requires a go/no-go decision before implementation.


### TD-013 — package signing key and repository trust

Historical broad Redox Actions caches included `.cache/redox/build/id_ed25519.toml`, the Cookbook's private `pkgar` signing key. Treat cached copies as potentially exposed. Build Redox and legacy manual cache manifests now exclude the private and public key files and use the `redox-build-v2-` namespace. The one-time guest migration deletes the key files immediately after restoring the old broad cache, then purges the old `ws10-redox-build-` and `redox-build-Linux-` cache entries. Basic Testing [#50502561012](https://github.com/zharia/orun/actions/runs/50502561012) and Integration Testing [#50502457569](https://github.com/zharia/orun/actions/runs/50502457569) passed the static checks; initial purge [#50503235919](https://github.com/zharia/orun/actions/runs/50503235919) succeeded and found zero matching legacy cache entries. The active old guest run may still create one more; the workflow-run migration will compact and purge it on completion. Owner/security review must decide whether the public trust root embedded in the accepted image needs rotation. The current guest harness fetches the remote repository public key from the same host-only HTTP origin as the packages; this is test-only TOFU, not a production trust model. See [issue #8](https://github.com/zharia/orun/issues/8).
\n\nGuest [#50519550293](https://github.com/zharia/orun/actions/runs/50519550293) proved the corrected package metadata parsing and local signed-repository cURL update path, then reached live filesystem acceptance. It logged wrong-host-key rejection. The remaining failures were narrowed to: `ls -ld` attempting readlink after lstat (test now uses `test -L`); remote `mv` not reaching the path-based `frenameat` handler (descriptor-based `frename` has now been implemented and unit-tested); and mkdir returning EINVAL (explicit backend diagnostics have been added). Corrected guest [#50520925226](https://github.com/zharia/orun/actions/runs/50520925226) is running against package source pin `c7cd05f9cf0a9290800aad37ee771e11ea99d425`; host adapter/transport acceptance [#50520901349](https://github.com/zharia/orun/actions/runs/50520901349) is also running. Basic Testing [#50520955127](https://github.com/zharia/orun/actions/runs/50520955127) passed. No OS rebuild.
### WS-10 workflow decomposition — package publication boundary

The first refactoring boundary is now executable independently: `scripts/redox/build-sftp-package-repository.sh` consumes the prepared, pinned Cookbook checkout and produces a validated, signed package-repository directory. It owns the package-container reuse/bootstrap decision, recursive SFTP package build, repository-index and archive completeness checks, checksum manifest generation and artifact staging. The GitHub workflow now delegates that stage to the script rather than embedding its implementation in a large YAML step. The existing later steps still verify patched libssh2 provenance and preserve the cache; the guest disk image remains a separate downloaded, checksum- and kernel-verified immutable artifact. The script never invokes the OS image builder or writes `harddrive.img`.

This was the first independently runnable seam. Host acceptance and the package/guest artifact boundary are now also implemented: host transport acceptance runs independently; package-repository publishes the signed repository; guest-sftp downloads and verifies that artifact, then boots the existing compatible image on its own runner with a separately provisioned SSH fixture. The remaining decomposition target is diagnostics/evidence aggregation. Basic CI guards the stage scripts, job dependency, artifact hand-off, checksums and non-OS-build invariant. Live validation of the new producer/consumer job graph is pending.


### WS-10 workflow decomposition — independent host acceptance boundary

Host OpenSSH transport acceptance is now a separate host-sftp job. Its fixture lifecycle is encapsulated in scripts/redox/start-ws10-host-sftp-fixture.sh; the job provisions its own chroot, credentials and ephemeral host keys, executes the manifest-defined host-integration stage, normalises protocol diagnostics and uploads evidence independently. It runs concurrently with package publication and shares no runner-local processes or secrets with the package or guest jobs. The guest job no longer provisions or executes host acceptance. The signed package repository is now produced by package-repository and consumed by the dependent guest-sftp job through a run-scoped artifact hand-off. No guest image rebuild or mutation was introduced by this refactor.


### WS-10 workflow decomposition — package/guest artifact boundary

The package build/publication and Redox guest acceptance now execute as separate jobs. `package-repository` owns the pinned Cookbook checkout, package build container/cache, recursive SFTP package build, repository validation, checksum manifest and signed repository artifact. `guest-sftp` depends on that job and downloads the run-scoped repository artifact, verifies every manifest entry, independently resolves/downloads the already-published compatible Redox disk image and checks its SHA-256/kernel provenance before boot. The guest job provisions its own chrooted OpenSSH fixture (the host-acceptance runner is not shared), serves the repository, runs QEMU acceptance and uploads guest evidence. It uses a minimal guest-runtime dependency installer rather than restoring/building the Cookbook toolchain. Package-build diagnostics are uploaded separately. Host acceptance remains concurrent with package publication; guest acceptance starts only after the repository artifact exists. No OS build or guest-image mutation was added.


### WS-10 workflow decomposition — run-level evidence boundary

The fourth boundary is implemented: a dedicated evidence job downloads the host, package-build and guest-runtime artifacts, records each stage's outcome, consolidates the files using the common redacting collector, and publishes a run-level manifest/summary artifact. Missing upstream artifacts are recorded without suppressing aggregation. Basic CI exercises the aggregator with synthetic fixtures, including bearer-token redaction and binary capture preservation. The complete live job graph and consolidated artifact still require an Actions run. The accepted Redox image remains immutable; no OS rebuild.
