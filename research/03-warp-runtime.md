# R03 — Warp runtime and integration seams

Status: source investigation complete for the initial execution map; live validation pending.
Date: 2026-12-06. Checkout: `49957e085de0a56695a85459760a9e3a28671383`.
Upstream code baseline: `46ce2b203bfefa4fb11b05abffcca2dc1d22f07f`.

## Plain-language summary

Warp has much more reusable agent infrastructure than the initial plan assumed. It
already supports an external agent driving a native conversation, and it already has
a Pi adapter using ACP (Agent Client Protocol). We should test that integration before
writing a new Pi bridge.

Warp's built-in agent is different: its client sends prompts, configuration, and BYOK
credentials to Warp's configured server, which streams instructions back for local
execution. Adding a model picker alone would not produce an independent local runtime.

For the proposed dashboard, native Warp panes and conversation rendering with the
existing external-harness boundary are the promising starting point. Pi through ACP
is one candidate. The user's added Claude Code/Codex subscription requirement also
requires evaluating those official harnesses; Pi-only support must not be assumed to
satisfy it. This is not a final architecture decision. Shared context, interactive
approvals, local lifecycle management, and switching models still need work.

## Native prompt and tool round trip

```mermaid
sequenceDiagram
    participant U as Native input
    participant C as BlocklistAIController
    participant H as Local history and context
    participant S as Warp configured server
    participant T as Local action executor
    U->>C: Submit prompt
    C->>H: Resolve conversation and request context
    C->>S: Protobuf request, model settings, optional BYOK credentials
    S-->>C: SSE response events
    C->>H: Apply messages and client actions
    C->>T: Queue actions under local permission policy
    T-->>C: Tool results
    C->>S: Follow-up request with results
```

| Step | Source at the inspected revision |
| --- | --- |
| User query entry points | `app/src/ai/blocklist/controller.rs:1547`, `:1644` |
| Native request construction | `app/src/ai/blocklist/controller.rs:3373`, `:3503` |
| Context and credential collection | `app/src/ai/agent/api.rs:337` |
| Async inference invocation | `app/src/ai/blocklist/controller/response_stream.rs:729` |
| Protocol request and settings | `app/src/ai/agent/api/impl.rs:17`, `:66` |
| Actual HTTP POST/SSE client | `crates/warp_multi_agent_client/src/lib.rs:48` |
| `/ai/multi-agent` URL construction | `crates/warp_multi_agent_client/src/lib.rs:135` |
| Response-to-history mapping | `app/src/ai/blocklist/controller.rs:4002` |
| Completed stream queues tools | `app/src/ai/blocklist/controller.rs:4364` |
| Action execution entry points | `app/src/ai/blocklist/action_model.rs:491`, `:831` |
| Tool result follow-up construction | `app/src/ai/blocklist/controller.rs:2481` |
| Cancellation entry point | `app/src/ai/blocklist/controller.rs:3955` |

