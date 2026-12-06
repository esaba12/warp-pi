# Initial architecture research

Research date: 2026-12-06. This is an initial source inspection, not a completed
feasibility study or an approved implementation design.

The detailed work plan is in [RESEARCH_PLAN.md](RESEARCH_PLAN.md). Its experiments
are planned work, not evidence that the capabilities already function.

**Update:** these were initial hypotheses. The first deeper source pass found existing
Pi/ACP integration, and the user added a core multi-pane agent dashboard and subscription
usage requirements. Read [research/README.md](research/README.md) for the current summary
before using the initial shortlist below.

## Confirmed direction

Use an actual Warp fork, preserve its terminal experience, and support interchangeable
models within one agent environment. Cross-provider subagents are part of the desired
direction. The runtime choice, credential experience, and context representation
remain open.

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

Existing BYOK code does not prove that inference runs directly against providers or
works independently of Warp services. In particular, model selection references team
entitlements and GraphQL types. Trace the request transport before making that claim.
Custom endpoint tests include public-HTTPS validation, so local-model support must
also be verified rather than inferred from custom endpoint support.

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
| Extend Warp's existing runtime | Reuses native tools, UI, sessions, and orchestration | Can inference and model discovery operate independently of hosted services? |
| Run Pi as an RPC subprocess | Reuses its provider switching and session behavior | Can we integrate native tools and permissions without maintaining two execution systems? |
| TypeScript sidecar using Pi SDK | More control over tools and agent lifecycle | Does that extra control justify maintaining and distributing a custom service? |

Provisional recommendation: compare the existing runtime with a small Pi RPC spike.
Prefer the option that preserves Warp's UX with the smallest sustainable change.
Do not replace Warp's agent layer solely because Pi was the original inspiration.

## Decisions to make

1. **Runtime and session ownership:** select one authoritative session store and one
   tool execution/permission owner. Avoid competing Warp and Pi conversation histories.
2. **Credentials:** API keys first is the simplest proposed scope; subscription login
   support needs separate provider-specific verification.
3. **Switching semantics:** propose switching between completed turns. Preserve source
   history and explicitly summarize when a destination model has less context capacity.
4. **Subagent context:** propose separate child sessions inheriting a snapshot of project
   instructions, the delegated task, and selected evidence. Record provider/model on each.
5. **Subagent writes:** propose read-only delegation first, followed by isolated worktrees
   for editing, bounded concurrency, cancellation, and explicit result integration.
6. **Distribution:** determine app identity, runtime packaging, update strategy, and
   treatment of inherited cloud integrations before distributing builds.

These are proposals, not user-approved decisions.

## Next research checkpoints

1. Audit build prerequisites and retrieve LFS assets; establish an unmodified build.
2. Trace a prompt from the native input through inference transport and back into tool
   execution. Identify the smallest backend interface and hosted-service dependencies.
3. Inspect conversation persistence, instruction discovery, and existing child-agent
   configuration for reusable abstractions.
4. Exercise Pi RPC model switching, streaming, cancellation, and restart/resume in a
   small standalone spike before changing the desktop UI.
5. Compare both paths with evidence and record the runtime decision.

Acceptance scenario: provider A reads a file and explains a bug; provider B continues
with the existing instructions and tool evidence; the app restarts and resumes that
conversation. A later scenario delegates a review to a child using another provider
and returns its findings without conflicting file writes.

## Verification so far

GitHub fork creation, local source checkout, remotes, and source inspection only.
No application build, live inference call, or cross-provider handoff has been tested.
The upstream README identifies the UI crates as MIT and the remaining repository as
AGPL v3; the original license files are preserved in the fork.
