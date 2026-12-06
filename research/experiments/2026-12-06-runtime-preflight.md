# E00 — Local preflight and standalone runtime initialization

Date: 2026-12-06. Source checkout: `d864dc92ef8b5e4be13c4126e74200cb387dd5c9` plus
the research scripts added in this working change. Platform: macOS 15.7.3, arm64.
Status: macOS terminal split and clean restart passed. Standalone Codex and Claude
initialized. Pi ACP created a session with a local fixture model.

## Reproduction

```sh
bash research/scripts/preflight.sh
node --version
codex --version
claude --version
python3 research/scripts/codex-handshake.py
python3 research/scripts/claude-handshake.py
npm install --prefix .note/runtime-probe --save-exact node@22.19.0 @earendil-works/pi-coding-agent@1.8.0 pi-acp@0.0.35
python3 research/scripts/pi-acp-handshake.py  # expected exit 1 with no provider configured
python3 research/scripts/pi-acp-handshake.py --fixture-model
```

The Codex and Claude probes use temporary working/config directories and an environment allowlist. Codex uses temporary
`CODEX_HOME`, file-based credential storage, and disabled analytics/feedback. Claude uses
temporary `CLAUDE_CONFIG_DIR`, bare mode, no tools, no session persistence, empty setting
sources, and an empty strict MCP configuration. Temporary artifacts are removed on completion.
The real home location remains available to the binaries; this is configuration isolation,
not a filesystem sandbox audit. No claim is made about all machine-managed configuration.

The Pi probe uses Node 22.19.0, Pi 1.8.0, and pi-acp 0.0.35 installed under the ignored
`.note/runtime-probe` directory. All Pi agent/session state is pointed at a temporary
directory, with `PI_OFFLINE=1` and an environment allowlist that excludes provider keys.

## Observations

| Check | Result |
| --- | --- |
| Free disk | 34–35 GiB available, 92% used; improved from the earlier 13 GiB observation |
| Rust / Cargo / rustup | Installed: Rust 1.100.1, aarch64-apple-darwin |
| cargo-bundle | Installed: 0.11.0 using repository installer |
| Git LFS | Installed: 3.8.1; local hooks configured; all seven tracked LFS objects fetched; `git lfs fsck` passed |
| Xcode | 26.3, build 17C529 |
| Metal | Toolchain 17C7003j installed and `xcrun metal --version` passed |
| Disk during build | Build target reached 10 GiB; free space fell from 35 GiB to 21 GiB |
| Node / Pi / ACP | Pinned local Node 22.19.0, Pi 1.8.0, pi-acp 0.0.35 installed; pi-acp requires Node >=20 and Pi >=0.81 |
| Codex | 0.174.0; `initialize` response received, `initialized` sent, EOF shutdown exit 0, stderr 0 bytes |
| Claude Code | 2.1.337; `control_request:initialize` returned success, token source `none`, permission mode `default`, session `idle`, EOF shutdown exit 0, stderr 0 bytes |
| Pi ACP initialization | ACP protocol 1 initialized successfully and advertised pi-acp 0.0.35 |
| Pi ACP session creation | Failed as expected without provider credentials: `Authentication required: Configure an API key or log in with an OAuth provider.` No login or inference was attempted |
| Warp OSS build | `WarpOss.app` and DMG built successfully; Cargo completed in 2m35s; ad-hoc code signature verified |
| Warp OSS launch | Window opened at 1280×800, rendered first-run onboarding; log confirms terminal server, GPU renderer, SQLite, and workspace startup. Profile: `warp-pi-research` |
| Pi ACP fixture session | A temporary `models.json` advertised `fixture/offline-test` at a loopback endpoint with a dummy key. `session/new` returned a session ID and that single model. EOF exit 0, stderr empty. No prompt was sent. |
| Terminal input and split | At 20:48 UTC the first shell wrote `WARP_PANE_A`, Command-D dispatched `SplitPaneRight`, and the second shell wrote `WARP_PANE_B`. Both marker files contained their expected text. |
| Clean restart | At 20:48:50 UTC Command-Q shut down SQLite. At 20:49:00 the same profile dispatched `open_from_restored`, created two terminal models with one restored block each, and bootstrapped two fresh shells. |

Codex returned runtime identity and `unix`/`macos` platform fields. Claude returned capability
identifiers and a model menu, but neither an unauthenticated menu nor a capability identifier
proves account entitlement or working behavior. The stored probe summary omits model prices,
personal paths, process IDs, and generated session IDs.

No login, credential inspection, user prompt, model request, or tool request was issued.
The Claude probe's bare mode explicitly excludes OAuth/keychain authentication; it cannot
validate the intended subscription route. Neither official-agent probe uses Warp's Rust
adapter. The empty-config Pi run returned ACP error -32000. The fixture run completed a local
session lifecycle. Provider authentication and inference remain untested.

## Interpretation and next actions

The terminal baseline covers a clean quit and relaunch. Shell process continuity,
crash recovery, working agent conversations, and keychain/updater isolation remain open.
The standalone fixture session demonstrates local model discovery without inference.
The provider auth gate still applies when the model configuration is empty.

The primary remaining setup constraint is storage: 21 GiB remained after the first build,
and 10 GiB is currently in `target`. Measure clean rebuild and debug-symbol growth before
adding more toolchains. Follow with attended-approval and agent recovery fixtures through Warp. See
[runtime gate](../decisions/001-runtime.md) and
[workspace defaults](../decisions/002-workspace-contract.md).

## Protocol references

- [Codex initialization](https://learn.chatgpt.com/docs/app-server#initialization), read 2026-12-06.
- [Claude CLI reference](https://code.claude.com/docs/en/cli-reference), read 2026-12-06;
  installed `claude --help` confirms bare-mode auth restrictions.
- [Official Claude SDK client](https://github.com/anthropics/claude-agent-sdk-python/blob/main/src/claude_agent_sdk/_internal/client.py)
  initializes the control channel before sending user input. This moving source was inspected
  for protocol sequencing; the executable experiment is identified by CLI version above.
