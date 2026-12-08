# Warp for agents — research briefing

Updated 2026-12-07. First research wave: source and documentation review, plus a local
environment audit. Codex, Claude, and Pi ACP initialization ran without inference. The
unchanged Warp OSS debug app restored two terminal panes after a clean restart. Pi ACP
ran two concurrent fixture turns. Cancelling one let the other finish in three runs.
Native write approvals subsequently passed in the desktop app. A headless check with real Pi adapters verified per-turn context revisions and sibling-history isolation. Live provider billing remains open. [Desktop approvals](experiments/2026-12-06-native-pi-approval.md) · [Headless context check](experiments/2026-12-06-pi-project-context.md)

Two attended panes accepted distinct typed tasks. After a mid-turn Handoff, Beta accepted
`continue` in its new session and reopened the source. A desktop relaunch restored both
panes’ Warp and Pi IDs without a provider call. [Desktop observations and restart checks](HANDOFF.md)

Latest: [execution evidence](experiments/2026-12-06-runtime-preflight.md),
[open runtime decision](decisions/001-runtime.md), and
[adopted working defaults](decisions/002-workspace-contract.md).

## The idea we are now designing

A native workspace of agents. Open a project, add agent panes, pick each agent's model
and supported billing route, watch their progress, and let them delegate to other agents.
All share project instructions and selected knowledge. Every agent remains inspectable.

The dashboard is a core feature, not an administration page added later.

Later, add a textable agent like Photon to coordinate this same workspace from messages.
Photon is an experience reference, not a selected API vendor. Messaging infrastructure
is undecided; voice calls are an optional extension after text access. Visual outputs
must also have terminal-compatible previews and text fallbacks.

## Five findings that matter

1. **Warp already supplies much of the interface foundation.** Pane layouts, agent cards,
   conversation rendering, parent/child links, and a Pi adapter exist in source. We should
   test those integration points before building replacements. Pi is not yet allowed by
   the inspected local child-pane launcher, so this is reusable code rather than a finished path.
2. **Warp's native BYOK path still goes through Warp's server.** A provider picker alone
   does not give the fork independent inference. External-agent adapters are a stronger
   candidate for local/provider-owned execution. [Evidence](03-warp-runtime.md).
3. **Subscription usage is possible to investigate through official routes, but differs
   by provider.** OpenAI documents Sign in with ChatGPT for eligible local/open-source apps
   and Codex app-server. For Claude, the clearest candidate runs unmodified Claude Code
   with the user's own sign-in. Reusing Claude subscription tokens in Pi is not the proposed
   route. No account or billing has been verified. [Official sources and caveats](15-subscription-auth.md).
4. **“Same context” now has working defaults:** shared project instructions,
   task materials, and published findings; separate conversations per agent. New panes can
   start fresh or branch from a selected conversation point. These are now reversible
   working defaults in [decision 002](decisions/002-workspace-contract.md). [Examples](06-context.md).
5. **Existing automation policies cannot be reused blindly for an interactive dashboard.**
   Some adapter paths auto-allow actions that native interactive execution would ask about;
   the inspected Claude child launcher disables permission prompts. We need visible,
   attributable approval behavior for each adapter. [Evidence and tests](07-tools-and-instructions.md).

## How the pieces fit

```mermaid
flowchart TB
    U[You: agent dashboard] --> P[Native panes and agent list]
    P --> R[Workspace agent registry]
    C[Shared instructions, task materials, published findings] --> R
    R --> A[Agent A: own conversation]
    R --> B[Agent B: own conversation]
    R --> D[Child agent: own conversation]
    A --> X[Supported runtime adapter]
    B --> Y[Supported runtime adapter]
    D --> Z[Supported runtime adapter]
    X --> CC[Official Claude Code / Claude plan]
    Y --> CX[Codex or official ChatGPT sign-in / eligible plan]
    Z --> PI[Pi / configured API or local provider]
```

