# Warp Pi handoff · 2026-12-06

**Next task: send Beta a second prompt through its existing Pi session and Warp conversation.**
The last verified implementation is `74f1e58` on the fork’s `master` branch. Beta currently
starts a new adapter and conversation for its second task. Alpha already keeps its instructions
pinned across a tool call while Beta picks up updated instructions.

## Verify without taking over a tab

Run from the repository root. The pinned packages are installed under `.note/runtime-probe`
in this checkout. The fixture uses test windows in memory, real Pi adapters, and a loopback
provider. It does not need mouse clicks, keystrokes, or a provider login.

```sh
source ~/.cargo/env
CARGO_INCREMENTAL=0 CARGO_PROFILE_TEST_DEBUG=0 \
  .note/runtime-probe/node_modules/node/bin/node research/scripts/pi-acp-context.cjs
```

The last run observed `JUNIPER-41` in both initial requests, `COBALT-82` in Beta’s new
task, and `JUNIPER-41` again in Alpha’s tool-result request. The conversation labels
matched and all four requests passed the sibling-history check. The regular ACP suite
passed 219 tests, the opt-in headless test passed separately, and targeted Clippy passed.
[Full results and prerequisites](experiments/2026-12-06-pi-project-context.md)

## What already works

| Surface | Verified result |
| --- | --- |
| Warp OSS on macOS arm64 | The unchanged app built. Two terminal panes ran independent commands, and a clean restart restored a command block in each pane. [Build and profile instructions](02-build.md) |
| Standalone runtimes | Codex and Claude initialized. Pi 1.8.0 with pi-acp 0.0.35 on Node 22.19.0 initialized and created a local fixture session. Provider billing and live inference remain unverified. [Runtime preflight](experiments/2026-12-06-runtime-preflight.md) |
| Concurrent Pi turns | Both agents streamed loopback replies. Alpha acknowledged cancellation and Beta finished in three consecutive runs. Use one pi-acp process per active agent with this adapter version. [Cancellation experiment](experiments/2026-12-06-pi-cancellation.md) |
| Attended write in Warp terminals | Each pane’s research client displayed its own pending request. Cancel and deny left Alpha’s temporary marker absent. Approving Beta wrote the expected contents. A separate two-session run verified cancel and allow through the compiled Warp ACP bridge. [Pane approval experiment](experiments/2026-12-06-pi-pane-approval.md) |

Native **Allow once**, **Deny**, and **Cancel turn** also passed in the macOS desktop app.
[Native approval acceptance run](experiments/2026-12-06-native-pi-approval.md)

## Next local experiment

1. Trace the lifetime in `start_in_directory` and `run`. Today the runner closes the
   connection after the prompt returns, and the completion callback unbinds the conversation.
   Keep the adapter, ACP session ID, and native conversation ID available for Beta’s follow-up.
2. Extend the headless fixture. Give Beta a private value on turn one, change the shared
   instructions while Alpha is waiting, and send Beta a second prompt. Verify the same
   session and conversation IDs, Beta’s own earlier value, and the new revision label.
   Alpha’s in-flight turn should retain its original label and receive none of Beta’s history.
3. Keep the existing fresh-launch isolation case. It checks that creating a new conversation
   starts with fresh history. Record the follow-up result separately. [Native test](../app/src/ai/agent_sdk/driver/harness/acp/attended_tests.rs) · [Provider request checks](scripts/pi-acp-context.cjs)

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
