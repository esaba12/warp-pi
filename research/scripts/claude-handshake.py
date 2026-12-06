#!/usr/bin/env python3
"""Initialize unmodified Claude Code in bare mode without a user/model request."""

import json
import os
import shutil
import subprocess
import tempfile


def main():
    executable = shutil.which("claude")
    if not executable:
        raise SystemExit("claude is not installed")
    with tempfile.TemporaryDirectory(prefix="warp-pi-claude-") as directory:
        environment = {
            name: os.environ[name]
            for name in ("HOME", "PATH", "TMPDIR", "LANG")
            if name in os.environ
        }
        environment["CLAUDE_CONFIG_DIR"] = directory
        environment["CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC"] = "1"
        command = [
            executable,
            "--bare",
            "--print",
            "--input-format",
            "stream-json",
            "--output-format",
            "stream-json",
            "--verbose",
            "--setting-sources",
            "",
            "--strict-mcp-config",
            "--mcp-config",
            '{"mcpServers":{}}',
            "--tools",
            "",
            "--no-session-persistence",
        ]
        request = {
            "type": "control_request",
            "request_id": "warp-pi-init",
            "request": {"subtype": "initialize"},
        }
        result = subprocess.run(
            command,
            input=json.dumps(request) + "\n",
            capture_output=True,
            text=True,
            cwd=directory,
            env=environment,
            timeout=25,
        )
        responses = [json.loads(line) for line in result.stdout.splitlines()]
        response = next(
            (
                message["response"]
                for message in responses
                if message.get("type") == "control_response"
                and message.get("response", {}).get("request_id") == "warp-pi-init"
            ),
            {},
        )
        data = response.get("response", {})
        account = data.get("account", {})
        passed = (
            result.returncode == 0
            and response.get("subtype") == "success"
            and account.get("tokenSource") == "none"
        )
        report = {
            "status": "passed" if passed else "failed",
            "version": data.get("claude_code_version"),
            "requests": ["control_request:initialize"],
            "response_subtype": response.get("subtype"),
            "token_source": account.get("tokenSource"),
            "permission_mode": data.get("current_permission_mode"),
            "session_state": data.get("session_state"),
            "capabilities": data.get("capabilities"),
            "exit_code": result.returncode,
            "stderr_bytes": len(result.stderr.encode()),
        }
        print(json.dumps(report, indent=2))
        return 0 if passed else 1


if __name__ == "__main__":
    raise SystemExit(main())
