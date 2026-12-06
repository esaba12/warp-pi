# Warp Pi research plan

Status: active. Source investigations and an environment audit are recorded under
[`research/`](research/README.md). The macOS terminal split and restart passed, as did standalone Codex/Claude initialization
and Pi ACP fixture session creation. Native agent integration and live tasks remain pending. See [E00](research/experiments/2026-12-06-runtime-preflight.md), the open
[G1 decision](research/decisions/001-runtime.md), and
[workspace defaults](research/decisions/002-workspace-contract.md).
Initial findings are in [RESEARCH.md](RESEARCH.md).

## Objective

Determine the smallest maintainable change to Warp that gives us one consistent
agent environment with interchangeable providers, persistent context, and subagents
that can use different models. End research with an evidence-backed architecture and
an implementation backlog, not just a list of appealing features.

Confirmed product requirements:
- Preserve Warp's native terminal experience in an actual Warp fork.
- Switch models/providers within a conversation.
- Keep project instructions, relevant context, tools, and permissions consistent.
- Support delegation to subagents with independently selected models/providers.
- Make a native dashboard of addable agent/model panes a core product surface.
- Research supported Claude Code/Codex subscription usage, not only API billing.
- Provide native/browser visual previews with terminal-readable fallbacks.
- Later, add a Photon-like textable workspace agent. Infrastructure remains undecided;
  voice calls are an optional extension rather than a committed delivery requirement.

Working assumptions to validate: macOS first, local sessions, and model switching at
completed turn boundaries. Subscription authentication is now a first-class research
requirement (R15) and must inform runtime selection. Shared project context plus separate
agent conversations is the reversible working default; a single live transcript across all
panes is not assumed.

## Research sequence and gates

| Stage | Work | Exit condition |
| --- | --- | --- |
| A: Establish baseline | R01–R03, early R11 | We can explain the dashboard journeys and execution path; build prerequisites are established |
| B: Compare runtime paths | R04–R08, R15 | Shortlisted paths have evidence for auth/billing, provider switching, tools, context, and persistence |
| C: Choose architecture | G1 | Runtime, tool owner, session owner, and model-switch semantics are recorded |
| D: Design delegation and UX | R09–R11 | Parent/child contract, isolation, and native UI integration are specified |
| E: Validate delivery | R12–R14, R16 | Packaging, artifact fallbacks, maintenance, acceptance evidence, and staged build backlog are ready |
| F: Later text-agent access | R17 | Text requests reach existing agents with correct routing, recovery, and permissions; voice evaluated separately |

Discovery for later stages can happen earlier, but do not implement around an
unselected runtime. R12's license and packaging feasibility check happens before G1;
its release details can wait until Stage E. A baseline build blocker does not prevent
source analysis, but prevents claiming a native integration works.

The first source pass found existing Warp Pi/ACP integration. Include reuse of that
adapter in R04 before building a new bridge. Its unattended permission policy and local
child-launch coverage are known investigation points. R11 dashboard work starts now;
the dashboard is no longer deferred until after runtime selection.

## R01 — Product baseline and exact scope

**Questions**
- Which Warp experiences must survive: shell blocks, tabs/splits, command palette,
  editor/diffs, agent pane, command approvals, session search, keyboard navigation?
- Is the initial product for personal daily use or external distribution?
- Which two providers should prove switching? Are custom endpoints/local models a
  first-release requirement? Which supported subscription routes should the first slice prove?
- What should users see when switching, and what does “same context” promise?

**Method:** inventory the current product surfaces and write three concrete journeys:
continue a task on another provider, reopen a session, and delegate a review. Mark
each feature required, later, or undecided. Compare existing Warp behavior so the fork's
benefit is explicit. Ask the user only about product tradeoffs source research cannot answer.

**Output:** `research/01-scope.md`, including MVP boundaries and non-goals.
**Done when:** every proposed first-release feature supports one of the journeys.

