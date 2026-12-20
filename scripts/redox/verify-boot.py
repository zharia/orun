#!/usr/bin/env python3
"""Boot a built Redox image twice and verify an ordinary persistent file round-trip."""
from __future__ import annotations

import argparse
import hashlib
import os
from pathlib import Path
import re
import shlex
import shutil
import subprocess
import sys
import time

try:
    import pexpect
except ImportError as error:
    raise SystemExit("python3-pexpect is required for serial-console interaction") from error


LOGIN = "redox login:"
WELCOME = "Welcome to Redox OS!"
PROMPT = re.compile(r"(?:\x1b\[[0-9;]*m)*user:\s*[^\r\n]*[#$]\s*(?:\x1b\[[0-9;]*m)*")
PROBE_PATH = "/home/user/.orun-persistence-probe"
PROBE_VALUE = "ORUN_PERSISTENCE_PROBE_2026"


def write_run_env(path: Path, values: dict[str, object]) -> None:
    """Persist structured evidence after every stage, including failed boots."""
    lines = []
    for key, value in values.items():
        rendered = str(value).replace("\\", "\\\\").replace("\n", " ").replace("\r", " ")
        lines.append(f"{key}={rendered}")
    path.write_text("\n".join(lines) + "\n", encoding="utf-8")


def qemu_command(checkout: Path, image: Path) -> list[str]:
    """Build the upstream Redox x86_64/desktop QEMU invocation without Make prerequisites."""
    qemu = shutil.which("qemu-system-x86_64")
    if qemu is None:
        raise RuntimeError("qemu-system-x86_64 is not installed")

    firmware_candidates = [
        Path("/usr/share/ovmf/OVMF.fd"),
        Path("/usr/share/OVMF/OVMF_CODE.fd"),
    ]
    qemu_base = Path(qemu).resolve().parent.parent
    firmware_candidates.append(qemu_base / "share" / "qemu" / "edk2-x86_64-code.fd")
    firmware = next((candidate for candidate in firmware_candidates if candidate.is_file()), None)
    if firmware is None:
        raise RuntimeError("QEMU UEFI firmware not found; install OVMF")

    # Match Redox mk/qemu.mk's default NVMe secondary disk. It is disposable
    # test media; the persistence assertion is performed on the primary image.
    extra_disk = checkout / "build" / "extra.img"
    extra_disk.parent.mkdir(parents=True, exist_ok=True)
    if not extra_disk.exists():
        with extra_disk.open("wb") as stream:
            stream.truncate(1024 * 1024 * 1024)

    return [
        qemu,
        "-d", "guest_errors",
        "-name", "Redox OS x86_64",
        "-smp", "4",
        "-m", "2048",
        "-device", "qemu-xhci",
        "-machine", "q35",
        "-netdev", "user,id=net0",
        "-device", "e1000,netdev=net0,id=nic0",
        "-display", "none",
        "-vga", "std",
        "-audiodev", "none,id=audio0",
        "-device", "ich9-intel-hda",
        "-device", "hda-output,audiodev=audio0",
        "-drive", f"file={image},format=raw,if=none,id=drv0",
        "-device", "nvme,drive=drv0,serial=NVME_SERIAL",
        "-drive", f"file={extra_disk},format=raw,if=none,id=drv1",
        "-device", "nvme,drive=drv1,serial=NVME_EXTRA",
        "-cpu", "core2duo",
        "-bios", str(firmware),
        "-chardev", "stdio,id=debug,signal=off,mux=on",
        "-serial", "chardev:debug",
        "-mon", "chardev=debug",
    ]


def run_guest(
    checkout: Path, image: Path, log_path: Path, timeout: int, write_probe: bool
) -> float:
    expected_image = (
        checkout / "build" / "x86_64" / "desktop" / "harddrive.img"
    ).resolve()
    if image.resolve() != expected_image:
        raise RuntimeError(
            f"QEMU checkout image mismatch: supplied {image}, expected {expected_image}"
        )

    command = qemu_command(checkout, image)
    started = time.monotonic()
    child = pexpect.spawn(
        command[0],
        command[1:],
        cwd=str(checkout),
        env=os.environ.copy(),
        encoding="utf-8",
        codec_errors="replace",
        timeout=timeout,
    )
    child.delaybeforesend = 0.15
    with log_path.open("w", encoding="utf-8") as log:
        # Capture both guest output and host-sent input. The latter is essential
        # when diagnosing an interactive shell contract that reaches a prompt
        # but does not return the expected file contents.
        child.logfile_read = log
        child.logfile_send = log
        stage = "bootloader menu"
        try:
            # The pinned Redox image presents an interactive UEFI bootloader
            # resolution selector on serial. Select its default mode instead
            # of waiting indefinitely for a login prompt that cannot appear.
            boot_state = child.expect(
                [re.escape(LOGIN), re.escape("Arrow keys and enter select mode")],
                timeout=timeout,
            )
            if boot_state == 1:
                child.expect(re.escape("640x480"), timeout=30)
                child.send("\r")
                stage = "guest login"
                child.expect_exact(LOGIN, timeout=timeout)

            stage = "guest login"
            child.sendline("user")
            child.expect_exact(WELCOME)
            child.expect(PROMPT)

            stage = "shell commands"
            child.sendline("pwd")
            child.expect(PROMPT)

            child.sendline("ls /")
            child.expect(PROMPT)

            if write_probe:
                stage = "persistent write/read"
                child.sendline(f"echo {PROBE_VALUE} > {PROBE_PATH}")
                child.expect(PROMPT)
                child.sendline(f"cat {PROBE_PATH}")
                child.expect_exact(PROBE_VALUE)
                child.expect(PROMPT)
                child.sendline("sync")
                child.expect(PROMPT)
            else:
                stage = "restart persistence read"
                child.sendline(f"cat {PROBE_PATH}")
                child.expect_exact(PROBE_VALUE)
                child.expect(PROMPT)

            stage = "QEMU shutdown"
            # QEMU's stdio multiplexer accepts Ctrl-A X as its quit sequence.
            child.sendcontrol("a")
            child.send("x")
            child.expect(pexpect.EOF, timeout=20)
        except (pexpect.TIMEOUT, pexpect.EOF) as error:
            log.flush()
            try:
                tail = log_path.read_text(encoding="utf-8", errors="replace")[-4000:]
            except OSError:
                tail = "<console log unavailable>"
            raise RuntimeError(
                f"Redox guest failed the {stage} console contract; inspect {log_path}: "
                f"{error}\\n--- console tail (sent + received) ---\\n{tail}"
            ) from error
        finally:
            if child.isalive():
                child.terminate(force=True)
    return time.monotonic() - started


