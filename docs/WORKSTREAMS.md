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
| WS-10 | Redox SFTP client scheme | Mount remote SFTP filesystems locally through Redox's native scheme interface | Host-side implementation and acceptance passed; live guest filesystem/security acceptance remains open. |

## Coordination and operating boundaries

- Every issue identifies one primary workstream and milestone. Cross-workstream dependencies are explicit.
- Security and documentation are cross-cutting responsibilities. A draft specification is not an approved decision or an implemented capability.
- Workstream status is one of proposed, active, blocked or complete. Close only against the workstream's acceptance evidence.
- The current detailed status is [docs/EXECUTION_STATUS.md](EXECUTION_STATUS.md); do not append another historical narrative here.

## WS-10 — outbound SFTP client scheme

WS-10 is tracked in [issue #5](https://github.com/zharia/orun/issues/5). Its architecture and acceptance contract are in [the Redox SFTP client scheme specification](specifications/storage/REDOX_SFTP_CLIENT_SCHEME.md).

The product boundary is strict: Redox applications access remote SFTP filesystems through a local Redox scheme. It MUST NOT provide an SFTP server, accept inbound SFTP sessions, or expose a local filesystem to remote clients. SFTP is optional and MUST NOT become a prerequisite for the Redox boot golden path.

### Implemented and accepted on the host

- Production transport uses blocking libssh2 through Rust `ssh2` bindings and the synchronous `RemoteFileSystem` boundary.
- Host-key pinning, protected password-file handling, path confinement, symlink checks and POSIX-like filesystem operations are implemented.
- Host OpenSSH protocol tests cover authentication, host-key rejection, file/directory operations and failure handling.
- Short writes are returned rather than replayed; ambiguous transport failures do not retry a possibly partial non-idempotent write.
- The initial profile lifecycle is single-session. Terminal transport loss leaves handles unusable; recovery requires daemon restart. In-process reconnect is deferred.
- Host adapter, daemon configuration/secrets, Cookbook patch validation and Redox-target cross-compilation passed in [WS-10 host acceptance #50499771925](https://github.com/zharia/orun/actions/runs/50499771925), [#50500625576](https://github.com/zharia/orun/actions/runs/50500625576) and refreshed acceptance [#50520901349](https://github.com/zharia/orun/actions/runs/50520901349). The refreshed run includes the descriptor-based Frename implementation. Basic Testing [#50502561012](https://github.com/zharia/orun/actions/runs/50502561012) and Integration Testing [#50502457569](https://github.com/zharia/orun/actions/runs/50502457569) passed the compact-cache and signing-key exclusion/migration checks.

### Live guest acceptance — open

The guest workflow reuses the accepted image [#50477156823](https://github.com/zharia/orun/actions/runs/50477156823); it MUST NOT build a new OS image. Guest [#50519550293](https://github.com/zharia/orun/actions/runs/50519550293) restored the compact cache, built/published the package, verified patched libssh2 flags, passed host OpenSSH transport acceptance and completed the local signed-repository package update path. The live scheme matrix then exposed filesystem operation failures; see Execution Status and issue #5.

The evidence shows that `pkg --yes remove orun-sftp-daemon` planned a reverse-dependency cascade across numerous desktop packages, encountered a DNS lookup failure while resolving the cascade, aborted its transaction, and nevertheless returned exit status zero. The subsequent package-list check correctly detected that the daemon remained installed. This is not an SFTP transport failure. Do not retry package removal: the daemon is part of the accepted image's dependency graph.

The verifier tests repository delivery against the existing guest package database. Guest [#50513377799](https://github.com/zharia/orun/actions/runs/50513377799) proved the default Ureq backend could fetch repository metadata but failed to fetch the `.pkgar` archive with `failed to lookup address information`; pkg-cli nevertheless returned zero after aborting. The next attempt used a disposable sysroot, but inspection of pinned pkgutils showed guest `pkg` commands operate on the guest root regardless of shell cwd, so that approach could not provide isolation. The current verifier instead temporarily moves the Cloudflare-protected default `50_redox` repository configuration out of `/etc/pkg.d`, tests the locally served signed WS-10 repository, and uses pkgutils' supported `--curl` backend to update only `orun-sftp-daemon` in place. It explicitly rejects error/abort output, compares the installed package database BLAKE3 with signed repository metadata, verifies package registration and the executable, then restores `50_redox` before transport/security/filesystem checks. It never removes the daemon or triggers a reverse-dependency cascade. Basic Testing [#50518735014](https://github.com/zharia/orun/actions/runs/50518735014) passed with assertions for the new path. Guest [#50518735015](https://github.com/zharia/orun/actions/runs/50518735015) reused the checksum-verified accepted image, built and published the package, verified libssh2 source flags and passed the host OpenSSH transport contract. It then failed at a verifier-only parsing defect: ANSI/prompt redraw bytes surrounded the signed TOML output, while the BLAKE3 parser required the field to begin a clean line. The guest output contained the expected BLAKE3 value; this was not a package download or signature failure. The verifier now strips ANSI CSI/OSC sequences and matches the TOML field independent of console line boundaries. The corrected guest rerun and package-state/hash comparison, wrong-host-key rejection, scheme registration and full filesystem matrix remain open. Basic Testing [#50519496584](https://github.com/zharia/orun/actions/runs/50519496584) passed with a regression fixture for ANSI-wrapped metadata. Corrected guest acceptance [#50519550293](https://github.com/zharia/orun/actions/runs/50519550293) and matching Basic [#50519550265](https://github.com/zharia/orun/actions/runs/50519550265) passed. The guest job is restoring its compact build cache before live acceptance. Package-state/hash comparison, wrong-host-key rejection, scheme registration and the full filesystem matrix remain open until guest completion. No OS image rebuild is permitted or required. No OS image rebuild is permitted or required. The failed run [#50513377799](https://github.com/zharia/orun/actions/runs/50513377799) had passed package publication and host OpenSSH acceptance before archive retrieval failed. The earlier Basic failures were stale static assertions and were corrected.

The full live guest gate remains open. It requires, in one disposable guest: repository package update/replacement; wrong-host-key rejection; valid pinned-host-key authentication; scheme registration and listing; root confinement and symlink/dangling-link handling; stat/lstat; host-to-guest read and guest-to-host write/read-back; independent absolute and relative rename; truncate; append ordering; unlink; mkdir; and rmdir. Preserve per-operation evidence and host/guest diagnostics. Do not substitute host tests, cross-compilation, package publication or an early guest boot for live acceptance.

### Cache hand-off

Migration [#50509069762](https://github.com/zharia/orun/actions/runs/50509069762) restored the legacy broad cache, removed both package-signing key files, validated and saved the compact SFTP cache, purged one legacy cache entry and queued the current guest run. The compact archive was about 2.9 GB compressed; the consuming guest restored it successfully via the migration restore key, with an uncompressed tree of about 7.8 GB. This was a restore-key match, not an exact cache hit; retain TD-012 until an exact-key restore is demonstrated.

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