This is a proposed architecture, not the running implementation. Model changes within
one runtime and handoffs between different runtimes must be labeled differently. Shared
context does not mean transferable hidden reasoning, provider caches, or identical tools.

For example: ask a Claude Code pane to implement a feature, open a Codex pane to review
it, then publish the review findings to the shared workspace. Both see the project briefing;
their conversations stay separate. A child appears in the same agent list as a manually
added pane. Hiding its pane should not silently stop or delete its work.

## Recommended direction, still provisional

Build **one workspace over supported agent runtimes**, using Warp's existing external-agent
interfaces where they fit. Preserve the simple experience of model selection, but show the
runtime and billing source so subscription/API behavior is clear. Use Pi where it provides
the flexible model runtime we want; do not force unsupported provider authentication into it.

The next architectural decision depends on adapter startup, attended approvals, context
injection, and session restoration experiments. G1 is still open.

## Research status and reading guide

| Area | Current result | Read when you want to know… |
| --- | --- | --- |
| R01 Scope | Dashboard journeys proposed | [What the product should do](01-scope.md) |
| R02 Build | macOS build, split, and terminal restore passed | [Build and launch procedure](02-build.md) |
| R03 Runtime | Native transport and adapter boundaries traced | [What can be reused](03-warp-runtime.md) |
| R04 Options | Existing ACP, native, RPC and SDK compared in source | [Why we have not chosen Pi RPC yet](04-runtime-options.md) |
| R05 Providers | Source capability/auth inventory | [What provider support actually means](05-providers.md) |
| R06 Context | Ownership/version proposal | [What each agent receives](06-context.md) |
| R07 Tools/rules | Existing policy gaps and precedence documented | [Who can execute what](07-tools-and-instructions.md) |
| R08 Sessions | Persistence guarantees and unknowns traced | [What survives a restart](08-sessions.md) |
| R09 Subagents | Lifecycle/schema proposal | [How agents delegate](09-subagents.md) |
| R10 Isolation | Worktree primitives and missing guarantees identified | [How simultaneous edits stay separate](10-isolation.md) |
| R11 Dashboard | Wireframe and native reuse map | [What the UI could look like](11-ux.md) |
| R12 Delivery | Initial packaging/maintenance audit | [What shipping the fork involves](12-distribution.md) |
| R13 Validation | Native composer, handoff, restart recovery and authenticated CLI turn control passed with a loopback provider | [What is proven versus untested](13-validation.md) |
| R14 Build sequence | Provisional next work | [What happens after this research](14-build-plan.md) |
| R15 Subscriptions | Current official routes researched | [How to use Claude/ChatGPT plan allowances](15-subscription-auth.md) |
| R16 Artifact previews | CLI visualization failure recorded; delivery contract proposed | [How visuals work outside inline chat renderers](16-artifact-previews.md) |
| R17 Textable agent | Photon-like experience; infrastructure undecided, voice optional | [How to text your workspace agent](17-messaging-and-phone.md) |

“Source reviewed” is not “feature works.” The original research completion checklist stays
open until the relevant experiments and decisions satisfy its exit criteria.

## Immediate next steps

1. Add `warpctrl agent start` for a new attended Pi conversation in an explicit working
   directory. Verify that a client can submit the first turn, monitor it, and reopen the
   same conversation after relaunch without screen control.
   [Acceptance criteria](14-build-plan.md#next-milestone-agent-start)
2. Verify subscription routing with an explicitly selected account and bounded task.
3. Extend the two-pane prototype with a workspace agent registry, read-only delegation
   and, later, isolated editing. [Build plan](14-build-plan.md)

Build evidence and measured storage are in [R02](02-build.md) and [E00](experiments/2026-12-06-runtime-preflight.md).

Every report starts with a plain-language summary and ends with concrete unknowns or
experiments. The [full research plan](../RESEARCH_PLAN.md) remains the checklist of work.
