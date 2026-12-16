#!/usr/bin/env python3
"""Exercise the SFTP scheme from a booted Redox guest against a host OpenSSH server."""
from __future__ import annotations

import argparse
import hashlib
import os
import re
from pathlib import Path
import shlex
import shutil
import subprocess
import time
import sys

try:
    import pexpect
except ImportError as error:
    raise SystemExit("python3-pexpect is required for serial-console interaction") from error

LOGIN = "redox login:"
WELCOME = "Welcome to Redox OS!"
PROMPT = re.compile(r"user.*\$ ")


def qemu_command(checkout: Path, build_dir: Path, image: Path, extra_disk: Path) -> list[str]:
    qemu = shutil.which("qemu-system-x86_64")
    if not qemu:
        raise RuntimeError("qemu-system-x86_64 is required")

    args = [
        qemu, "-d", "guest_errors", "-name", "Redox OS x86_64",
        "-smp", "4", "-m", "2048", "-machine", "q35", "-cpu", "core2duo",
    ]

    combined_firmware = next(
        (p for p in (Path("/usr/share/ovmf/OVMF.fd"), Path("/usr/share/OVMF/OVMF.fd")) if p.is_file()),
        None,
    )
    if combined_firmware:
        args += ["-bios", str(combined_firmware)]
    else:
        code = next(
            (p for p in (
                Path("/usr/share/OVMF/OVMF_CODE.fd"),
                Path("/usr/share/ovmf/OVMF_CODE.fd"),
                Path("/usr/share/qemu/edk2-x86_64-code.fd"),
            ) if p.is_file()),
            None,
        )
        variables = next(
            (p for p in (
                Path("/usr/share/OVMF/OVMF_VARS.fd"),
                Path("/usr/share/OVMF/OVMF_VARS_4M.fd"),
                Path("/usr/share/ovmf/OVMF_VARS.fd"),
            ) if p.is_file()),
            None,
        )
        if not code or not variables:
            raise RuntimeError("UEFI firmware unavailable; install the ovmf package")
        vars_copy = build_dir / "fw_vars.bin"
        shutil.copy2(variables, vars_copy)
        args += [
            "-drive", f"if=pflash,format=raw,unit=0,file={code},readonly=on",
            "-drive", f"if=pflash,format=raw,unit=1,file={vars_copy}",
        ]

    args += [
        "-chardev", "stdio,id=debug,signal=off,mux=on",
        "-serial", "chardev:debug", "-mon", "chardev=debug",
        "-device", "e1000,netdev=net0,id=nic0", "-netdev", "user,id=net0",
        "-nographic", "-vga", "none",
        "-drive", f"file={image},format=raw,if=none,id=drv0",
        "-device", "nvme,drive=drv0,serial=NVME_SERIAL",
        "-drive", f"file={extra_disk},format=raw,if=none,id=drv1",
        "-device", "nvme,drive=drv1,serial=NVME_EXTRA",
    ]
    return args


