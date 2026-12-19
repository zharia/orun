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
- Host adapter, daemon configuration/secrets, Cookbook patch validation and Redox-target cross-compilation passed in [WS-10 host acceptance #50499771925](https://github.com/zharia/orun/actions/runs/50499771925) and [#50500625576](https://github.com/zharia/orun/actions/runs/50500625576). Basic Testing [#50502561012](https://github.com/zharia/orun/actions/runs/50502561012) and Integration Testing [#50502457569](https://github.com/zharia/orun/actions/runs/50502457569) passed the compact-cache and signing-key exclusion/migration checks.

### Live guest acceptance — active, not yet accepted

The guest workflow consumes the existing checksum- and kernel-verified Redox image [#50477156823](https://github.com/zharia/orun/actions/runs/50477156823); it MUST NOT build a new OS image. Current run [#50498222175](https://github.com/zharia/orun/actions/runs/50498222175) passed prerequisite installation, source validation, image resolution/download, checksum/kernel-ABI verification, checkout preparation and lockfile checks. Its cache restore missed because the available producer cache used an older path manifest. The job is rebuilding the Redox prefix toolchain from source; the latest logs show GCC13/libgcc compilation after the binutils stage. The SFTP daemon package and guest filesystem matrix have not started.

This guest run uses source commit `36d9cd2d841172e0212ddd759547da1033a8d130`, so it predates the latest transport and verifier changes. If it completes, its compiled toolchain state can seed the corrected cache, but it cannot close the latest guest contract. A subsequent run must exercise current main.

The complete guest gate requires, in one unmodified guest:

1. Install and start the signed SFTP daemon package.
2. Reject an incorrect host key and authenticate successfully with the pinned host key.
3. Register the scheme and list the remote directory.
4. Prove root confinement, outside-root symlink rejection and dangling-link handling.
5. Prove remote `stat` and `lstat` semantics.
6. Read a host-created file and write/read back a guest-created file.
7. Exercise absolute and relative rename independently, with read-back and source-removal checks.
8. Verify truncate, append ordering, unlink, mkdir and rmdir.
9. Preserve per-operation evidence and host/guest diagnostics.

Do not substitute host tests, cross-compilation, package publication or an early guest boot for this live acceptance.

### Cache hand-off

The old Build Redox cache [#50477156823](https://github.com/zharia/orun/actions/runs/50477156823) was created with a broad path manifest that included recipe sources and archives; it is not compatible with the current guest cache. The guest workflow now emits `scripts/redox/sftp-cache-paths.txt` and uses that exact compact path list for both restore and save. It retains the Redox prefix, container `/root` toolchain, host build tools and only the SFTP dependency target trees, excluding unrelated desktop package outputs, mutable sccache and the disk image. A one-time fallback can restore the previous broad guest cache from run #50498222175 if it was saved, then seed the compact cache. The current workflow also saves the compact cache whenever its provenance fingerprint is available, including after a failed package/guest step, to retain successful intermediate work. Basic Testing [#50503797362](https://github.com/zharia/orun/actions/runs/50503797362) and Integration Testing [#50503776745](https://github.com/zharia/orun/actions/runs/50503776745) passed the cache-manifest, signing-key exclusion/migration and resumable partial-cache assertions. Measure the compact archive and verify a later restore hit before closing TD-012; the historical 14.9 GB archive is a quota risk, not the proven cause of the miss.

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
