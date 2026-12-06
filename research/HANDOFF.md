# Warp Pi handoff · 2026-12-06

**Resume with native Pi write approvals in the Warp desktop conversation pane.** The last
verified implementation and experiment report are on the fork’s `master` branch at
`2c7267d`. The terminal and bridge experiments passed. The native approval controls are
the next implementation task.

## What already works

| Surface | Verified result |
| --- | --- |
| Warp OSS on macOS arm64 | The unchanged app built. Two terminal panes ran independent commands, and a clean restart restored a command block in each pane. [Build and profile instructions](02-build.md) |
| Standalone runtimes | Codex and Claude initialized. Pi 1.8.0 with pi-acp 0.0.35 on Node 22.19.0 initialized and created a local fixture session. Provider billing and live inference remain unverified. [Runtime preflight](experiments/2026-12-06-runtime-preflight.md) |
| Concurrent Pi turns | Both agents streamed loopback replies. Alpha acknowledged cancellation and Beta finished in three consecutive runs. Use one pi-acp process per active agent with this adapter version. [Cancellation experiment](experiments/2026-12-06-pi-cancellation.md) |
| Attended write in Warp terminals | Each pane’s research client displayed its own pending request. Cancel and deny left Alpha’s temporary marker absent. Approving Beta wrote the expected contents. A separate two-session run verified cancel and allow through the compiled Warp ACP bridge. [Pane approval experiment](experiments/2026-12-06-pi-pane-approval.md) |

Warp can already serve as the terminal for development, including running Codex, tests,
and Git. The dashboard milestone adds agent controls to Warp’s own conversation view.

## First change in the next session

1. Trace how an attended Pi run gets bound to its Warp conversation and terminal driver.
   The existing local child launcher filters out Pi. The compiled bridge experiment
   supplied its own client, so the native launch and conversation binding still need
   verification. [Local child launcher](../app/src/pane_group/pane/local_harness_launch.rs)
2. In the attended path, keep the incoming ACP permission request pending and show
   **Allow once**, **Deny**, and **Cancel turn** in the originating conversation. Bind the
   action to that conversation, ACP session, and request ID when the request arrives.
   Keyboard focus can move to another pane while the request is pending.
3. Resolve each request once. Allow once grants the displayed operation. Deny rejects it.
   Cancel turn retires that turn’s prompt and cancels the turn. A late click after
   cancellation must have no effect. Preserve explicit policy denials.
4. Exercise the native controls with the existing loopback write fixture and update the
   [validation ledger](13-validation.md) with the observed file contents and turn outcomes.

**Where to start reading.** In `acp/mod.rs`, `agent_request_handler` dispatches permission
requests and `answer_permission_request` applies the unattended policy. Pi reports the
fixture confirmation as tool kind `other`, which that handler currently allows. The
connection already tracks pending requests and supports session-scoped cancellation.
An existing regression test exercises cancellation while another session has a pending
request, including a late handler answer. [Handler](../app/src/ai/agent_sdk/driver/harness/acp/mod.rs)
· [Policy](../app/src/ai/agent_sdk/driver/harness/acp/policy.rs)
· [Connection](../app/src/ai/agent_sdk/driver/harness/acp/connection.rs)
· [Connection tests](../app/src/ai/agent_sdk/driver/harness/acp/connection_tests.rs)

## Native acceptance test

Open Alpha and Beta and wait for both conversations to display a pending write. Verify
both marker files are absent. Cancel Alpha, then attempt to act on its retired request.
Alpha must report `cancelled` and its file must remain absent. Beta must still be waiting.
Approve Beta once and verify its marker contains `beta` and its turn ends with `end_turn`.
In a separate run, deny a pending write and verify its marker stays absent. Record which
native controls were used. The existing reference client prints its own prompt.

To reproduce the reference behavior, run these commands from the repository root, one in
each terminal pane. The preflight report above contains the pinned package install command
for a fresh checkout. The local model endpoint uses synthetic replies and temporary homes.

```sh
.note/runtime-probe/node_modules/node/bin/node research/scripts/pi-acp-pane.cjs alpha
.note/runtime-probe/node_modules/node/bin/node research/scripts/pi-acp-pane.cjs beta
```

Append `target/debug/bundle/osx/WarpOss.app/Contents/MacOS/warp-oss` to each command
to exercise the compiled bridge. The development profile used was `warp-pi-research`.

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
