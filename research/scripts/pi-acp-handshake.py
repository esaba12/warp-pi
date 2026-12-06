#!/usr/bin/env python3
"""Probe pinned Pi and ACP packages using temporary state and no inference."""

import argparse
import json
import os
from pathlib import Path
import selectors
import subprocess
import tempfile
import time


def read_message(selector, process, pending, timeout=20):
    deadline = time.monotonic() + timeout
    while time.monotonic() < deadline:
        while b"\n" in pending:
            line, _, rest = pending.partition(b"\n")
            pending[:] = rest
            if line.strip():
                return json.loads(line)
        if not selector.select(deadline - time.monotonic()):
            break
        chunk = os.read(process.stdout.fileno(), 65536)
        if not chunk:
            raise RuntimeError("ACP process closed stdout")
        pending.extend(chunk)
    raise RuntimeError("timed out waiting for ACP response")


def send(process, method, request_id, params=None):
    message = {"jsonrpc": "2.0", "method": method}
    if request_id is not None:
        message["id"] = request_id
    if params is not None:
        message["params"] = params
    process.stdin.write((json.dumps(message) + "\n").encode())
    process.stdin.flush()


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument(
        "--fixture-model",
        action="store_true",
        help="advertise a local fixture model without running inference",
    )
    args = parser.parse_args()
    node = (
        Path(__file__).resolve().parents[2]
        / ".note/runtime-probe/node_modules/node/bin/node"
    )
    adapter = (
        Path(__file__).resolve().parents[2]
        / ".note/runtime-probe/node_modules/pi-acp/dist/index.js"
    )
    pi = (
        Path(__file__).resolve().parents[2]
        / ".note/runtime-probe/node_modules/@earendil-works/pi-coding-agent/dist/bundle/cli.js"
    )
    if not node.is_file() or not adapter.is_file() or not pi.is_file():
        raise SystemExit("run the pinned Node, Pi, and pi-acp installs first")

    with tempfile.TemporaryDirectory(prefix="warp-pi-acp-") as directory:
        root = Path(directory)
        agent_dir = root / "agent"
        session_dir = root / "sessions"
        if args.fixture_model:
            agent_dir.mkdir()
            provider = {
                "baseUrl": "http://127.0.0.1:1/v1",
                "api": "openai-completions",
                "apiKey": "research-fixture",
                "models": [{"id": "offline-test"}],
            }
            (agent_dir / "models.json").write_text(
                json.dumps({"providers": {"fixture": provider}})
            )
        env = {
            "PATH": f"{node.parent}:{os.environ.get('PATH', '')}",
            "HOME": str(root),
            "TMPDIR": str(root),
            "LANG": "C.UTF-8",
            "PI_CODING_AGENT_DIR": str(agent_dir),
            "PI_CODING_AGENT_SESSION_DIR": str(session_dir),
            "PI_ACP_PI_COMMAND": str(pi),
            "PI_OFFLINE": "1",
            "PI_ACP_ENABLE_EMBEDDED_CONTEXT": "false",
        }
        report = {
            "node": subprocess.run(
                [str(node), "--version"],
                capture_output=True,
                text=True,
                check=True,
                timeout=10,
            ).stdout.strip(),
            "pi": subprocess.run(
                [str(node), str(pi), "--version"],
                capture_output=True,
                text=True,
                check=True,
                timeout=10,
                env=env,
                cwd=root,
            ).stdout.strip(),
            "pi_acp": "0.0.35",
            "requests": ["initialize", "session/new"],
        }
        with (root / "stderr.log").open("w+") as errors:
            process = subprocess.Popen(
                [str(node), str(adapter)],
                cwd=root,
                env=env,
                stdin=subprocess.PIPE,
                stdout=subprocess.PIPE,
                stderr=errors,
            )
            pending = bytearray()
            try:
                with selectors.DefaultSelector() as selector:
                    selector.register(process.stdout, selectors.EVENT_READ)
                    send(
                        process,
                        "initialize",
                        1,
                        {
                            "protocolVersion": 1,
                            "clientInfo": {
                                "name": "warp-pi-research",
                                "version": "0.1.0",
                            },
                            "clientCapabilities": {},
                        },
                    )
                    init = read_message(selector, process, pending)
                    if init.get("id") != 1 or "error" in init:
                        raise RuntimeError("ACP initialize failed")
                    report["protocol_version"] = init["result"]["protocolVersion"]
                    report["agent_info"] = init["result"].get("agentInfo")
                    send(
                        process,
                        "session/new",
                        2,
                        {
                            "cwd": str(root),
                            "mcpServers": [],
                        },
                    )
                    session = read_message(selector, process, pending, timeout=30)
                    if session.get("id") != 2 or "error" in session:
                        error = session.get("error", {}).get(
                            "message", "unknown ACP error"
                        )
                        raise RuntimeError(f"ACP session/new failed: {error}")
                    result = session.get("result", {})
                    report["session_created"] = bool(result.get("sessionId"))
                    report["available_model_count"] = len(
                        result.get("models", {}).get("availableModels", [])
                    )
                    if args.fixture_model:
                        model_ids = [
                            model["modelId"]
                            for model in result["models"]["availableModels"]
                        ]
                        if "fixture/offline-test" not in model_ids:
                            raise RuntimeError(
                                "fixture model absent from session response"
                            )
                        report["fixture_model"] = "fixture/offline-test"
                    report["status"] = (
                        "passed" if report["session_created"] else "failed"
                    )
                    process.stdin.close()
                    process.wait(timeout=10)
                    report["exit_code"] = process.returncode
                    if process.returncode:
                        report["status"] = "failed"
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
                errors.seek(0)
                report["stderr"] = (
                    errors.read()
                    .replace(directory, "<temporary-directory>")
                    .splitlines()[-8:]
                )
        print(json.dumps(report, indent=2))
        return 0 if report.get("status") == "passed" else 1


if __name__ == "__main__":
    raise SystemExit(main())
