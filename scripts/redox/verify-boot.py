#!/usr/bin/env python3
"""Boot a built Redox image twice and verify an ordinary persistent file round-trip."""
from __future__ import annotations

import argparse
import hashlib
import os
from pathlib import Path
import subprocess
import sys
import time

try:
    import pexpect
except ImportError as error:
    raise SystemExit("python3-pexpect is required for serial-console interaction") from error


LOGIN = "redox login:"
WELCOME = "Welcome to Redox OS!"
PROMPT = ">>>"
PROBE_PATH = "/home/user/.orun-persistence-probe"
PROBE_VALUE = "ORUN_PERSISTENCE_PROBE_2026"


def write_run_env(path: Path, values: dict[str, object]) -> None:
    """Persist structured evidence after every stage, including failed boots."""
    lines = []
    for key, value in values.items():
        rendered = str(value).replace("\\", "\\\\").replace("\n", " ").replace("\r", " ")
        lines.append(f"{key}={rendered}")
    path.write_text("\n".join(lines) + "\n", encoding="utf-8")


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

    command = [
        "make", "qemu",
        "ARCH=x86_64",
        "CONFIG_NAME=desktop",
        "PODMAN_BUILD=0",
        "SKIP_CHECK_TOOLS=1",
        "gpu=no",
        "kvm=no",
        "net=no",
        "serial=yes",
    ]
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
        child.logfile_read = log
        try:
            child.expect_exact(LOGIN)
            child.sendline("user")
            child.expect_exact(WELCOME)
            child.expect_exact(PROMPT)

            child.sendline("pwd")
            child.expect_exact(PROMPT)

            child.sendline("ls /")
            child.expect_exact(PROMPT)

            if write_probe:
                child.sendline(f"echo {PROBE_VALUE} > {PROBE_PATH}")
                child.expect_exact(PROMPT)
                child.sendline(f"cat {PROBE_PATH}")
                child.expect_exact(PROBE_VALUE)
                child.expect_exact(PROMPT)
                child.sendline("sync")
                child.expect_exact(PROMPT)
            else:
                child.sendline(f"cat {PROBE_PATH}")
                child.expect_exact(PROBE_VALUE)
                child.expect_exact(PROMPT)

            # QEMU's stdio multiplexer accepts Ctrl-A X as its quit sequence.
            child.sendcontrol("a")
            child.send("x")
            child.expect(pexpect.EOF, timeout=20)
        except (pexpect.TIMEOUT, pexpect.EOF) as error:
            stage = "write" if write_probe else "reboot-read"
            raise RuntimeError(
                f"Redox guest failed the {stage} console contract; inspect {log_path}: {error}"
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
    qemu_version = subprocess.check_output(
        ["qemu-system-x86_64", "--version"], text=True
    ).splitlines()[0]
    command = (
        "make qemu ARCH=x86_64 CONFIG_NAME=desktop PODMAN_BUILD=0 SKIP_CHECK_TOOLS=1 "
        "gpu=no kvm=no net=no serial=yes"
    )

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
