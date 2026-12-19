# Ọ̀run guest filesystem overlay

This directory is the repository-owned source for distribution-specific files
that are installed into the Redox guest filesystem. It is deliberately separate
from the pinned upstream Redox checkout.

The overlay is currently a contract and staging boundary, not an installable
payload. No guest paths are populated until the corresponding consumer,
ownership, mode, package boundary and acceptance test are established.

## Rules

- Add only Ọ̀run-owned assets and configuration; do not mirror upstream trees.
- Keep the overlay data-only. Executables and privileged helpers require a
  separate reviewed package and security decision.
- Preserve upstream files and defaults unless a specific replacement is
  required and documented.
- Reject absolute paths, parent traversal, symlinks and special files in
  future overlay payloads.
- Apply into a disposable image-composition root, never the accepted image or
  the developer's host filesystem.
- Record each installed path, content hash, owner, group and mode in the
  composition manifest.
- A wallpaper asset must be installed at the path actually consumed by the
  pinned OrbUtils background application; see the guest branding specification.

The overlay is not yet applied to a Redox image. The accepted baseline image
remains unchanged.
