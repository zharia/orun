#!/usr/bin/env python3
"""Exercise the SFTP scheme from a booted Redox guest against a host OpenSSH server."""
from __future__ import annotations

import argparse
import base64
import hashlib
import json
import os
import re
from pathlib import Path
import shlex
import shutil
import subprocess
import time
import sys

# Resolve from the script's invocation path rather than the process working
# directory. The workflow invokes this file directly from the repository root.
REPOSITORY_ROOT = Path(__file__).absolute().parents[2]
sys.path.insert(0, str(REPOSITORY_ROOT))
try:
    from engineering.acceptance.ssh import public_key_material
except ModuleNotFoundError as error:
    helper = REPOSITORY_ROOT / "engineering" / "acceptance" / "ssh.py"
    raise RuntimeError(
        f"cannot import SSH normaliser: repository_root={REPOSITORY_ROOT}, "
        f"helper_exists={helper.is_file()}, sys_path={sys.path!r}"
    ) from error

try:
    import pexpect
except ImportError as error:
    raise SystemExit("python3-pexpect is required for serial-console interaction") from error

LOGIN = "redox login:"
PROMPT = re.compile(r"root.*# ")

def ion_quote(value: str) -> str:
    """Quote a literal for Ion using double quotes."""
    escaped = value.replace("\\", "\\\\").replace('"', '\\"').replace("$", "\\$").replace("`", "\\`")
    return '"' + escaped + '"'


def run_command(
    child: pexpect.spawn,
    command: str,
    timeout: int = 30,
    answer_yes: bool = False,
    expected_status: int | tuple[int, ...] = 0,
) -> str:
    """Wait for the command sentinel or Ion's explicit pipeline-redirection error."""
    marker = "__ORUN_COMMAND_COMPLETE__"
    status_marker = "__ORUN_EXIT_STATUS__"
    if answer_yes:
        # pkg install may request confirmation. Queue the response and status
        # marker after the command; if no prompt appears, the unexpected "y"
        # command returns non-zero and is reported rather than hidden.
        child.sendline(command)
        child.sendline("y")
        child.sendline(f"echo {status_marker}$?; echo {marker}")
    else:
        # Keep the operation, exit-status capture and completion marker on one
        # input line. A sentinel alone is insufficient: it would hide failures
        # such as Redox mv returning EINVAL before the following read-back.
        child.sendline(f"{command}; echo {status_marker}$?; echo {marker}")
    try:
        matched = child.expect(
            [
                re.compile(r"(?m)^" + re.escape(marker) + r"\r*\n"),
                re.compile(r"ion: pipeline execution error:", re.IGNORECASE),
            ],
            timeout=timeout,
        )
        output = child.before
        if matched == 1:
            raise RuntimeError(
                f"Ion reported a pipeline/redirection error for {command!r}; "
                f"captured output: {output[-4000:]!r}"
            )
        status_match = re.search(re.escape(status_marker) + r"(\d+)", output)
        if status_match is None:
            raise RuntimeError(
                f"Ion command completed without an exit-status marker: "
                f"{command!r}; captured output: {output[-4000:]!r}"
            )
        status = int(status_match.group(1))
        accepted_statuses = (expected_status,) if isinstance(expected_status, int) else expected_status
        if status not in accepted_statuses:
            raise RuntimeError(
                f"Ion command returned exit status {status}, expected one of "
                f"{accepted_statuses}: {command!r}; "
                f"captured output: {output[-4000:]!r}"
            )
        child.expect(PROMPT, timeout=15)
        return output
    except (pexpect.TIMEOUT, pexpect.EOF) as error:
        captured = (child.before or "")[-4000:]
        raise RuntimeError(
            f"Ion command did not complete: {command!r}; captured output: {captured!r}"
        ) from error