## R02 — Reproducible build and fork baseline

**Questions**
- What Rust/Xcode/system tools, Git LFS assets, network downloads, and disk space are needed?
- Are any build inputs private, inaccessible, or tied to internal infrastructure?
- Can a development build launch beside installed Warp without sharing its data or identity?

**Start here:** `AGENTS.md`, `Cargo.toml`, `rust-toolchain*`, `.gitattributes`,
`script/bootstrap`, `script/macos/bootstrap`, `script/macos/run`, `script/macos/bundle`.

**Experiment:** audit bootstrap before running it; retrieve required assets; build and
launch the unchanged checkout. Exercise shell input, tabs, and the agent surface.
Record exact revision, toolchain, commands, time, failures, and fixes. Determine a separate
development data directory before launching anything that could migrate installed Warp data.

**Output:** `research/02-build.md`, a reproducible setup recipe and blocker list.
**Done when:** a clean setup can reproduce launch, or a specific inaccessible dependency
is documented with a concrete workaround to investigate.

## R03 — Warp execution path and hosted-service dependencies

**Questions**
- Where do prompt submission, context assembly, inference, streamed responses, tool
  dispatch, approvals, cancellation, and persistence occur?
- Does BYOK call providers directly or send requests/keys through Warp services?
- Which features require login, entitlements, model catalogs, GraphQL, cloud storage,
  remote indexing, telemetry, or hosted orchestration?
- What is the smallest interface at which we could swap inference or the whole runtime?

**Start here:** `app/src/ai/`, `app/src/server/`, `crates/ai/`,
`app/src/ai/llms.rs`, `app/src/ai/blocklist/history_model.rs`,
`app/src/ai/blocklist/context_model.rs`, `app/src/ai/agent_sdk/driver.rs`.

**Method:** trace one prompt and one tool round trip through actual functions. Produce
a sequence diagram and a dependency table: purpose, data sent, required/optional,
and local replacement. Inspect transport and, after baseline launch, validate the
trace with sanitized logs. Test logged-out behavior and controlled network failures.

**Output:** `research/03-warp-runtime.md`, with commit-pinned source links.
**Done when:** the native-runtime option's required changes can be enumerated and
“independent of Warp services” is either demonstrated or explicitly unproven.

## R04 — Runtime comparison: native Warp, Pi RPC, Pi SDK

**Questions**
- Can native Warp support the provider flexibility we need without a major rewrite?
- Can Pi RPC expose streaming, tool events, approvals, cancellation, model selection,
  session restore, and extension behavior needed by the GUI?
- Can we keep Warp's terminal execution while Pi owns the agent loop? If not, what
  native behaviors would Pi's own tools lose?
- Does a custom Pi SDK sidecar solve a specific RPC limitation worth its maintenance cost?

**Sources:** pinned Pi source/docs for RPC, SDK, extensions, sessions, and model APIs;
the integration boundary identified in R03. Verify current docs when doing this work.

**Experiments:** implement disposable, small spikes outside production UI code:
1. Native path: trace or exercise a provider change through the existing runtime.
2. Pi RPC: start a subprocess, send a prompt, consume events, switch model, cancel,
   and restore a session. Exercise a tool and its approval path, not just text generation.
3. SDK sidecar: only if a named RPC limitation needs investigation; test that limitation.

**Output:** `research/04-runtime-options.md` plus reproducible spike code.
**Done when:** each option has demonstrated capabilities, failures, estimated change
surface, and packaging implications. Eliminate an option when a hard requirement fails.

## R05 — Provider capabilities, credentials, and local endpoints

**Questions**
- Which provider protocols are supported, including custom OpenAI-compatible endpoints?
- How are model IDs, context/output limits, tool support, image support, reasoning
  controls, caching, usage, and cost represented without assuming identical capabilities?
- Can localhost endpoints work? Are endpoint restrictions a client or server constraint?
- Where are credentials stored, refreshed, scoped, and removed? How do parent and child
  agents access a selected provider without exposing keys to prompts or logs?