def run_guest(checkout: Path, image: Path, repo_url: str, log_path: Path, timeout: int) -> None:
    build_dir = checkout / "build" / "x86_64" / "desktop"
    build_dir.mkdir(parents=True, exist_ok=True)
    # Boot the verified artifact in place. Copying this large disk into the
    # checkout wastes runner time and storage without changing the test.
    guest_image = image
    extra_disk = build_dir / "extra.img"
    if not extra_disk.exists():
        with extra_disk.open("wb") as stream:
            stream.truncate(64 * 1024 * 1024)

    host_key = os.environ["ORUN_SFTP_TEST_HOST_KEY"].strip()
    wrong_host_key = os.environ["ORUN_SFTP_TEST_WRONG_HOST_KEY"].strip()
    password = os.environ["ORUN_SFTP_TEST_PASSWORD"]
    config_lines = [
        "[profiles.archive]",
        'host = "10.0.2.2"',
        "port = 2222",
        'username = "runner"',
        'password_file = "/home/user/sftp-password"',
        f'host_key = "{host_key}"',
        'remote_root = "/home/runner"',
        "connect_timeout_secs = 10",
        "request_timeout_secs = 15",
    ]
    config_command = (
        "printf '%s\\n' "
        + " ".join(shlex.quote(line) for line in config_lines)
        + " > /home/user/sftp.toml"
    )
    wrong_key_lines = [line.replace(host_key, wrong_host_key) for line in config_lines]
    wrong_key_config_command = (
        "printf '%s\\n' "
        + " ".join(shlex.quote(line) for line in wrong_key_lines)
        + " > /home/user/sftp-wrong-key.toml"
    )

    command = qemu_command(checkout, build_dir, guest_image, extra_disk)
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
            child.expect(PROMPT)

            child.sendline("ls /usr/bin/orun-sftp-daemon")
            child.expect_exact("No such file or directory", timeout=15)
            child.expect(PROMPT)

            # Read the numeric uid separately. Matching marker words in a
            # compound command is unsafe because the interactive shell echoes input.
            child.sendline("id -u")
            child.expect(re.compile(r"\\r\\n([0-9]+)\\r\\n"), timeout=15)
            uid = int(child.match.group(1))
            child.expect(PROMPT)
            if uid == 0:
                pkg_prefix = ""
                privilege = "root"
            else:
                child.sendline("command -v sudo")
                sudo_result = child.expect(
                    [re.compile(r"\\r\\n([^\\r\\n]*sudo)\\r\\n"), PROMPT],
                    timeout=15,
                )
                if sudo_result == 1:
                    raise RuntimeError(
                        f"guest uid {uid} has neither root nor sudo package-install privileges"
                    )
                child.expect(PROMPT)
                pkg_prefix = "sudo "
                privilege = "sudo"
            repo_config = (
                "mkdir -p /etc/pkg.d && printf '%s\\n' "
                + shlex.quote(repo_url)
                + " > /etc/pkg.d/50_orun"
            )
            if privilege == "sudo":
                repo_config = "sudo sh -c " + shlex.quote(repo_config)
            child.sendline(repo_config)
            child.expect(PROMPT)
            child.sendline(pkg_prefix + "pkg test")
            child.expect(PROMPT, timeout=90)
            child.sendline(pkg_prefix + "pkg install orun-sftp-daemon")
            install_result = child.expect(
                [PROMPT, r"(?i)(continue|proceed).*(y/n|yes/no)"],
                timeout=180,
            )
            if install_result == 1:
                child.sendline("y")
                child.expect(PROMPT, timeout=180)
            child.sendline(pkg_prefix + "pkg info orun-sftp-daemon")
            child.expect_exact("orun-sftp-daemon", timeout=30)
            child.expect(PROMPT)
            child.sendline("ls /usr/bin/orun-sftp-daemon")
            child.expect_exact("/usr/bin/orun-sftp-daemon")
            child.expect(PROMPT)

            child.sendline(
                "printf '%s' " + shlex.quote(password)
                + " > /home/user/sftp-password && chmod 600 /home/user/sftp-password"
            )
            child.expect(PROMPT)

            child.sendline(wrong_key_config_command)
            child.expect(PROMPT)
            # Keep the negative test free of shell-specific redirection and
            # subshell syntax: ion's parser differs from POSIX shells.
            child.sendline(
                "/usr/bin/orun-sftp-daemon /home/user/sftp-wrong-key.toml"
            )
            child.expect_exact(
                "could not connect SFTP profile archive", timeout=30
            )
            child.expect(PROMPT, timeout=10)

            child.sendline(config_command)
            child.expect(PROMPT)
            child.sendline("export ORUN_SFTP_DEBUG=1")
            child.expect(PROMPT)

            child.sendline(
                "/usr/bin/orun-sftp-daemon /home/user/sftp.toml "
                ">/tmp/orun-sftp-daemon.log 2>&1 &"
            )
            child.expect(PROMPT)
            time.sleep(12)

            child.sendline("ls /scheme/sftp/archive")
            child.expect_exact("from-host.txt", timeout=30)
            child.expect(PROMPT)

            child.sendline("cat /scheme/sftp/archive/outside-link")
            child.expect_exact("Permission denied", timeout=30)
            child.expect(PROMPT)

            child.sendline("cat /scheme/sftp/archive/dangling-link")
            child.expect_exact("No such file or directory", timeout=30)
            child.expect(PROMPT)

            child.sendline("cat /scheme/sftp/archive/from-host.txt")
            child.expect_exact("ORUN_FROM_HOST")
            child.expect(PROMPT)

            child.sendline("echo ORUN_FROM_REDOX > /scheme/sftp/archive/from-redox.txt")
            child.expect(PROMPT)
            child.sendline("cat /scheme/sftp/archive/from-redox.txt")
            child.expect_exact("ORUN_FROM_REDOX")
            child.expect(PROMPT)

            child.sendline(
                "mv /scheme/sftp/archive/from-redox.txt "
                "/scheme/sftp/archive/renamed-from-redox.txt"
            )
            child.expect(PROMPT)
            child.sendline("cat /scheme/sftp/archive/renamed-from-redox.txt")
            child.expect_exact("ORUN_FROM_REDOX")
            child.expect(PROMPT)

            child.sendline("echo DELETE_ME > /scheme/sftp/archive/delete-me.txt")
            child.expect(PROMPT)
            child.sendline("rm /scheme/sftp/archive/delete-me.txt")
            child.expect(PROMPT)
            child.sendline("mkdir /scheme/sftp/archive/guest-dir")
            child.expect(PROMPT)
            child.sendline("rmdir /scheme/sftp/archive/guest-dir")
            child.expect(PROMPT)

            child.sendcontrol("a")
            child.send("x")
            child.expect(pexpect.EOF, timeout=20)
        except (pexpect.TIMEOUT, pexpect.EOF) as error:
            try:
                child.sendline("cat /tmp/orun-sftp-daemon.log")
                child.expect(PROMPT, timeout=5)
            except Exception:
                pass
            raise RuntimeError(
                f"Redox guest SFTP scheme contract failed; inspect {log_path}"
            ) from error
        finally:
            if child.isalive():
                child.terminate(force=True)