def run_sftp_setup_wizard(
    child: pexpect.spawn,
    host: str,
    port: int,
    username: str,
    remote_root: str,
    fingerprint: str,
    password: str,
) -> str:
    """Exercise the actual interactive profile wizard without exposing its password in logs."""
    child.sendline("/usr/bin/orun-sftp setup")

    prompts = [
        ("Profile name: ", "wizard"),
        ("SFTP server hostname or IP address: ", host),
        ("SSH port [22]: ", str(port)),
        ("Expected SHA-256 fingerprint (leave blank if unavailable) []: ", fingerprint),
        ("Remote username: ", username),
        ("Remote directory to expose [/]: ", remote_root),
        ("Remote account password: ", password),
        ("Confirm password: ", password),
        ("Start the SFTP scheme service now? (y/N) [N]: ", "N"),
    ]
    for prompt_text, answer in prompts:
        child.expect_exact(prompt_text, timeout=60)
        child.sendline(answer)
    child.expect(PROMPT, timeout=60)
    output = child.before
    if "Connection saved and tested successfully." not in output:
        raise RuntimeError(
            "guided SFTP setup did not complete successfully; "
            f"captured output: {output[-4000:]!r}"
        )
    return output


def run_sftp_remove_wizard(child: pexpect.spawn, name: str) -> str:
    child.sendline(f"/usr/bin/orun-sftp remove {shlex.quote(name)}")
    child.expect_exact(
        f"Type REMOVE to delete profile '{name}' and its saved password: ",
        timeout=30,
    )
    child.sendline("REMOVE")
    child.expect(PROMPT, timeout=30)
    output = child.before
    if f"Profile '{name}' removed." not in output:
        raise RuntimeError(
            f"profile removal did not complete for {name!r}: {output[-3000:]!r}"
        )
    return output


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

    # OpenSSH public-key comments are presentation metadata, not key material.
    # Drop them before embedding the key in an Ion double-quoted TOML command:
    # generated runner comments contain @host text that Ion may treat as expansion.
    host_key = public_key_material(os.environ["ORUN_SFTP_TEST_HOST_KEY"])
    wrong_host_key = public_key_material(os.environ["ORUN_SFTP_TEST_WRONG_HOST_KEY"])
    password = os.environ["ORUN_SFTP_TEST_PASSWORD"]
    config_lines = [
        "[profiles.archive]",
        'host = "10.0.2.2"',
        "port = 2222",
        'username = "runner"',
        'password_file = "/home/root/sftp-password"',
        f'host_key = "{host_key}"',
        'remote_root = "/home/runner"',
        "connect_timeout_secs = 10",
        "request_timeout_secs = 15",
    ]
    config_command = (
        'printf "%s\\n" '
        + " ".join(ion_quote(line) for line in config_lines)
        + " > /home/root/sftp.toml"
    )
    wrong_key_lines = [line.replace(host_key, wrong_host_key) for line in config_lines]
    wrong_key_config_command = (
        'printf "%s\\n" '
        + " ".join(ion_quote(line) for line in wrong_key_lines)
        + " > /home/root/sftp-wrong-key.toml"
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
    daemon_log = ""
    with log_path.open("w", encoding="utf-8") as log:
        child.logfile_read = log
        try:
            # Some UEFI firmware builds pause at the interactive display
            # selector before starting the guest kernel. Wait for either the
            # login prompt or that menu, rather than assuming a fixed boot time.
            boot_state = child.expect(
                [re.escape(LOGIN), re.escape("Arrow keys and enter select mode")],
                timeout=timeout,
            )
            if boot_state == 1:
                child.expect(re.escape("640x480"), timeout=30)
                child.send("\r")
                child.expect_exact(LOGIN, timeout=timeout)
            # Keep input echo disabled. Command completion is synchronised by
            # the explicit sentinel, never by prompt redraws from Ion's editor.
            child.setecho(False)
            child.sendline("root")
            child.expect(re.compile(r"(?i)password:"))
            child.sendline("password")
            # login prints /etc/motd only when the image provides one;
            # do not assume a particular welcome banner.
            child.expect(PROMPT)

            # The accepted desktop image already includes orun-sftp-daemon.
            # Never remove it: pkgutils resolves reverse dependencies and may
            # plan a desktop-wide cascade. On Redox, pkg operates on / even
            # when the shell's cwd is a temporary directory; the host-side
            # sysroot mode is not available from this guest process.
            installed = run_command(child, "pkg list", timeout=30)
            if "orun-sftp-daemon" not in installed:
                raise RuntimeError(
                    "baseline guest package database does not list orun-sftp-daemon"
                )

            # Make package acceptance hermetic. The image's default 50_redox
            # repository is Cloudflare-protected and is unrelated to this test.
            # Retain only the locally served, signed WS-10 repository while
            # pkgutils verifies and updates the one target package.
            run_command(child, "mkdir -p /etc/pkg.d")
            run_command(child, "echo " + shlex.quote(repo_url) + " > /etc/pkg.d/50_orun")
            run_command(child, "mv /etc/pkg.d/50_redox /tmp/orun-disabled-50_redox")
            run_command(child, "pkg test", timeout=90)
            update_output = run_command(
                child,
                "pkg --curl --yes update orun-sftp-daemon",
                timeout=300,
            )
            if re.search(r"(?i)(error:|aborting changes|download error)", update_output):
                raise RuntimeError(
                    "pkgutils reported a failed WS-10 package update despite its zero "
                    f"exit status: {update_output[-4000:]!r}"
                )

            target = os.environ.get("REDOX_ARCH", "x86_64") + "-unknown-redox"
            metadata_url = f"{repo_url}/{target}/orun-sftp-daemon.toml"
            metadata_output = run_command(
                child,
                "curl -fsSL " + shlex.quote(metadata_url)
                + " -o /tmp/orun-sftp-daemon.toml && cat /tmp/orun-sftp-daemon.toml",
                timeout=60,
            )
            # The serial console includes ANSI control sequences and redraws
            # the current prompt around command output. Metadata is still TOML;
            # match its field independent of terminal line-boundary artefacts.
            clean_metadata_output = re.sub(
                r"\x1B(?:\[[0-?]*[ -/]*[@-~]|\][^\x07]*(?:\x07|\x1B\\))",
                "",
                metadata_output,
            )
            remote_hash = re.search(
                r'\bblake3\s*=\s*"([0-9a-f]{64})"',
                clean_metadata_output,
            )
            if remote_hash is None:
                raise RuntimeError(
                    "signed repository metadata did not expose the daemon BLAKE3 hash: "
                    f"{metadata_output[-2000:]!r}"
                )
            package_state = run_command(
                child, "cat /etc/pkg/packages.toml", timeout=30
            )
            installed_section = re.search(
                r"(?ms)^\[installed\.orun-sftp-daemon\]\s*(.*?)(?=^\[|\Z)",
                package_state,
            )
            if installed_section is None:
                raise RuntimeError(
                    "guest pkgutils state has no orun-sftp-daemon installation after update"
                )
            installed_hash = re.search(
                r'\bblake3\s*=\s*"([0-9a-f]{64})"',
                installed_section.group(1),
            )
            if installed_hash is None or installed_hash.group(1) != remote_hash.group(1):
                raise RuntimeError(
                    "updated package BLAKE3 does not match signed WS-10 repository metadata: "
                    f"installed={installed_hash.group(1) if installed_hash else None}, "
                    f"repository={remote_hash.group(1)}"
                )
            installed_list = run_command(child, "pkg list", timeout=30)
            if "orun-sftp-daemon" not in installed_list:
                raise RuntimeError("guest pkg list does not contain orun-sftp-daemon after update")
            output = run_command(child, "ls /usr/bin/orun-sftp-daemon", timeout=30)
            if "/usr/bin/orun-sftp-daemon" not in output:
                raise RuntimeError("repository-updated SFTP daemon binary is missing")
            output = run_command(child, "pkg info orun-sftp-daemon", timeout=30)
            if "orun-sftp-daemon" not in output:
                raise RuntimeError("pkg info did not report the repository-updated SFTP daemon")

            # The package must include the guided profile manager as well as
            # the long-running scheme daemon. Exercise the complete interactive
            # enrolment path against this job's chrooted OpenSSH endpoint.
            manager_binary = run_command(child, "ls /usr/bin/orun-sftp", timeout=30)
            if "/usr/bin/orun-sftp" not in manager_binary:
                raise RuntimeError("repository-updated SFTP profile manager binary is missing")
            manager_help = run_command(child, "/usr/bin/orun-sftp help", timeout=30)
            for command_name in ("setup", "list", "test", "start", "status", "logs", "remove"):
                if command_name not in manager_help:
                    raise RuntimeError(f"SFTP manager help omits the {command_name!r} command")
            manager_empty = run_command(child, "/usr/bin/orun-sftp list", timeout=30)
            if "No SFTP profiles configured" not in manager_empty:
                raise RuntimeError("new guest should begin with an empty managed SFTP profile store")
            initial_status = run_command(child, "/usr/bin/orun-sftp status", timeout=30)
            if "not registered" not in initial_status:
                raise RuntimeError("fresh guest unexpectedly reports the SFTP scheme as registered")

            host_key_fields = host_key.split()
            fingerprint_digest = hashlib.sha256(
                base64.b64decode(host_key_fields[1], validate=True)
            ).digest()
            host_fingerprint = "SHA256:" + base64.b64encode(
                fingerprint_digest
            ).decode("ascii").rstrip("=")
            wizard_output = run_sftp_setup_wizard(
                child,
                host="10.0.2.2",
                port=2222,
                username="runner",
                remote_root="/home/runner",
                fingerprint=host_fingerprint,
                password=password,
            )
            if password in wizard_output:
                raise RuntimeError("guided setup echoed the supplied password into terminal output")
            manager_test = run_command(child, "/usr/bin/orun-sftp test wizard", timeout=60)
            if "remote-root validation passed" not in manager_test:
                raise RuntimeError("guided profile test did not report successful remote-root validation")
            manager_profiles = run_command(child, "/usr/bin/orun-sftp list", timeout=30)
            if "wizard:" not in manager_profiles:
                raise RuntimeError("guided profile was not listed after successful enrolment")
            run_sftp_remove_wizard(child, "wizard")
            run_command(child, "test ! -e /etc/orun/secrets/wizard.password")
            manager_empty = run_command(child, "/usr/bin/orun-sftp list", timeout=30)
            if "No SFTP profiles configured" not in manager_empty:
                raise RuntimeError("profile removal did not leave an empty managed profile store")

            run_command(child, "mv /tmp/orun-disabled-50_redox /etc/pkg.d/50_redox")

            run_command(
                child,
                "printf '%s' " + shlex.quote(password)
                + " > /home/root/sftp-password && chmod 600 /home/root/sftp-password",
            )
            run_command(child, wrong_key_config_command)
            # Capture libssh2 diagnostics without allowing a stalled
            # handshake to block the serial-console command channel. Run the
            # negative daemon in the background, then inspect its log.
            run_command(child, "export ORUN_SFTP_DEBUG=1")
            run_command(child, "rm -f /home/root/orun-sftp-daemon.log")
            run_command(
                child,
                "/usr/bin/orun-sftp-daemon /home/root/sftp-wrong-key.toml & "
                "echo $! > /home/root/sftp-wrong-key.pid",
            )
            # Allow the daemon's full 10-second connect/handshake timeout
            # to elapse so the final blocked-direction diagnostic is captured.
            time.sleep(12)
            negative_log = run_command(
                child, "cat /home/root/orun-sftp-daemon.log", timeout=15
            )
            if "host-key verification rejected" not in negative_log:
                if "libssh2 socket confirmed nonblocking after attach" not in negative_log:
                    failure_stage = "descriptor did not reach verified nonblocking state"
                elif "entering first libssh2 SSH handshake call" not in negative_log:
                    failure_stage = "handshake loop was not entered"
                elif "first libssh2 SSH handshake call returned" not in negative_log:
                    failure_stage = "first libssh2 handshake call blocked instead of returning"
                else:
                    failure_stage = "handshake returned but key exchange did not reach host-key verification"
                process_list = run_command(child, "ps -ef", timeout=15)
                run_command(
                    child,
                    "kill -9 $(cat /home/root/sftp-wrong-key.pid) 2>/dev/null || true",
                )
                raise RuntimeError(
                    f"wrong host key was not rejected after SSH negotiation ({failure_stage}); "
                    f"daemon diagnostics: {negative_log[-4000:]!r}; "
                    f"guest processes: {process_list[-2000:]!r}"
                )
            run_command(
                child,
                "kill -9 $(cat /home/root/sftp-wrong-key.pid) 2>/dev/null || true",
            )

            # Verify that Redox can establish a raw TCP connection to the
            # same host endpoint before exercising the libssh2 transport.
            # Port 2222 speaks SSH, not HTTP. Depending on the Redox curl build,
            # an HTTP/0.9 response from the SSH banner exits with 1 or 56.
            # Both indicate that TCP connected; the explicit connection marker
            # below is the actual assertion that the guest reached the socket.
            tcp_probe = run_command(
                child,
                "curl -sv --connect-timeout 5 --max-time 5 http://10.0.2.2:2222/",
                timeout=15,
                expected_status=(1, 56),
            )
            if not any(marker in tcp_probe for marker in ("Connected to 10.0.2.2", "Established connection to 10.0.2.2")):
                raise RuntimeError(
                    "Redox could not establish TCP to the SFTP endpoint; "
                    f"curl probe output: {tcp_probe[-3000:]!r}"
                )

            run_command(child, config_command)
            run_command(child, "rm -f /home/root/orun-sftp-daemon.log")
            # Ion backgrounds the daemon with detached console streams. The
            # daemon therefore writes structured startup/failure diagnostics
            # to a guest file, while readiness is still established by a real
            # filesystem operation against the registered scheme.
            run_command(
                child,
                "ORUN_SFTP_CONFIG=/home/root/sftp.toml /usr/bin/orun-sftp start &",
            )
            time.sleep(2)
            service_status = run_command(child, "/usr/bin/orun-sftp status", timeout=15)
            if "registered" not in service_status or "not registered" in service_status:
                raise RuntimeError("SFTP manager status did not detect the running scheme")
            duplicate_start = run_command(
                child,
                "ORUN_SFTP_CONFIG=/home/root/sftp.toml /usr/bin/orun-sftp start",
                timeout=15,
                expected_status=1,
            )
            if "already registered" not in duplicate_start:
                raise RuntimeError("SFTP manager did not reject a duplicate daemon start")
            manager_logs = run_command(child, "/usr/bin/orun-sftp logs", timeout=15)
            if "starting Redox sftp scheme service" not in manager_logs:
                raise RuntimeError("SFTP manager logs command did not expose daemon diagnostics")
            daemon_log = run_command(
                child, "cat /home/root/orun-sftp-daemon.log", timeout=15
            )
            (log_path.parent / "sftp-daemon.log").write_text(daemon_log, encoding="utf-8")
            output = ""
            last_probe_error = ""
            for attempt in range(30):
                try:
                    output = run_command(
                        child, "ls /scheme/sftp/archive", timeout=20
                    )
                except RuntimeError as error:
                    last_probe_error = str(error)
                if "from-host.txt" in output:
                    break
                time.sleep(1)
                daemon_log = run_command(
                    child, "cat /home/root/orun-sftp-daemon.log", timeout=15
                )
                (log_path.parent / "sftp-daemon.log").write_text(daemon_log, encoding="utf-8")
            else:
                serial_log = log_path.read_text(
                    encoding="utf-8", errors="replace"
                )
                process_list = run_command(child, "ps", timeout=15)
                raise RuntimeError(
                    "SFTP scheme did not expose the remote directory after "
                    "30 readiness probes; "
                    f"last output: {output[-2000:]!r}; "
                    f"last probe error: {last_probe_error!r}; "
                    f"daemon log: {daemon_log[-4000:]!r}; "
                    f"process list: {process_list[-2000:]!r}; "
                    f"serial diagnostics: {serial_log[-4000:]!r}"
                )

            filesystem_checks: dict[str, dict[str, str]] = {}
            filesystem_failures: list[str] = []

            def record_command(
                check_id: str,
                command: str,
                *,
                timeout: int = 30,
                expected_status: int = 0,
                expected_output: str | None = None,
                forbidden_output: str | None = None,
            ) -> str | None:
                try:
                    output = run_command(
                        child,
                        command,
                        timeout=timeout,
                        expected_status=expected_status,
                    )
                    if expected_output is not None and expected_output not in output:
                        raise RuntimeError(
                            f"expected output {expected_output!r} was absent: {output[-2500:]!r}"
                        )
                    if forbidden_output is not None and forbidden_output in output:
                        raise RuntimeError(
                            f"forbidden output {forbidden_output!r} was present: {output[-2500:]!r}"
                        )
                    filesystem_checks[check_id] = {
                        "status": "passed",
                        "command": command,
                        "output": output[-2500:],
                    }
                    return output
                except Exception as error:
                    filesystem_checks[check_id] = {
                        "status": "failed",
                        "command": command,
                        "error": str(error),
                    }
                    filesystem_failures.append(f"{check_id}: {error}")
                    return None

            record_command(
                "remote_root_symlink_escape",
                "cat /scheme/sftp/archive/outside-link",
                expected_status=1,
                expected_output="Permission denied",
            )
            record_command(
                "dangling_symlink",
                "cat /scheme/sftp/archive/dangling-link",
                expected_status=1,
                expected_output="No such file or directory",
            )
            record_command(
                "host_file_read",
                "cat /scheme/sftp/archive/from-host.txt",
                expected_output="ORUN_FROM_HOST",
            )
            record_command(
                "guest_file_write",
                "echo ORUN_FROM_REDOX > /scheme/sftp/archive/from-redox.txt",
            )
            record_command(
                "guest_file_readback",
                "cat /scheme/sftp/archive/from-redox.txt",
                expected_output="ORUN_FROM_REDOX",
            )

            record_command(
                "remote_stat_directory",
                "ls -ld /scheme/sftp/archive",
                expected_output="/scheme/sftp/archive",
            )
            record_command(
                "remote_lstat_symlink",
                "test -L /scheme/sftp/archive/outside-link",

            )

            # Exercise both local and remote rename paths independently.
            # The guest-side local operation distinguishes Redox syscall ABI
            # failures from failures specific to the SFTP scheme.
            record_command(
                "local_rename_create",
                "mkdir -p /home/user && echo ORUN_LOCAL_RENAME > /home/user/.orun-local-rename-source.txt",
            )
            record_command(
                "local_rename",
                "mv /home/user/.orun-local-rename-source.txt /home/user/.orun-local-rename-target.txt",
            )
            record_command(
                "local_rename_readback",
                "cat /home/user/.orun-local-rename-target.txt",
                expected_output="ORUN_LOCAL_RENAME",
            )

            record_command(
                "remote_rename_absolute_create",
                "echo ORUN_RENAME_ABSOLUTE > /scheme/sftp/archive/rename-absolute-source.txt",
            )
            record_command(
                "remote_rename_absolute",
                "mv /scheme/sftp/archive/rename-absolute-source.txt "
                "/scheme/sftp/archive/rename-absolute-target.txt",
            )
            record_command(
                "remote_rename_absolute_readback",
                "cat /scheme/sftp/archive/rename-absolute-target.txt",
                expected_output="ORUN_RENAME_ABSOLUTE",
            )

            record_command(
                "remote_rename_relative_create",
                "echo ORUN_RENAME_RELATIVE > /scheme/sftp/archive/rename-relative-source.txt",
            )
            record_command(
                "remote_rename_relative",
                "cd /scheme/sftp/archive && mv rename-relative-source.txt rename-relative-target.txt && cd /home/root",
            )
            record_command(
                "remote_rename_relative_readback",
                "cat /scheme/sftp/archive/rename-relative-target.txt",
                expected_output="ORUN_RENAME_RELATIVE",
            )

            record_command(
                "truncate_create",
                "echo TRUNCATE_BEFORE > /scheme/sftp/archive/truncate-test.txt",
            )
            record_command(
                "truncate_existing",
                "echo TRUNCATE_AFTER > /scheme/sftp/archive/truncate-test.txt",
            )
            truncate_output = record_command(
                "truncate_readback",
                "cat /scheme/sftp/archive/truncate-test.txt",
                expected_output="TRUNCATE_AFTER",
                forbidden_output="TRUNCATE_BEFORE",
            )
            record_command(
                "truncate_cleanup",
                "rm -f /scheme/sftp/archive/truncate-test.txt",
            )

            record_command(
                "append_create",
                "echo ORUN_APPEND_FIRST > /scheme/sftp/archive/append-test.txt",
            )
            record_command(
                "append_write",
                "echo ORUN_APPEND_SECOND >> /scheme/sftp/archive/append-test.txt",
            )
            append_output = record_command(
                "append_readback",
                "cat /scheme/sftp/archive/append-test.txt",
                expected_output="ORUN_APPEND_SECOND",
            )
            if append_output is not None and (
                "ORUN_APPEND_FIRST" not in append_output
                or append_output.index("ORUN_APPEND_FIRST") > append_output.index("ORUN_APPEND_SECOND")
            ):
                filesystem_checks["append_order"] = {
                    "status": "failed",
                    "command": "cat /scheme/sftp/archive/append-test.txt",
                    "error": "append did not preserve the expected write order",
                }
                filesystem_failures.append("append_order: append did not preserve the expected write order")
            elif append_output is not None:
                filesystem_checks["append_order"] = {
                    "status": "passed",
                    "command": "cat /scheme/sftp/archive/append-test.txt",
                    "output": append_output[-2500:],
                }
            record_command(
                "append_cleanup",
                "rm -f /scheme/sftp/archive/append-test.txt",
            )

            record_command(
                "unlink_create",
                "echo DELETE_ME > /scheme/sftp/archive/delete-me.txt",
            )
            record_command(
                "remote_unlink",
                "rm /scheme/sftp/archive/delete-me.txt",
            )
            record_command(
                "remote_unlink_verify",
                "test -e /scheme/sftp/archive/delete-me.txt",
                expected_status=1,
            )
            record_command(
                "remote_mkdir",
                "mkdir /scheme/sftp/archive/guest-dir",
            )
            record_command(
                "remote_rmdir",
                "rmdir /scheme/sftp/archive/guest-dir",
            )
            record_command(
                "remote_rmdir_verify",
                "test -d /scheme/sftp/archive/guest-dir",
                expected_status=1,
            )

            (log_path.parent / "sftp-guest-checks.json").write_text(
                json.dumps(
                    {
                        "checks": filesystem_checks,
                        "failures": filesystem_failures,
                    },
                    indent=2,
                ) + "\n",
                encoding="utf-8",
            )
            if filesystem_failures:
                raise RuntimeError(
                    "guest filesystem acceptance failures (all checks continued): "
                    + " | ".join(filesystem_failures)
                )

            daemon_log = run_command(
                child, "cat /home/root/orun-sftp-daemon.log", timeout=15
            )
            (log_path.parent / "sftp-daemon.log").write_text(daemon_log, encoding="utf-8")
            child.sendcontrol("a")
            child.send("x")
            child.expect(pexpect.EOF, timeout=20)
        except (pexpect.TIMEOUT, pexpect.EOF) as error:
            raise RuntimeError(
                f"Redox guest SFTP scheme contract failed; inspect {log_path}"
            ) from error
        finally:
            # Always take the daemon log after the operation that failed. The
            # readiness-loop snapshot is insufficient: subsequent OPEN/WRITE
            # diagnostics are appended while the guest contract is running.
            if child.isalive():
                try:
                    latest_log = run_command(
                        child, "cat /home/root/orun-sftp-daemon.log", timeout=10
                    )
                    if latest_log:
                        daemon_log = latest_log
                except Exception as log_error:
                    daemon_log = (
                        daemon_log
                        + "\\n"
                        + f"[guest daemon log refresh failed: {log_error}]"
                    )
            if daemon_log:
                (log_path.parent / "sftp-daemon.log").write_text(daemon_log, encoding="utf-8")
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
    try:
        run_guest(checkout, image, args.repo_url, evidence / "sftp-guest.console.log", args.timeout)
    except Exception as error:
        check_path = evidence / "sftp-guest-checks.json"
        filesystem_evidence = (
            json.loads(check_path.read_text(encoding="utf-8"))
            if check_path.is_file()
            else None
        )
        (evidence / "sftp-guest-results.json").write_text(
            json.dumps({
                "schema_version": 1,
                "result": "failed",
                "redox_revision": os.environ.get("REDOX_REVISION", "unknown"),
                "package_source_revision": os.environ.get("GITHUB_SHA", "unknown"),
                "image_sha256": digest,
                "started_epoch": started,
                "finished_epoch": time.time(),
                "failure": str(error),
                "filesystem_evidence": filesystem_evidence,
            }, indent=2) + "\n",
            encoding="utf-8",
        )
        raise
    finished = time.time()
    checks = [
        "compatible_package_repository_verified",
        "guest_package_repository_install",
        "libssh2_guest_transport",
        "wrong_host_key_rejected",
        "password_authentication",
        "sftp_subsystem_and_scheme_registration",
        "remote_directory_listing",
        "remote_root_symlink_escape_rejected",
        "dangling_symlink_returns_enoent",
        "host_file_read",
        "guest_file_write_and_readback",
        "remote_stat_directory",
        "remote_lstat_symlink",
        "local_rename",
        "existing_file_truncate",
        "append_preserves_write_order",
        "remote_rename_absolute",
        "remote_rename_absolute_readback",
        "remote_rename_relative",
        "remote_rename_relative_readback",
        "remote_unlink",
        "remote_mkdir_and_rmdir",
    ]
    (evidence / "sftp-guest-results.json").write_text(
        json.dumps({
            "schema_version": 1,
            "result": "passed",
            "redox_revision": os.environ.get("REDOX_REVISION", "unknown"),
            "package_source_revision": os.environ.get("GITHUB_SHA", "unknown"),
            "image_sha256": digest,
            "started_epoch": started,
            "finished_epoch": finished,
            "checks": [{"id": check, "status": "passed"} for check in checks],
        }, indent=2) + "\n",
        encoding="utf-8",
    )
    (evidence / "sftp-guest.env").write_text(
        "\n".join(
            [
                f"redox_revision={os.environ.get('REDOX_REVISION', 'unknown')}",
                f"package_source_revision={os.environ.get('GITHUB_SHA', 'unknown')}",
                f"image_path={image}",
                f"image_sha256={digest}",
                "qemu_network=user-mode-e1000",
                "host_endpoint=10.0.2.2:2222",
                f"package_repository={args.repo_url}",
                "package_repository_test=passed",
                "guest_package_repository_install=passed",
                "libssh2_guest_transport=passed",
                "guest_scheme=/scheme/sftp/archive",
                "ssh_host_key_pinning_acceptance=passed",
                "ssh_wrong_host_key_rejection=passed",
                "password_authentication=passed",
                "dangling_symlink=passed",
                "remote_file_read=passed",
                "remote_file_write=passed",
                "remote_file_truncate=passed",
                "remote_rename_absolute=passed",
                "remote_rename_relative=passed",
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