- Which subscription authentication methods are officially supported for this integration?
  API-key access and subscription access must be evaluated separately.

**Start here:** `crates/ai/src/llm_provider.rs`, `crates/ai/src/api_keys.rs`,
`app/src/ai/llms.rs`, `app/src/ai/agent_sdk/oauth_flow.rs`, and pinned Pi provider docs.

**Experiments:** use two distinct provider protocols, an invalid/expired credential,
an unavailable model, a rate limit, and a localhost test endpoint. Use mocks for failure
injection; perform a bounded live smoke test only with deliberately configured credentials.

**Output:** `research/05-providers.md`, a capability/auth matrix and onboarding proposal.
**Done when:** supported combinations and unsupported behavior are explicit; no fallback
silently sends data to a different provider. Never put actual credentials in artifacts.

## R06 — Portable context and model-switch semantics

**Questions**
- What is the canonical representation of messages, tool calls/results, attachments,
  summaries, selected files, model changes, and task state?
- How are provider-specific reasoning blocks/signatures and tool IDs handled when
  replaying history to another provider? Preserve source records without assuming portability.
- What happens when the next model has a smaller context window or lacks an input modality?
- Can a switch happen mid-stream or mid-tool? What happens to pending actions and queued input?
- How do we avoid misleading claims of exact continuity after compaction?

**Method:** trace the existing conversion and compaction code in both shortlisted runtimes.
Create a fixture with instructions, an attachment, a tool result, an error, a summary,
and a model change. Exercise A → B → A, a smaller context window, and an interrupted turn.
Inspect the actual serialized requests in redacted form, not just the UI transcript.

**Output:** `research/06-context.md`, event/schema proposal, conversion rules, and
explicit policy for unsupported content and switching boundaries.
**Done when:** instructions and tool evidence survive handoff, omissions are visible,
and no mutation is repeated merely because the model changes.

## R07 — Instructions, skills, tools, and execution permissions

**Questions**
- How are global, repository, parent-directory, and nested `AGENTS.md` files discovered
  and prioritized? What happens after a working-directory change or instruction edit?
- Are instructions loaded once, per turn, or per tool target? How do worktrees inherit them?
- Which skill and MCP features are essential, and which formats need adapters?
- Who owns shell execution, cwd/environment, interactive commands, file edits, approvals,
  timeouts, cancellation, and process cleanup?
- Can a runtime change or subagent accidentally widen the user's configured permissions?

**Start here:** `crates/ai/src/project_context/`, `crates/ai/src/skills/`,
`crates/ai/src/hooks/permission.rs`, `app/src/ai/blocklist/action_model/`,
`app/src/ai/agent_sdk/mcp_config.rs`.

**Experiments:** nested instruction fixtures, conflicting rules, edited rules, worktree
paths, denied shell/file actions, an interactive command, and a canceled process tree.
Distinguish trusted instruction configuration from ordinary file and tool-output content.

**Output:** `research/07-tools-and-instructions.md`, precedence rules and an ownership table.
**Done when:** one execution authority enforces permissions for every model; the UI can
show which instruction files applied to a turn and why.

## R08 — Persistence, crash recovery, and session portability

**Questions**
- What stores conversation history and tool execution status today? Is it local and
  readable without Warp account access? How would a Pi-backed session map to Warp's UI?
- Which store is authoritative? How are events ordered and committed across processes?
- Can we recover after the UI, runtime, or tool process crashes without replaying an edit?
- How do export/import, branching, migrations, and deleted/moved workspaces behave?

**Start here:** `app/src/persistence/agent.rs`, `app/src/ai/restored_conversations.rs`,
`app/src/ai/agent_conversations_model.rs`, `app/src/ai/conversation_export.rs`, and Pi session docs.