Source links can be reproduced against
[the pinned upstream revision](https://github.com/warpdotdev/warp/tree/46ce2b203bfefa4fb11b05abffcca2dc1d22f07f).
Line references are source evidence, not evidence that this checkout has been run.

## BYOK transport: a confirmed distinction

`RequestParams` obtains provider keys and custom endpoint definitions from
`ApiKeyManager` (`app/src/ai/agent/api.rs:337`). The request builder inserts those into
`api::request::Settings` (`app/src/ai/agent/api/impl.rs:97`, `:120`). The multi-agent
client then POSTs the complete protobuf request to `ChannelState::server_root_url()`
plus `/ai/multi-agent` (`crates/warp_multi_agent_client/src/lib.rs:48`, `:135`).

Therefore this inspected native request path sends eligible BYOK material to the
configured Warp server. It is not a direct client-to-provider path. This finding
does not describe every external harness path or prove anything about server-side
retention; server internals were not inspected.

## Existing Pi integration changes the shortlist

The source already contains:

- Pi harness setup with a private per-run configuration/session directory:
  `app/src/ai/agent_sdk/driver/harness/pi.rs:34`.
- Pi-specific API key/model configuration, system prompt, and skill publication:
  `app/src/ai/agent_sdk/driver/harness/pi.rs:74`, `:125`, `:225`.
- ACP selection for Pi: `app/src/ai/agent_sdk/driver/harness/mod.rs:411`.
- A default `pi-acp` executable: `app/src/ai/agent_sdk/driver/harness/acp/manifest.rs:254`.
- Model and thinking configuration through ACP `session/set_config_option`:
  `app/src/ai/agent_sdk/driver/harness/acp/model_config.rs:17`.
- Pi transcript, usage, and resume adapters under
  `app/src/ai/agent_sdk/driver/harness/` and its `acp/` directory.

`ConversationDriver::ExternalHarness` is a useful existing boundary. Its contract
says the external harness owns turns and tools while Warp renders its events and
persists its conversation locally (`app/src/ai/agent/conversation_driver.rs:5`).
The controller also avoids executing externally streamed tool results again
(`app/src/ai/blocklist/controller.rs:4091`).

This is stronger evidence for integration reuse than the mere presence of CLI launch
support. However, per-run temporary Pi state and orchestration-centric setup are not
yet the durable user-owned workspace required for the new dashboard.

## Dependency map

| Dependency | Evidence | Implication for the fork |
| --- | --- | --- |
| Native inference server | `warp_multi_agent_client/src/lib.rs:48` | Replace/adapt native inference or use an external harness |
| Warp access-token handling | Same file `:54` | Native request path enters account authentication logic; logged-out behavior needs live validation |
| Server model catalog | `app/src/ai/llms.rs:1990` | Provide a local/provider-backed catalog for independent operation |
| Team policy and entitlement gates | `app/src/ai/agent/api.rs:337` | Distinguish retained user policy from hosted account requirements |
| Native ChatGPT subscription delegation | `app/src/ai/llms.rs:31` | Cannot assume subscription behavior transfers to a different runtime |
| Optional AI suggestions/relevant-files/voice | `app/src/server/server_api.rs:1159`, `:1190`, `:1287` | Audit/disable/replace separately; these are not solved by replacing main inference |
| Child-agent orchestration | `app/src/ai/blocklist/action_model/execute/start_agent.rs:253` | Reuse candidate, but trace local versus remote launch and synchronization |
| Pi ACP adapter and support packages | `harness/acp/manifest.rs:254`, `harness/pi.rs:22` | Additional pinned runtime dependencies to package and test |

This is not a complete network/privacy inventory. Cloud indexing, telemetry, account
startup, Drive, updater, and task synchronization still require separate tracing.

## Interactive approval gap

The existing ACP policy is explicitly designed for unattended runs. It allows actions
that the native executor would ask the user to approve, while rejecting explicit
execution denylists and protected-file writes
(`app/src/ai/agent_sdk/driver/harness/acp/policy.rs:1`, `:78`). It also allows a request
when no bound native conversation can be found (`:86`).

For interactive dashboard agents, this behavior must be redesigned and tested; showing
a native-looking pane must not imply native approval semantics when the adapter differs.
This is a concrete integration requirement, not a reason to discard ACP outright.

## Recommended experiments, in order

1. Run one Pi ACP session through existing Warp infrastructure; verify streaming,
   tool display, cancellation, and the exact launch/account dependencies.
2. Add a second independent session and inspect ownership: runtime process, native
   conversation ID, workspace/context revision, model, and permission state.
3. Exercise model configuration on an existing ACP session. Startup configuration
   exists; mid-session switching has not been demonstrated.
4. Compare an RPC spike only where ACP has a demonstrated limitation. Measure changes
   needed in both paths before selecting one.
5. Test interactive approval denial, app restart, and a tool interrupted at the
   execution/result boundary before treating either path as ready for the dashboard.

## Dashboard implications

Represent each pane as a distinct run/session attached to a workspace context record.
Use shared instructions and selected evidence with explicit versions. Keep each pane's
private reasoning transcript and pending tools separate; blindly merging every event
into every pane would create conflicting tool histories and unbounded context growth.

Manual “add agent” and model-spawned child agents should enter the same lifecycle
registry. Parent/child linkage is metadata on a run, not a separate rendering system.
Closing a pane should have an explicit policy for whether its agent keeps running.
These are proposed contracts for the dashboard research to validate with the user.

## Validation limits

Completed: source tracing and inspection of tests/contracts. Not completed: native
build, live inference, ACP startup, account-free launch, credential routing capture,
mid-session switch, or recovery experiments. R03 remains open for those validations.
