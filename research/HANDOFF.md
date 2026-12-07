# Warp Pi handoff · 2026-12-06

**Pi recovered after its idle adapter exited in the local headless check.** After a successful turn,
the active conversation offers **Run Pi follow-up**. Warp sends the next fixture prompt
through the same ACP session. If the adapter has exited, Warp starts a replacement in the
original working directory and checks the replayed user prompts before sending the follow-up. The original launch control starts a fresh
conversation. Closing the pane releases its adapter.

## Verify without taking over a tab

Run from the repository root. The pinned packages are installed under `.note/runtime-probe`
in this checkout. The fixture uses test windows in memory, real Pi adapters, and a loopback
provider. It does not need mouse clicks, keystrokes, or a provider login.

```sh
source ~/.cargo/env
CARGO_INCREMENTAL=0 CARGO_PROFILE_TEST_DEBUG=0 \
  .note/runtime-probe/node_modules/node/bin/node research/scripts/pi-acp-context.cjs
```

The six-request run confirmed that Beta retained its prior replies across an adapter
restart. Removing its transcript first caused the follow-up to stop before submission.
After the file was restored, the next attempt kept Beta’s session and conversation IDs
under a new PID. Alpha kept its original instructions through its tool call, and a fresh
Beta launch started clean. [Recovery results](experiments/2026-12-06-pi-project-context.md#idle-adapter-recovery)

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

The fixture sends an explicit follow-up after a completed turn. It checks the adapter
PID, ACP session ID, Warp conversation ID, displayed user queries, and the actual
provider messages. Recovery currently covers an adapter exit between completed turns while Warp stays open.
The next headless experiment is an adapter exit during a turn. Check that Warp marks
the interrupted turn and surfaces an uncertain tool outcome without resubmitting the prompt.
The headless run uses two in-memory windows and a loopback provider.
[Native test](../app/src/ai/agent_sdk/driver/harness/acp/attended_tests.rs) ·
[Provider request checks](scripts/pi-acp-context.cjs)

The attended entry point gets its working directory from the visible terminal, binds its
AI controller to a new conversation, and opens the conversation view. It starts the
opt-in adapter directly over stdio. The unattended ACP runner uses a terminal driver,
a bridge, and server conversation registration. The hidden-child launcher still handles
delegated terminal processes. [Desktop implementation](../app/src/ai/agent_sdk/driver/harness/acp/attended.rs)

## Working agreements and later scope

- Keep docs current as work lands. Commit after every command that changes project
  files, push completed work to the fork’s `origin/master`, and verify the working tree.
  Follow the repository’s targeted validation order. [Repository instructions](../AGENTS.md)
- Leave Codex signed in. The earlier logout request was withdrawn. Use the local
  fixture for this milestone. A live provider or billing route requires an explicit choice.
- The first dashboard target is two manually created agents with independent conversations
  and a shared, versioned project context. Native context delivery, session recovery,
  provider handoff and delegated children have separate acceptance criteria. Runtime
  selection remains open. [Workspace defaults](decisions/002-workspace-contract.md)
  · [Runtime decision](decisions/001-runtime.md) · [Roadmap](14-build-plan.md)