**Experiments:** restart after a normal turn, during streaming, and after a tool executes
but before its result reaches the UI. Test truncated data, moved repositories, and a
model unavailable on resume. Record ambiguous execution outcomes instead of blindly retrying.

**Output:** `research/08-sessions.md`, ownership/recovery design and export contract.
**Done when:** resume preserves model history and task evidence without duplicate side effects.

## G1 — Runtime architecture decision

Hard gates: native UI integration, two-provider continuity, explicit tool/permission
ownership per adapter under a consistent visible policy, one authoritative session history
per agent, restart/resume, and feasible distribution. Subscription support may require
multiple official runtimes. The workspace registry must not become a second conflicting
copy of those runtimes' session histories. Verify adapter enforcement rather than assuming
that a central dashboard setting controls every tool.

Compare survivors on demonstrated functionality, upstream changes required, compatibility
work, debugging complexity, latency, subprocess/resource cost, and maintenance burden.
Do not select a runtime by a score that hides a failed hard gate. Record confidence and
remaining unknowns. A proposed architecture can be recorded before every spike passes,
but it must be marked provisional.

**Output:** `research/decisions/001-runtime.md`, choosing native Warp, Pi RPC, or a Pi SDK
sidecar with evidence, rejected alternatives, consequences, and reversal criteria.

## R09 — Cross-provider subagent lifecycle

**Questions**
- What is the spawn contract: task, provider/model, context snapshot, tools, permissions,
  working directory, budget, deadline, and parent ID?
- Does the model choose freely or select from a user-configured allowed catalog?
- How do children stream progress, return evidence, fail, cancel, and resume after restart?
- Can children delegate again? What depth/concurrency/spend limits prevent runaway recursion?
- Which inherited Warp orchestration components are reusable with the selected runtime?

**Start here:** `app/src/ai/blocklist/action_model/execute/run_agents.rs`,
`app/src/ai/blocklist/action_model/execute/start_agent.rs`,
`app/src/ai/orchestration/`, `app/src/ai/blocklist/hooks/subagent.rs`.

**Experiment:** a parent on provider A launches a read-only reviewer on B. Return findings
with file references. Then simulate child timeout, provider outage, parent cancellation,
and app restart. Verify the child cannot exceed the parent's permission scope.

**Output:** `research/09-subagents.md`, state machine, spawn/result schemas, and limit policy.
**Done when:** every child is attributable, bounded, cancellable, and recoverable; partial
results and failures have explicit handling.

## R10 — Concurrent edits and worktree isolation

**Questions**
- When can agents share a checkout, and when must they get separate worktrees?
- How do uncommitted parent changes, ignored files, dependencies, local servers, and
  environment configuration reach a child workspace?
- How are edits reviewed and integrated, especially overlapping or conflicting edits?
- Who owns cleanup after success, failure, or cancellation? How are user changes preserved?

**Experiment:** two children edit the same fixture file in isolated worktrees. Integrate
one clean result and one conflict. Repeat with a dirty parent checkout and a canceled child.
Test a non-Git project and document the supported fallback or explicit limitation.

**Output:** `research/10-isolation.md`, workspace lifecycle and integration contract.
**Done when:** no child overwrites another agent's or the user's work; failed integration
leaves inspectable artifacts. Read-only delegation may ship before concurrent editing.

## R11 — Native UX, observability, and error handling

**Questions**
- Where do provider/model selection, reasoning options, credential setup, and custom
  endpoints fit naturally in Warp's interface and command palette?
- How do users inspect effective context, compaction, applied instructions, and model changes?
- How are child runs shown, selected, canceled, and summarized back into the parent?
- How are authentication errors, rate limits, unsupported features, and unavailable
  models communicated without losing queued work?
- What usage/cost can be measured exactly, estimated, or only shown as unknown?

**Method:** map existing components, sketch the three R01 journeys, and define visible
states before UI implementation. Instrument the spikes with session/run/tool IDs,
timestamps, model identity, and redacted diagnostics. Define what never enters logs.

