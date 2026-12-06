# R01 — An agent workspace inside Warp

Status: initial scope proposal; source inspection complete for the cited surfaces,
product validation and native launch still pending. Updated 2026-12-06.

## Plain-language summary

The product is now an agent workspace: open several agents as panes, choose a model
for each, and see what all of them are doing. Each agent starts with the same project
knowledge. You can work directly with an agent or let one delegate to others.

The important distinction is between shared project knowledge and each agent's own
conversation. Sharing all live conversations automatically would quickly fill model
context and make simultaneous instructions hard to follow. The proposed design shares
instructions, selected files, decisions, and published findings, while keeping individual
conversations separately inspectable. This is now the reversible working default in [decision 002](decisions/002-workspace-contract.md);
user-facing behavior still needs validation.

## Confirmed user requirements

- An actual Warp fork preserving its terminal experience.
- One consistent agent environment with easy provider/model switching.
- Shared context and project instructions, including `AGENTS.md`.
- Agents can spawn subagents using other models/providers.
- A dashboard showing agents/models is a key feature, not a later management screen.
- Users can add more agents as panes with shared context: “Warp for agents.”
- Subscription-backed Claude Code and Codex access is an active research requirement.
  This adds harness-to-harness handoff to the investigation; exact transcript reuse
  cannot be assumed when changing between independently managed agent sessions.
- Visual artifacts must remain usable from the CLI through previews and text fallbacks.
- Later-stage direction: a textable agent like Photon that coordinates the same workspace.
  The messaging provider is undecided; voice calls are optional future scope.

## Delivery order

[Decision 002](decisions/002-workspace-contract.md) sets the first engineering milestone:
two manual agents, native panes, model/runtime/billing labels, shared context revisions, and
independent cancellation on read-only fixtures. Handoff/recovery and read-only delegation
follow as separate stages. The broader product slice below remains the target.

## Proposed first product slice

| Required for proposed first slice | Later or undecided |
| --- | --- |
| Project dashboard and agent list with status | Cloud-hosted agents and team collaboration |
| Add an agent pane; choose its provider/model | Final supported subscription integration path, pending verification |
| Investigate Claude Code/Codex subscription sessions alongside API keys | Broader subscription providers |
| Split, focus, resize, hide, and reopen panes | Arbitrary saved dashboard layouts across devices |
| Shared project instructions and selected context | Automatic sharing of every message between agents |
| Provider switching in the same conversation | Switching in the middle of an executing tool |
| Visible context version and newer-context notice | Automatic relevance-based knowledge merging |
| Durable sessions and parent/child links | Cross-device session synchronization |
| Cross-provider read-only delegation | Concurrent editing children and conflict integration |
| Terminal-readable summaries and openable artifact previews | Photon-like text agent after dashboard/recovery; optional voice later |
| Run cancellation and bounded concurrency | Unbounded recursive agent spawning |

This table is a recommendation, not a record of approved exclusions. API-key-only is
no longer a sufficient research scope: subscription-backed Claude Code/Codex paths
must be evaluated. macOS-first remains a working assumption. Two-provider support is
the minimum continuity proof; both shared-runtime switching and harness handoff need
explicit capability labels.

## Core journeys

### 1. Build an agent workspace

Open a repository → see its shared instructions/context → add an agent → select a
model and task → add a second pane with the same project context → work with both.
The second agent's independent task must not overwrite the first agent's conversation.

Acceptance: both panes identify their provider/model and project; both receive the
same instruction/context version; the dashboard shows their current state independently.

### 2. Continue with a different model

An agent investigates a problem → switch its model at a turn boundary → the new model
continues with the instructions, conversation evidence, and task state → restart the app
and reopen the workspace.

Acceptance: the transcript records the switch, context truncation is visible, and
restoring the layout reconnects to the existing session instead of starting a duplicate.

### 3. Delegate and watch the work

A lead agent requests a review → a child with another provider appears in the dashboard
immediately → open it as a pane → inspect or cancel it → its findings return to the parent
and can be published to shared project knowledge.

Acceptance: the child shows its parent, task, model, permissions, and context snapshot.
Closing the pane must have an explicit distinction from stopping the underlying agent.

### 4. Share a finding across active panes

One agent discovers a relevant constraint → publish the finding with its source → other
panes show that newer context exists → incorporate it at a safe boundary.

Acceptance: the user can see which agents have consumed the update; an in-flight request
does not silently change its context. A published claim remains attributable and can be revised.

## What Warp already gives us

Source baseline: upstream `46ce2b203bfefa4fb11b05abffcca2dc1d22f07f`; local HEAD
`49957e085de0a56695a85459760a9e3a28671383` only adds project research documents.

- Pane splitting/resizing and child visibility exist in
  [`tree.rs`](../app/src/pane_group/tree.rs), lines 305–324, 455–466, and 523–536.
- Active conversations are connected to terminal views and focus in
  [`active_agent_views_model.rs`](../app/src/ai/active_agent_views_model.rs), lines 78–96.
- Existing management cards have status/usage data and filters in
  [`view.rs`](../app/src/ai/agent_management/view.rs), lines 160–209, and
  [`entry.rs`](../app/src/ai/agent_conversations_model/entry.rs), lines 94–113.
- Child conversations are linked and persisted in
  [`history_model.rs`](../app/src/ai/blocklist/history_model.rs), lines 557–596.

These observations establish reusable source primitives. They do not prove the requested
dashboard or shared-context behavior is implemented or functional in a running build.

## Decisions that need validation

1. Should a new pane default to project knowledge only, or also inherit a selected
   conversation? Recommendation: offer “New task” and “Continue from this point.”
2. Should published knowledge be adopted automatically between turns or require a
   per-agent update action? Recommendation: automatic project-rule refresh with visible
   versioning; explicit conversation/finding sharing initially.
3. Should agent-spawned children open visibly or start in the agent list?
   Recommendation: list immediately, open on selection, with an option to auto-open.
4. What is the intended maximum comfortable number of simultaneous agents?
   Recommendation: design the visible grid for a few panes, with a searchable list for more.

## Next action

Validate the four journeys with a static/dashboard prototype and build the smallest
native demonstration: two panes showing separate sessions with one shared context version.
This brings dashboard feasibility forward into runtime selection rather than waiting
until after the runtime architecture has been chosen.
