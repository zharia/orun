# Snapshot and restore specification

- Status: Draft for architecture review
- Related specifications: identity.md, state-and-persistence.md, host-compatibility.md

## Snapshot semantics

A snapshot is an immutable, versioned representation of a consistent machine-state point. The initial supported mode is stop-the-world or quiesced capture. Live memory/device capture is not implied.

A snapshot identifies Machine ID, Snapshot ID, state generation, format version, source runtime/host metadata, compatibility profile, creation time, consistency boundary, parent snapshot if incremental, content digests and encryption metadata. Authority secrets are excluded by default.

## Capture protocol

1. Authorise the request and allocate an idempotent operation ID.
2. Validate lifecycle state and storage capacity.
3. Quiesce the runtime or require Stopped.
4. Drain writes and commit a state generation.
5. Capture data and manifest from that immutable generation.
6. Compute and persist cryptographic content digests.
7. Authenticate the manifest under the approved machine authority.
8. Commit the snapshot record and release the quiesce boundary.
9. Resume the source only if required and still holding the current execution epoch.

Failure before snapshot commit leaves no usable snapshot and preserves prior authoritative state. Partial objects are garbage-collectable only after journal reconciliation proves they are unreferenced.

## Manifest validation

Restore verifies manifest authenticity, Machine ID binding, state generation, content digests, format version, encryption metadata, anti-rollback policy and compatibility before making state executable. Unknown mandatory fields, digest mismatch, revoked authority, unsupported major format or stale generation reject restore.

## Restore protocol

1. Authenticate restore principal and target host.
2. Verify manifest and all required content.
3. Evaluate host compatibility.
4. Reserve target resources and provision host-bound bindings.
5. Create a new Runtime ID and obtain a fresh execution epoch.
6. Restore authoritative state and rebuild permitted derived state.
7. Verify filesystem and machine invariants.
8. Commit lifecycle state as Stopped or Running according to the request.
9. Record audit and operation completion.

Restore MUST NOT silently overwrite a different Machine ID. A clone requires explicit authorisation and new identity authority.

## Failure handling

A failed restore leaves the source snapshot immutable. A partially restored target remains quarantined and cannot acquire authority until verification succeeds. Retry MUST NOT create duplicate authoritative runtimes.

## Conformance

Test interrupted capture/restore, corrupt data, forged manifest, unsupported format, anti-rollback rejection, missing host binding, duplicate clone attempt and successful compatible-host restore preserving Machine ID.