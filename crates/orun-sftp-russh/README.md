# Russh-backed SFTP filesystem backend

This crate implements the WS-10 synchronous RemoteFileSystem contract using the pure-Rust Russh SSH client and russh-sftp v4 raw client API.

Security and scope:
- outbound SSH client only; it opens no listener and exports no local filesystem;
- host keys are pinned per profile using an OpenSSH public-key line; certificates are rejected until a CA trust model exists;
- password authentication is supported by this first implementation;
- every path operation resolves through SFTP REALPATH and checks the canonical result against the configured remote root;
- the remote account should still be server-side chrooted to the configured root: SFTP path canonicalization followed by a separate operation cannot eliminate server-side symlink/rename races;
- fsync returns Unsupported unless the server advertises fsync@openssh.com v1; no false-success fallback;
- each profile owns a single-thread Tokio runtime and all requests have bounded timeouts.

This is an initial backend implementation. It has not yet been validated against a live OpenSSH server or in a booted Redox guest. The target compile probe checks the dependency stack; it does not substitute for interoperability testing.