**Output:** `research/11-ux.md`, flow sketches and event-to-UI mapping.
**Done when:** users can identify who is acting, on which files, with which model, and
stop it; error recovery and keyboard navigation are covered.

## R12 — Packaging, app identity, and upstream maintenance

**Questions**
- How do we ship any Node/Pi runtime reproducibly, pin versions, and update it?
- What app name, bundle ID, data paths, keychain entries, updater endpoints, signing,
  and telemetry defaults must differ from upstream?
- What source/license notices and distribution obligations apply to the selected components?
  Verify against actual licenses and current authoritative guidance before distribution.
- How much native code must diverge, and how will upstream updates be integrated?
- Which inherited CI workflows assume Warp secrets, infrastructure, or release authority?

**Method:** inspect bundling scripts, licenses, updater/auth/config code, and workflows.
Audit feasibility before G1; after selection, test a development bundle on a clean profile
without relying on a globally installed Pi. Define upstream sync and compatibility checks.

**Output:** `research/12-distribution.md`, dependency/license inventory and maintenance plan.
**Done when:** the chosen runtime has a credible reproducible distribution path and does
not collide with the installed upstream app. Public release is a later milestone.

## R13 — Acceptance experiments, performance, and cost

Run the same small repository task against both runtime candidates where practical.
Prefer deterministic protocol fixtures for correctness; bounded live runs validate real
provider compatibility. Record provider/model versions, config, transcript, changes, and
expected versus actual behavior. Do not interpret one successful run as a quality benchmark.

| ID | Scenario | Evidence required |
| --- | --- | --- |
| E01 | Provider A investigates; B continues; A resumes | Instructions and tool evidence reach each model |
| E02 | Switch to smaller context or unsupported modality | Explicit compaction/limitation, intact original history |
| E03 | Restart normally and interrupt during tool execution | Consistent session, no automatic duplicate mutation |
| E04 | Provider failure, rate limit, invalid key | Recoverable error, no silent provider fallback |
| E05 | Parent A delegates to child B | Correct context, attributable results, enforced permissions |
| E06 | Cancel parent with active children | Processes stop or unresolved work is visibly reported |
| E07 | Concurrent editing children | Isolation and conflict-preserving integration |
| E08 | Configured local endpoint | Verified routing and an explicit supported feature set |
| E09 | Nested instructions and changed working directory | Deterministic precedence and visible applied sources |
| E10 | Fresh development bundle/profile | Launch and resume without ambient developer dependencies |

Measure startup, first-event latency, switching overhead, peak memory, UI responsiveness,
and per-run token/cost reporting. Separate provider latency from adapter overhead. Set
numerical targets after observing the unmodified baseline, before judging the prototype.

**Output:** `research/13-validation.md`, results and regressions against baseline.
**Done when:** required MVP scenarios pass; deferred scenarios have explicit scope and rationale.

## R14 — Turn findings into a staged build plan

Produce an implementation backlog only after the runtime decision has enough evidence.
Each task must identify dependencies, affected interfaces/files, acceptance behavior,
targeted checks, and an estimate range with confidence. Avoid scheduling guesses before
the baseline and runtime spikes resolve the largest unknowns.

Suggested milestones to refine:
1. Unmodified Warp development build and isolated app identity.
2. Selected runtime streaming into a native conversation with real tool execution.
3. Two-provider switching, instruction continuity, and restart/resume.
4. Cross-provider read-only subagents with limits and cancellation.
5. Isolated editing subagents, review, and result integration.
6. Broader providers/auth, distribution, and upstream maintenance.

**Output:** `research/14-build-plan.md` and remaining decision records.
**Done when:** the next implementation task is concrete and every architecture-critical
unknown is resolved, deliberately deferred, or attached to a bounded experiment.

## R15 — Subscription-backed Claude Code and Codex usage

