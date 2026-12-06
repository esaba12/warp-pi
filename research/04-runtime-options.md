# R04 — Runtime options: reuse the Pi integration already in Warp

Date: 2026-12-06. Standalone Codex and Claude initialized, and Pi ACP created a fixture session.
See [E00](experiments/2026-12-06-runtime-preflight.md) and the open [G1 decision](decisions/001-runtime.md).

Update: subscription access is now an explicit requirement. Read
[R15 — subscription authentication](15-subscription-auth.md) before selecting a runtime:
OpenAI has an official direct plan-usage route, while the proposed Claude subscription
route preserves the unmodified Claude Code runtime. A Pi-only architecture must not be
selected on the assumption that both subscriptions are interchangeable API credentials.

## What this means in plain language

We do not have to start by teaching Warp how to talk to Pi. The checked-out Warp source
already has a Pi adapter that renders through its native conversation UI. Our first
experiment should be bringing that existing path into the proposed dashboard and checking
what it lacks. Writing a new RPC bridge is a fallback, not the starting assumption.

The dashboard still needs its own coordination layer: which agent belongs to which pane,
what context it received, what it is allowed to do, and how its findings reach the other
agents. Pi's conversation engine does not supply those product decisions automatically.

## Evidence and versions

- Warp source baseline: `46ce2b203bfefa4fb11b05abffcca2dc1d22f07f`.
- Pi source inspected: [`38884a82562f5dade0a86ba838e3c6c32c440462`](https://github.com/earendil-works/pi/tree/38884a82562f5dade0a86ba838e3c6c32c440462).
- Pi package metadata at that revision: `@earendil-works/pi-coding-agent` **1.8.0**;
  Node engine **>=22.19.0**. The local probe used this release with Node 22.19.0.
- Context7 was used for discovery; claims below were checked against pinned GitHub docs/source.
- The `pi-acp` repository's current `main` package metadata was also read: version 0.0.35,
  Node >=20. That adapter observation is not pinned and is not a compatibility guarantee.

## Existing Warp integration

| Evidence in Warp source | What it establishes | What it does not establish |
| --- | --- | --- |
| `app/src/ai/agent_sdk/driver/harness/mod.rs:388`, `:414` | Pi renders natively and is assigned ACP transport | A dashboard can launch it without current run/service setup |
| `app/src/ai/agent_sdk/driver/harness/acp/manifest.rs:254` | Default adapter executable is `pi-acp` | The adapter is installed or matches current Pi |
| `app/src/ai/agent_sdk/driver/harness/pi.rs:35` | Each run gets a private temporary agent directory and session directory | Durable local dashboard ownership is solved |
| `app/src/ai/agent_sdk/driver/harness/pi.rs:69`, `:120` | Configuration includes provider/model validation, credentials, MCP, and prompt setup | All provider/auth combinations work |
| `app/src/ai/agent_sdk/driver/harness/acp/model_config.rs:18` | Model and thought level are sent through advertised ACP config options; unsupported choices fail | An already-running pane can change model safely at any time |
| `app/src/ai/agent_sdk/driver/harness/pi_transcript.rs:47`, `:89` | Existing session-map discovery and transcript rehydration | Crash-safe restoration without external infrastructure |
| `app/src/ai/agent_sdk/driver/harness/acp/resume.rs:225` | Resume code has a Pi-specific transcript restoration branch | End-to-end recovery has been tested here |

In the installed pi-acp 0.0.35 bundle, both session creation and loading call
`closeAllExcept`. That method disposes the other sessions’ Pi processes. For the two-pane
experiment, launch one adapter process per active agent. With two processes, one active turn acknowledged cancellation while
the other finished streaming in three consecutive runs. Warp pane routing remains open.
See the [two-agent cancellation experiment](experiments/2026-12-06-pi-cancellation.md).

The adapter policy deserves special attention for an interactive dashboard:
`app/src/ai/agent_sdk/driver/harness/acp/policy.rs:1` explicitly describes unattended
behavior. Actions that would require approval in an attended native session can be allowed
there, while explicit denials remain enforced. We must implement and test the intended
attended approval behavior before presenting this path as equivalent to Warp's native
interactive permissions. Reusing a transport does not mean inheriting every policy unchanged.

## Candidate comparison

| Candidate | Likely advantage | Work to prove before selection |
| --- | --- | --- |
| Existing Warp + Pi ACP integration | Already has native rendering, settings, transcript and usage integration | Local launch, attended permissions, durable sessions, model changes, context injection, adapter compatibility |
| Extend Warp's native runtime | Reuses existing native tool execution and conversation behavior | Direct-provider/service independence and extensible model catalog; see R03/R05 |
| Direct Pi RPC per active agent | Official language-independent interface; explicit subprocess boundary | New Rust event bridge, permissions/tool bridge, session supervisor, overlap with existing ACP work |
| Custom sidecar using Pi SDK | Direct control over session creation, resources, custom tools, lifecycle | New IPC contract and service; packaging; concurrent-session isolation and failure recovery |

Recommendation: **test existing Pi ACP integration first**, in parallel with native-runtime
dependency analysis. Use direct RPC as a small reference experiment. Choose a custom SDK
sidecar only when an identified missing capability justifies owning that additional code.
This is a provisional recommendation, not the G1 architecture decision.

## What direct Pi RPC does and does not provide

The pinned [RPC guide](https://github.com/earendil-works/pi/blob/38884a82562f5dade0a86ba838e3c6c32c440462/packages/coding-agent/docs/rpc.md)
defines a long-lived subprocess with JSONL commands, responses, and events. Command IDs
correlate responses; response order is not guaranteed. `prompt` acceptance is not completion:
the UI should use `agent_settled` to know automatic recovery and queued work have finished.
Stdout must be drained continuously; protocol records split on LF, not arbitrary Unicode separators.

The [command union](https://github.com/earendil-works/pi/blob/38884a82562f5dade0a86ba838e3c6c32c440462/packages/coding-agent/src/modes/rpc/rpc-types.ts)
includes model selection, prompting, steering, abort, session selection, clone/fork, entries,
and statistics. It has no general command to supply the result of an arbitrary host-executed
tool. A custom extension bridge or SDK tool wrapper would therefore be required if Warp
must execute the tools itself. The `bash` RPC command tells Pi to execute a command; it is
not a mechanism for handing execution to Warp.

The protocol operates on one active session. Ordinary commands do not select a session ID,
and events generally belong to that active session. Multiple concurrently running panes
therefore need one RPC process per active session or a separate multiplexing service.
This is an architectural inference from the protocol, not a measured scaling result.

[Extension UI](https://github.com/earendil-works/pi/blob/38884a82562f5dade0a86ba838e3c6c32c440462/packages/coding-agent/docs/rpc-extension-ui.md)
supports confirm/select/input/editor requests and matching responses, so an extension can
ask the native GUI for a decision. TUI-specific custom rendering and several editor/UI
methods are unsupported or no-ops. We should render native controls, not expect Pi TUI
components to become Warp UI automatically.

## What the SDK adds

The pinned [SDK guide](https://github.com/earendil-works/pi/blob/38884a82562f5dade0a86ba838e3c6c32c440462/packages/coding-agent/docs/sdk.md)
documents one `AgentSession` owning one conversation, tools, model, queues, compaction,
and extensions. It allows explicit model runtime, resource loader, session manager, and
custom tools. The host could create one session object per pane; that still requires a
supervisor and testing for shared process state, cancellation, credentials, and resource use.

`SessionManager` is authoritative for finalized model context. Assigning messages to agent
state is not a supported replacement for persisted context. A new shared-context layer must
feed the session through the proper resources/entries/hooks rather than keeping a second
inconsistent history in Warp. Runtime replacement also requires rebinding subscriptions.

The [SDK options](https://github.com/earendil-works/pi/blob/38884a82562f5dade0a86ba838e3c6c32c440462/packages/coding-agent/src/core/sdk.ts#L62)
allow built-in tools to be suppressed and custom tools supplied. That is a promising place
to delegate execution to a native Warp tool service, but the request/response and cancellation
bridge is our work. MCP and codemode initialization differ between the CLI and raw SDK;
an SDK integration cannot assume CLI defaults are automatically present.

## Switching models without replacing the agent

The pinned [`AgentSession.setModel`](https://github.com/earendil-works/pi/blob/38884a82562f5dade0a86ba838e3c6c32c440462/packages/coding-agent/src/core/agent-session.ts#L2707)
checks configured authentication, updates the agent model, appends a model-change entry,
adjusts thinking level, and emits a model-select event. This supports the intended same-agent
model change. It does not itself prove that all cross-provider history or images are portable.

Proposed UI contract: request changes at a settled turn boundary, wait for a successful
model-selection response, and only then allow the next prompt to start. On error keep the
previous model visibly selected. Test a smaller context window, pending tools, queued input,
and provider-specific message content before promising seamless continuity.

## Dashboard consequences

1. Give each pane a stable agent ID separate from its selected provider/model.
2. Give each agent its own conversation/session and current task.
3. Share versioned workspace instructions, selected evidence, and published findings.
4. Record the shared-context version used for each turn. New findings should enter at a
   defined boundary, not rewrite a provider request already in flight.
5. Route manually added agents and model-spawned children through the same supervisor.
6. Keep a visible parent/child relationship, status, permissions, workspace/worktree,
   context version, usage, and cancellation action for every agent.

These are recommended product contracts. They interpret “same context” as shared knowledge
with independent working conversations, and should be validated with the user-facing mockup.

## Next bounded experiments

| Experiment | Pass evidence |
| --- | --- |
| ACP baseline | Existing Warp path launches Pi locally, renders a streamed response and a tool event |
| ACP attended approval | A blocked/approval-required action stays pending until the correct pane's decision; cancel propagates |
| ACP model change | Two different providers in one restored conversation, with recorded model identity per turn |
| Two-pane run | Independent streams and tool IDs; cancel one without affecting the other |
| Shared context | Both panes receive the same instruction/evidence version; a published finding appears at the next defined boundary |
| Restore | Restart preserves pane/session mapping and does not replay a completed mutation |
| Direct RPC reference | Isolated no-credential startup/state/error/shutdown, followed later by bounded live switching |

The standalone ACP probe used pinned packages, exercised the no-provider error, and
created a session advertising one fixture model. The next ACP baseline test runs through
Warp and checks streamed events and approval routing. [Experiment E00](experiments/2026-12-06-runtime-preflight.md)
