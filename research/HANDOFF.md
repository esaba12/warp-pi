# Warp Pi handoff · 2026-12-06

**Resume with session ownership between turns.** Two attended Pi test panes now pin shared
project instructions independently. The repeatable headless check runs the real adapters
without opening Warp or taking focus. [Context acceptance run](experiments/2026-12-06-pi-project-context.md)

## What already works

| Surface | Verified result |
| --- | --- |
| Warp OSS on macOS arm64 | The unchanged app built. Two terminal panes ran independent commands, and a clean restart restored a command block in each pane. [Build and profile instructions](02-build.md) |
| Standalone runtimes | Codex and Claude initialized. Pi 1.8.0 with pi-acp 0.0.35 on Node 22.19.0 initialized and created a local fixture session. Provider billing and live inference remain unverified. [Runtime preflight](experiments/2026-12-06-runtime-preflight.md) |
| Concurrent Pi turns | Both agents streamed loopback replies. Alpha acknowledged cancellation and Beta finished in three consecutive runs. Use one pi-acp process per active agent with this adapter version. [Cancellation experiment](experiments/2026-12-06-pi-cancellation.md) |
| Attended write in Warp terminals | Each pane’s research client displayed its own pending request. Cancel and deny left Alpha’s temporary marker absent. Approving Beta wrote the expected contents. A separate two-session run verified cancel and allow through the compiled Warp ACP bridge. [Pane approval experiment](experiments/2026-12-06-pi-pane-approval.md) |

Warp can already serve as the terminal for development, including running Codex, tests,
and Git. The dashboard milestone adds agent controls to Warp’s own conversation view.

## Next local experiment

Keep a manually launched agent's Pi session and native conversation available for a
follow-up task. Preserve its private history and pin the current shared revision at
each turn boundary. Check that a sibling still sees only its own history. The current
context fixture starts a new adapter per launch and proves revision pinning inside a
single turn across a model/tool round trip. Use the headless acceptance command for
this work. [Commands and evidence](experiments/2026-12-06-pi-project-context.md)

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
