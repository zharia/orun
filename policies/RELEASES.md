# Release and compatibility policy

Until a release process is implemented, all versions are development snapshots.

Future releases must identify source revision and reproducible inputs; supported host and guest architectures; Redox and QEMU compatibility; persistent-state and wire-format versions; migration guarantees and limitations; known security issues; validation evidence; and upgrade/recovery instructions.

Breaking changes to persistent formats, machine identity, public interfaces or migration protocols require an explicit compatibility and transition plan. Never promise transparent migration across incompatible CPU, device, kernel or runtime states.
