# Warp Pi handoff · 2026-12-06

**Handoff is available in the opt-in attended Pi pane.** Click it while idle, streaming,
waiting for approval, or interrupted. Warp captures a compact prompt, stops any current
turn, and opens a fresh Pi session and Warp conversation in the same pane. The exact
opening prompt is visible in the destination. The source remains in conversation history.

## Verify without taking over a tab

Run from the repository root. The pinned packages are installed under `.note/runtime-probe`
in this checkout. The fixture uses test windows in memory, real Pi adapters, and a loopback
provider. It does not need mouse clicks, keystrokes, or a provider login.

```sh
source ~/.cargo/env
CARGO_INCREMENTAL=0 CARGO_PROFILE_TEST_DEBUG=0 \
  .note/runtime-probe/node_modules/node/bin/node research/scripts/pi-acp-context.cjs
```

The eleven-request run covers four handoffs, a failed launch, duplicate clicks,
same-session follow-ups, idle recovery, an interrupted write, and fresh-launch isolation.
On a long fixture, the first handoff reduced the serialized provider messages from
63,277 bytes to 3,703 bytes while preserving the goal, earlier private evidence,
current instructions, and unknown write outcome.
[Headless handoff results](experiments/2026-12-06-pi-project-context.md#compact-handoff)

## What already works

| Surface | Verified result |
| --- | --- |
| Warp OSS on macOS arm64 | The unchanged app built. Two terminal panes ran independent commands, and a clean restart restored a command block in each pane. [Build and profile instructions](02-build.md) |
| Standalone runtimes | Codex and Claude initialized. Pi 1.8.0 with pi-acp 0.0.35 on Node 22.19.0 initialized and created a local fixture session. Provider billing and live inference remain unverified. [Runtime preflight](experiments/2026-12-06-runtime-preflight.md) |
| Concurrent Pi turns | Both agents streamed loopback replies. Alpha acknowledged cancellation and Beta finished in three consecutive runs. Use one pi-acp process per active agent with this adapter version. [Cancellation experiment](experiments/2026-12-06-pi-cancellation.md) |
| Attended write in Warp terminals | Each pane’s research client displayed its own pending request. Cancel and deny left Alpha’s temporary marker absent. Approving Beta wrote the expected contents. A separate two-session run verified cancel and allow through the compiled Warp ACP bridge. [Pane approval experiment](experiments/2026-12-06-pi-pane-approval.md) |

Native **Allow once**, **Deny**, and **Cancel turn** also passed in the macOS desktop app.
[Native approval acceptance run](experiments/2026-12-06-native-pi-approval.md)

## Current experiment boundaries

Warp can reconnect to a session between completed turns while the pane stays open.
After an in-flight interruption, its history records the uncertainty. Restarting Warp
and restoring the interrupted conversation remains a separate persistence experiment.

The button runs in the attended Pi debug fixture. It uses bounded excerpts from Warp
history and needs no additional inference call. Actual billed usage and cross-runtime
handoffs remain open. The next UI check is button discovery and layout in the desktop pane.
[Handoff behavior and acceptance](14-build-plan.md#handoff-button-behavior-and-acceptance) ·
[Native test](../app/src/ai/agent_sdk/driver/harness/acp/attended_tests.rs) ·
[Provider request checks](scripts/pi-acp-context.cjs)

The attended entry point gets its working directory from the visible terminal, binds its
AI controller to a new conversation, and opens the conversation view. It starts the
opt-in adapter directly over stdio. The unattended ACP runner uses a terminal driver,
a bridge, and server conversation registration. The hidden-child launcher still handles
delegated terminal processes. [Desktop implementation](../app/src/ai/agent_sdk/driver/harness/acp/attended.rs)

## Working agreements and later scope

- Keep docs current as work lands. Commit after every command that changes project
  files, push completed work to `origin/master` in `esaba12/warp-pi-desktop`, and verify the working tree.
  The `fork` remote points to `esaba12/warp-pi` for upstream pull requests. `upstream` points to `warpdotdev/warp`.
  Follow the repository’s targeted validation order. [Repository instructions](../AGENTS.md)
- Leave Codex signed in. The earlier logout request was withdrawn. Use the local
  fixture for this milestone. A live provider or billing route requires an explicit choice.
- The first dashboard target is two manually created agents with independent conversations
  and a shared, versioned project context. Native context delivery, session recovery,
  provider handoff and delegated children have separate acceptance criteria. Runtime
  selection remains open. [Workspace defaults](decisions/002-workspace-contract.md)
  · [Runtime decision](decisions/001-runtime.md) · [Roadmap](14-build-plan.md)
