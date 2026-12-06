#!/usr/bin/env python3
"""Probe an installed Codex app-server without authentication or model requests."""

import json
import os
from pathlib import Path
import selectors
import shutil
import subprocess
import tempfile
import time


def main():
    executable = shutil.which("codex")
    if not executable:
        raise SystemExit("codex is not installed")

    with tempfile.TemporaryDirectory(prefix="warp-pi-handshake-") as directory:
        root = Path(directory)
        config = root / "codex"
        config.mkdir()
        (config / "config.toml").write_text(
            'cli_auth_credentials_store = "file"\n'
            "[analytics]\nenabled = false\n"
            "[feedback]\nenabled = false\n"
        )
        # An allowlist excludes inherited credentials and provider endpoint overrides.
        environment = {
            name: os.environ[name]
            for name in ("PATH", "HOME", "TMPDIR", "LANG", "SYSTEMROOT")
            if name in os.environ
        }
        environment["CODEX_HOME"] = str(config)
        version = subprocess.run(
            [executable, "--version"],
            env=environment,
            cwd=root,
            capture_output=True,
            text=True,
            check=True,
            timeout=10,
        ).stdout.strip()
        report = {"version": version, "requests": ["initialize", "initialized"]}
        with (root / "stderr.log").open("w+") as errors:
            process = subprocess.Popen(
                [executable, "app-server", "--listen", "stdio://"],
                cwd=root,
                env=environment,
                stdin=subprocess.PIPE,
                stdout=subprocess.PIPE,
                stderr=errors,
            )
            try:
                request = {
                    "id": 1,
                    "method": "initialize",
                    "params": {
                        "clientInfo": {
                            "name": "warp_pi_research",
                            "version": "0.1.0",
                        }
                    },
                }
                process.stdin.write((json.dumps(request) + "\n").encode())
                process.stdin.flush()
                pending = b""
                deadline = time.monotonic() + 20
                with selectors.DefaultSelector() as selector:
                    selector.register(process.stdout, selectors.EVENT_READ)
                    while "initialize_result" not in report:
                        remaining = deadline - time.monotonic()
                        if remaining <= 0 or not selector.select(remaining):
                            raise RuntimeError("initialize timed out")
                        chunk = os.read(process.stdout.fileno(), 65536)
                        if not chunk:
                            raise RuntimeError(
                                "app-server closed stdout before initialize"
                            )
                        pending += chunk
                        if len(pending) > 1024 * 1024:
                            raise RuntimeError("unexpectedly large protocol response")
                        while b"\n" in pending:
                            line, pending = pending.split(b"\n", 1)
                            message = json.loads(line)
                            if message.get("id") == 1:
                                if "error" in message:
                                    raise RuntimeError(
                                        "initialize returned a protocol error"
                                    )
                                report["initialize_result"] = message["result"]
                process.stdin.write(b'{"method":"initialized"}\n')
                process.stdin.flush()
                process.stdin.close()
                process.wait(timeout=10)
                report["exit_code"] = process.returncode
                report["status"] = "passed" if process.returncode == 0 else "failed"
            except (RuntimeError, subprocess.TimeoutExpired, BrokenPipeError) as error:
                report["status"] = "failed"
                report["failure"] = str(error)
            finally:
                if process.poll() is None:
                    process.terminate()
                    try:
                        process.wait(timeout=5)
                    except subprocess.TimeoutExpired:
                        process.kill()
                        process.wait(timeout=5)
                process.stdout.close()
                if not process.stdin.closed:
                    process.stdin.close()
                report["stderr_bytes"] = errors.tell()
        # Initialization may include machine-specific paths; keep artifacts portable.
        output = json.dumps(report, indent=2).replace(
            directory, "<temporary-directory>"
        )
        if os.environ.get("HOME"):
            output = output.replace(os.environ["HOME"], "<user-home>")
        print(output)
        return 0 if report["status"] == "passed" else 1


if __name__ == "__main__":
    raise SystemExit(main())