**Questions**
- What do current official providers allow for subscription-backed inference in a
  third-party local app, versus running their unmodified official coding agents?
- Can a user sign in through a supported flow without the fork extracting, proxying,
  or repurposing another application's tokens?
- Which models, tools, rate/concurrency limits, and billing indicators apply?
- Can the dashboard use one runtime for both providers, or do subscription constraints
  require separate agent integrations and an explicit context handoff?
- Can user-selected subscription usage accidentally fall back to paid API billing?

**Method:** consult current official authentication, app integration, SDK, and usage
documentation; cite exact pages and dates. Inspect Warp's existing subscription and
official-harness paths. Separate technical feasibility, documented support, and observed
billing. Do not inspect user tokens or initiate login/paid tests as part of source research.

**Experiments after choosing a supported route:** authenticate deliberately with the
intended account; perform one bounded request; verify provider-side usage and displayed
auth mode; test expiry, exhausted quota, child concurrency, and no API fallback.

**Output:** `research/15-subscription-auth.md` with a support matrix, constraints, and
recommended integration per provider. Record remaining account-specific checks explicitly.
**Done when:** each subscription lane has a documented supported route and a live billing
verification plan; claims of actual subscription billing require provider-side evidence.

## R16 — Terminal-compatible visual artifacts

The user reported an unavailable inline visualization from a CLI running through Warp.
Investigate client capability detection, durable artifact references, native preview panes,
browser-openable exports, text/static fallbacks, remote paths, and preview isolation.

The detailed problem, proposed delivery contract, and eight acceptance experiments are in
[`research/16-artifact-previews.md`](research/16-artifact-previews.md). Treat this as part
of R11 dashboard design and R12 packaging, with execution evidence recorded in R13.
Do not depend exclusively on a chat-specific inline-rendering marker for any visual output.

## R17 — Later-stage textable workspace agent

Research a textable workspace agent, with Photon as the user's experience reference
rather than a selected infrastructure provider. Cover channels, owner pairing, session
routing, offline delivery, duplicate events, remote approvals, and channel/model costs.
Evaluate voice interruption and calling separately if that optional extension is pursued.

See [`research/17-messaging-and-phone.md`](research/17-messaging-and-phone.md) for initial
sources and experiments. Schedule implementation after dashboard/session recovery:
text status first, task submission next, and voice only if selected later. This does not block the build.

## Evidence and decision recording

Create result files as work happens; planned filenames above are not completed artifacts.
Every result should include:
- Question, status (`not started`, `in progress`, `blocked`, or `complete`), and date.
- Exact source revisions, documentation links, commands, and environment.
- Observations separated from interpretations and recommendations.
- Pass/fail evidence, unresolved questions, and the next action.

Decision records should include context, options, selection/status, evidence, tradeoffs,
reversal criteria, and downstream work. Track at least runtime, context/session ownership,
execution/permissions, credentials, subagent isolation, and distribution decisions.

Keep credentials, raw sensitive transcripts, and machine-specific private data out of
commits. Commit small fixtures and redacted evidence that another developer can reproduce.

## Completion checklist

- [ ] R01: scope and four dashboard user journeys
- [ ] R02: build baseline
- [ ] R03: execution/service dependency map
- [ ] R04: runtime comparison spikes
- [ ] R05: provider and credential matrix
- [ ] R06: context and switching contract
- [ ] R07: instructions, tools, and permission ownership
- [ ] R08: sessions and crash recovery
- [ ] G1: runtime decision
- [ ] R09: subagent lifecycle
- [ ] R10: concurrent editing isolation
- [ ] R11: native UX and observability
- [ ] R12: distribution and maintenance
- [ ] R13: acceptance evidence and baseline measurements
- [ ] R14: sequenced implementation backlog
- [ ] R15: supported subscription authentication and usage verification
- [ ] R16: artifact previews and terminal/browser fallbacks
- [ ] R17: later-stage textable agent; optional voice feasibility
