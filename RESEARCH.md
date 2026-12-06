# Architecture research overview

Updated: 2026-12-06. This summarizes source research, not a completed
feasibility study or an approved implementation design.

The detailed work plan is in [RESEARCH_PLAN.md](RESEARCH_PLAN.md). Its experiments
are planned work, not evidence that the capabilities already function.

The deeper source pass found existing Pi/ACP integration. The current product includes
a core multi-pane agent dashboard, supported subscription usage, and terminal-compatible
visual artifacts. A Photon-like textable agent comes later; infrastructure is undecided
and voice is optional. [research/README.md](research/README.md) is the main reading guide.

## Confirmed direction

Use an actual Warp fork, preserve its terminal experience, and support interchangeable
models within one consistent workspace. Cross-provider subagents and visible agent panes
are core requirements. Subscription support may require several official runtimes under
that workspace. Runtime choices remain open. The context-sharing contract now has reversible working
defaults in [decision 002](research/decisions/002-workspace-contract.md).

## Findings

### Warp already contains relevant foundations

The checkout is a Rust application with a custom WarpUI framework and shared GUI/TUI
components. Its existing agent code deserves evaluation before replacing it.

| Source in this checkout | Observed responsibility |
| --- | --- |
| `crates/ai/src/llm_provider.rs` | Provider identities and API key plumbing |
| `crates/ai/src/api_keys_tests.rs` | Custom endpoint definitions, credential separation, URL validation |
| `app/src/ai/llms.rs` | Model catalog/preferences, BYOK logic, custom model choices |
| `app/src/ai/orchestration/providers.rs` | Model/harness choices and orchestration configuration |
| `app/src/ai/blocklist/action_model/execute/run_agents.rs` | Child-agent dispatch, cancellation, and result aggregation |
| `app/src/ai/blocklist/action_model/execute/start_agent.rs` | Child-agent launch integration to inspect next |
| `app/src/ai/agent_conversations_model.rs` | Conversation model to inspect for session ownership |

The source trace confirmed that the native BYOK path sends requests through the configured
Warp server. Its custom endpoint validation also rejects localhost/private endpoints.
See [R03](research/03-warp-runtime.md) and [R05](research/05-providers.md); external-agent
paths must be evaluated separately before claiming direct or local inference support.

### Pi has an interface suitable for a Rust host

Pi documents a persistent subprocess RPC interface using JSONL commands, responses,
and streamed events. Its `set_model` command takes a provider and model ID. Its SDK
provides in-process TypeScript access for Node/Bun hosts.

Sources:
- [Pi overview](https://pi.dev/): model switching, context files, sessions, extensions.
- [RPC](https://github.com/earendil-works/pi/blob/main/packages/coding-agent/docs/rpc.md).
- [RPC commands](https://github.com/earendil-works/pi/blob/main/packages/coding-agent/docs/rpc-commands.md).
- [SDK](https://github.com/earendil-works/pi/blob/main/packages/coding-agent/docs/sdk.md).

These interfaces make Pi a candidate, not a settled choice. Permission delegation,
terminal tool execution, event rendering, credentials, packaging, and crash recovery
still require a concrete spike. Pin a Pi version before implementing against its API.

## Runtime options

| Option | Potential benefit | Main question |
| --- | --- | --- |
| Reuse Warp's external-agent integrations | Existing Pi/ACP and official-agent adapters, native conversation rendering | Can local panes support attended approvals, shared context, subscription auth, and durable lifecycle? |
| Extend Warp's existing runtime | Reuses native tools, UI, sessions, and orchestration | Can inference and model discovery operate independently of hosted services? |
| Run Pi as an RPC subprocess | Reuses its provider switching and session behavior | Can we integrate native tools and permissions without maintaining two execution systems? |
| TypeScript sidecar using Pi SDK | More control over tools and agent lifecycle | Does that extra control justify maintaining and distributing a custom service? |

Provisional recommendation: test the existing external-agent integrations first; compare
direct Pi RPC/SDK only where concrete gaps justify them. Preserve one workspace experience
without promising identical tools or transferable internal state across agent engines.
See [R04](research/04-runtime-options.md) and [R15](research/15-subscription-auth.md).

## Decisions to make

1. **Runtime and session ownership:** select an authoritative history per agent and
   explicit tool/permission ownership per adapter. Avoid conflicting copies of sessions.
2. **Credentials:** verify supported Claude Code/Codex subscription routes alongside API
   access. Show the selected billing source; never silently fall back to API charges.
3. **Switching semantics:** propose switching between completed turns. Preserve source
   history and explicitly summarize when a destination model has less context capacity.
4. **Subagent context:** propose separate child sessions inheriting a snapshot of project
   instructions, the delegated task, and selected evidence. Record provider/model on each.
5. **Subagent writes:** propose read-only delegation first, followed by isolated worktrees
   for editing, bounded concurrency, cancellation, and explicit result integration.
6. **Distribution:** determine app identity, runtime packaging, update strategy, and
   treatment of inherited cloud integrations before distributing builds.

Runtime selection remains open in [G1](research/decisions/001-runtime.md). Context, switching,
and staging now have working defaults in [decision 002](research/decisions/002-workspace-contract.md);
they are not claims of implemented behavior or individually confirmed preferences.

## Next research checkpoints

1. Retain the macOS build and two-pane restart procedure as the terminal baseline.
2. Exercise the standalone runtime fixtures through Warp’s adapters.
3. Verify same-session follow-ups, then session retention and recovery. Native Pi approvals and single-turn shared context have passed their fixture checks.
4. Verify supported subscription billing and model changes/handoffs with bounded live tasks.
5. Record the runtime decision; use [R14](research/14-build-plan.md) for implementation order.
6. Later, investigate a textable workspace agent as described in [R17](research/17-messaging-and-phone.md).

Acceptance scenario: provider A reads a file and explains a bug; provider B continues
with the existing instructions and tool evidence; the app restarts and resumes that
conversation. A later scenario delegates a review to a child using another provider
and returns its findings without conflicting file writes.

## Verification so far

The unchanged macOS OSS app built, executed commands in two panes, and restored two
terminal models after a clean restart. The first build left 21 GiB free. Standalone Codex
and Claude initialized. Pi ACP reported the expected auth error with empty configuration
and created a session with one local fixture model. Live inference, billing, and
cross-provider handoff remain open. [Experiment E00](research/experiments/2026-12-06-runtime-preflight.md)

The current handoff includes the headless rerun command and the next same-session
acceptance case. [Implementation handoff](research/HANDOFF.md)

The upstream README identifies the UI crates as MIT and the remaining repository as
AGPL v3; the original license files are preserved in the fork.
