# Local Redox QEMU node

This procedure turns the latest successful Ọ̀run **Build Redox** artifact into a persistent, self-contained Redox guest on a local CachyOS x86-64 machine.

It does not compile Redox locally. It downloads the latest successful image artifact from the `main` branch, checks its build configuration and SHA-256 evidence, and launches the guest under QEMU. Runtime boot does not clone Redox sources or invoke its build system.

## Host prerequisites (CachyOS / Arch Linux)

Install the host packages:

```sh
sudo pacman -S --needed github-cli jq curl unzip qemu-desktop edk2-ovmf
```

Authenticate the GitHub CLI with access to read public repository Actions artifacts:

```sh
gh auth login
gh auth status
```

The launcher expects `gh`, `jq`, `curl`, `qemu-system-x86_64` (boot only), `sha256sum`, `unzip`, `find`, `awk`, and `base64`. Git and Make are not runtime dependencies.

## Download and boot

From the Ọ̀run repository root:

```sh
bash scripts/redox/boot-latest.sh --download-only
bash scripts/redox/boot-latest.sh
# Explicitly install a newer build while archiving the previous guest disk:
bash scripts/redox/boot-latest.sh --update-image
```

The first command downloads and validates the latest successful image without starting QEMU. The second starts the guest in a graphical QEMU window.

## Boot the SFTP-enabled WS-10 image

The SFTP workstream builds a separate Redox desktop image containing the optional `orun-sftp-daemon`. Do not overwrite the ordinary main-branch guest disk to test it. Use a distinct cache directory:

```sh
ORUN_QEMU_BUILD_BRANCH=workstream/ws-10-redox-sftp \
ORUN_CACHE_DIR="$PWD/.cache/redox-sftp" \
bash scripts/redox/boot-latest.sh --download-only

ORUN_QEMU_BUILD_BRANCH=workstream/ws-10-redox-sftp \
ORUN_CACHE_DIR="$PWD/.cache/redox-sftp" \
bash scripts/redox/boot-latest.sh
```

This keeps the SFTP-enabled disk, metadata and UEFI variables separate from `.cache/redox-runtime`. The selected branch must have a successful **Build Redox** workflow run before the launcher can download its image. SFTP remains opt-in and the ordinary `main` guest is unchanged.

Default VM configuration:

| Setting | Value |
|---|---|
| Host | Linux x86-64 (CachyOS) |
| Guest | Redox OS x86-64 desktop |
| Memory | 2048 MiB |
| Virtual CPUs | 4 |
| Firmware | OVMF / UEFI |
| Display | Standard VGA |
| Network adapter | Intel E1000 |
| Network backend | QEMU user-mode NAT |
| Disk | Persistent raw Redox hard-drive image |
| Host filesystem sharing | Disabled |

The launcher selects acceleration explicitly. When `/dev/kvm` is a device readable and writable by the invoking user, QEMU uses `-accel kvm -cpu host`. Otherwise it uses `-accel tcg,thread=multi -cpu max`, avoiding the legacy `core2duo` model and enabling parallel software translation. The selected mode is printed before launch. TCG remains substantially slower than KVM; it is a compatibility fallback, not equivalent performance.

## Network semantics

The default E1000 adapter is attached to QEMU user-mode networking. The guest can make outbound network connections through the host's network connection, subject to Redox's driver, DHCP, DNS and network-stack support.

This is NAT, not a bridged interface: the guest does not receive a directly addressable LAN presence, and unsolicited inbound connections are not exposed. No host directory or host device is shared with the guest.

## Persistence and isolation

The disk image is retained at:

`.cache/redox-runtime/build/x86_64/desktop/harddrive.img `

Changes written by Redox to that disk persist when the QEMU window is closed and the launcher is run again. The launcher does not silently replace a persistent guest disk when a newer build appears. It continues using the existing disk by default. Use `--update-image` to archive the previous disk under `.cache/redox-images/<build-run-id>/` and install the newer build image.

Keep backups before deliberately downloading a newer build over an existing runtime image. The launcher uses the latest successful image as its base and does not currently migrate data from an older image to a newer one.

The guest is self-contained with respect to its operating-system disk and does not share the host filesystem. Network connectivity remains mediated by QEMU's NAT backend.

## Configuration overrides

```sh
ORUN_QEMU_MEMORY_MIB=4096 bash scripts/redox/boot-latest.sh
ORUN_QEMU_CPUS=2 bash scripts/redox/boot-latest.sh
ORUN_QEMU_NETWORK_DEVICE=virtio bash scripts/redox/boot-latest.sh\nORUN_QEMU_ACCEL=tcg bash scripts/redox/boot-latest.sh\nORUN_QEMU_ACCEL=kvm bash scripts/redox/boot-latest.sh\nORUN_QEMU_PACKET_CAPTURE=1 bash scripts/redox/boot-latest.sh
ORUN_QEMU_FIRMWARE=/path/to/OVMF_CODE.fd ORUN_QEMU_VARS=/path/to/OVMF_VARS.fd bash scripts/redox/boot-latest.sh
```

OVMF is loaded as read-only code plus a writable per-guest variable store (QEMU pflash), not via `-bios`. The launcher discovers matching `OVMF_CODE` and `OVMF_VARS` files in common Arch paths. Set both overrides when your distribution uses another location. The writable copy is retained beside the guest disk so UEFI variables persist across restarts.

Memory is constrained to at least 2048 MiB. The default is exactly 2048 MiB.

## Limitations

- Local Redox userspace operation and persistence across a QEMU restart have been confirmed by the operator. This does not yet establish guest internet connectivity, a reproducible evidence bundle, or independent clean-host reproduction.
- QEMU user-mode networking provides NAT; it is not a bridged LAN node.
- The current launcher does not install Redox updates, create snapshots, migrate guest data between image versions, or configure inbound port forwarding.
- The first launch requires internet access only to retrieve the GitHub Actions artifact. It does not clone Redox sources or run a build. Packet capture is disabled by default; set `ORUN_QEMU_PACKET_CAPTURE=1` to write `.cache/redox-runtime/build/x86_64/desktop/network.pcap` for network diagnostics.