def main() -> int:
    parser = argparse.ArgumentParser()
    parser.add_argument("--checkout", required=True, type=Path)
    parser.add_argument("--image", required=True, type=Path)
    parser.add_argument("--evidence", required=True, type=Path)
    parser.add_argument("--timeout", type=int, default=240)
    args = parser.parse_args()

    if args.timeout <= 0:
        raise SystemExit("--timeout must be a positive number of seconds")

    checkout = args.checkout.resolve()
    image = args.image.resolve()
    evidence = args.evidence.resolve()
    evidence.mkdir(parents=True, exist_ok=True)
    if not image.is_file() or image.stat().st_size == 0:
        raise SystemExit(f"Redox disk image is missing or empty: {image}")

    digest_hash = hashlib.sha256()
    with image.open("rb") as image_stream:
        for chunk in iter(lambda: image_stream.read(1024 * 1024), b""):
            digest_hash.update(chunk)
    digest = digest_hash.hexdigest()
    qemu_path = shutil.which("qemu-system-x86_64")
    if qemu_path is None:
        raise SystemExit("qemu-system-x86_64 is not installed")
    qemu_version = subprocess.check_output([qemu_path, "--version"], text=True).splitlines()[0]
    command = " ".join(shlex.quote(part) for part in qemu_command(checkout, image))

    started = time.time()
    values: dict[str, object] = {
        "redox_revision": os.environ.get("REDOX_REVISION", "unknown"),
        "image_path": image,
        "image_size_bytes": image.stat().st_size,
        "image_sha256": digest,
        "qemu_version": qemu_version,
        "qemu_command": command,
        "console_timeout_seconds": args.timeout,
        "first_boot_status": "not_started",
        "first_boot_seconds": "not_run",
        "second_boot_status": "not_started",
        "second_boot_seconds": "not_run",
        "boot_started_epoch": f"{started:.0f}",
        "boot_finished_epoch": "not_finished",
        "result": "running",
    }
    run_env = evidence / "run.env"
    write_run_env(run_env, values)

    try:
        values["first_boot_status"] = "running"
        write_run_env(run_env, values)
        first_duration = run_guest(
            checkout, image, evidence / "boot-1.console.log", args.timeout, True
        )
        values["first_boot_status"] = "passed"
        values["first_boot_seconds"] = f"{first_duration:.3f}"
        write_run_env(run_env, values)

        values["second_boot_status"] = "running"
        write_run_env(run_env, values)
        second_duration = run_guest(
            checkout, image, evidence / "boot-2.console.log", args.timeout, False
        )
        values["second_boot_status"] = "passed"
        values["second_boot_seconds"] = f"{second_duration:.3f}"
        values["ordinary_commands"] = "pwd,ls"
        values["login_console"] = "passed"
        values["filesystem_write_read"] = "passed"
        values["persistence_across_qemu_restart"] = "passed"
        values["result"] = "passed"
    except Exception as error:
        values["result"] = "failed"
        values["failure"] = error
        if values["first_boot_status"] == "running":
            values["first_boot_status"] = "failed"
        elif values["second_boot_status"] == "running":
            values["second_boot_status"] = "failed"
        raise
    finally:
        values["boot_finished_epoch"] = f"{time.time():.0f}"
        write_run_env(run_env, values)

    print(f"Redox boot verification passed; evidence: {evidence}")
    return 0


if __name__ == "__main__":
    try:
        raise SystemExit(main())
    except (RuntimeError, subprocess.CalledProcessError) as error:
        print(f"error: {error}", file=sys.stderr)
        raise SystemExit(1)