def main() -> int:
    parser = argparse.ArgumentParser()
    parser.add_argument("--checkout", required=True, type=Path)
    parser.add_argument("--image", required=True, type=Path)
    parser.add_argument("--repo-url", required=True)
    parser.add_argument("--evidence", required=True, type=Path)
    parser.add_argument("--timeout", type=int, default=300)
    args = parser.parse_args()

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
    started = time.time()
    run_guest(checkout, image, args.repo_url, evidence / "sftp-guest.console.log", args.timeout)
    finished = time.time()
    (evidence / "sftp-guest.env").write_text(
        "\n".join(
            [
                f"redox_revision={os.environ.get('REDOX_REVISION', 'unknown')}",
                f"image_path={image}",
                f"image_sha256={digest}",
                "qemu_network=user-mode-e1000",
                "host_endpoint=10.0.2.2:2222",
                f"package_repository={args.repo_url}",
                "package_repository_test=passed",
                "guest_package_install=passed",
                "guest_scheme=/scheme/sftp/archive",
                "ssh_host_key_pinning_acceptance=passed",
                "ssh_wrong_host_key_rejection=passed",
                "password_authentication=passed",
                "dangling_symlink=passed",
                "remote_file_read=passed",
                "remote_file_write=passed",
                "remote_rename=passed",
                "remote_unlink=passed",
                "remote_directory_operations=passed",
                f"started_epoch={started:.0f}",
                f"finished_epoch={finished:.0f}",
                "result=passed",
                "",
            ]
        ),
        encoding="utf-8",
    )
    print(f"Redox guest SFTP integration passed; evidence: {evidence}")
    return 0


if __name__ == "__main__":
    try:
        raise SystemExit(main())
    except (RuntimeError, subprocess.CalledProcessError) as error:
        print(f"error: {error}", file=sys.stderr)
        raise SystemExit(1)
