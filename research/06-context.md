# R06 — Shared project context with separate agent conversations

Status: initial source inspection and proposed contract. Provider conversion,
compaction, and crash-recovery experiments remain unperformed. Date: 2026-12-06.
Source baseline: upstream `46ce2b203bfefa4fb11b05abffcca2dc1d22f07f`.

## Plain-language summary

Think of shared context as the project's briefing desk. Every agent can begin with the
same instructions, files, goals, and accepted findings. Each agent also has its own
notebook: the conversation and tool evidence from its particular task.

When you add a pane, choose whether it starts a new task with that shared briefing or
continues from another agent's notebook at a selected point. Findings can be published
back to the briefing desk. This keeps agents aligned without mixing simultaneous
conversations into one unpredictable prompt.

Separate conversations and versioned shared context are now working defaults under
[decision 002](decisions/002-workspace-contract.md), following authorization to proceed.
They remain reversible and unimplemented; runtime-specific delivery is unverified.

## What the source establishes

- [`BlocklistAIContextModel`](../app/src/ai/blocklist/context_model.rs), lines 85–114,
  holds pending context for a terminal surface, including blocks and selected text.
  Its `pending_context` method (lines 346–405) assembles directory/Git information and
  applicable project rules. User-specific attachments depend on `is_user_query`.
- [`ProjectContextModel`](../crates/ai/src/project_context/model.rs), lines 551–630,
  finds indexed project rules above a path and includes global rules. Its documented
  precedence is global > project `WARP.md` > project `AGENTS.md`. This is a source
  behavior to evaluate, not a precedence policy adopted by this fork.
- [`BlocklistAIHistoryModel`](../app/src/ai/blocklist/history_model.rs), lines 253–325,
  maps conversation IDs to conversations and terminal surfaces, with parent-child links.
  `start_new_child_conversation` (lines 557–596) creates a distinct conversation, sets
  parent metadata, and persists it. This function does not itself copy parent history.
- [`child_agent/mod.rs`](../app/src/pane_group/child_agent/mod.rs), lines 100–151,
  creates a hidden child terminal view and calls settings inheritance. Settings
  inheritance must not be described as proof of shared prompt/transcript context.

We have not traced all downstream request-building or inheritance call sites. The
observations show separate conversations and shared rule services, not a completed
workspace-wide knowledge system.

## Proposed ownership contract

| Object | Owner | Behavior |
| --- | --- | --- |
| Project context | Workspace | Instructions, user-selected materials, goals, published findings, source references |
| Context revision | Workspace | Immutable manifest identifying content hashes, sources, and creation time |
| Agent session | Runtime/session store | Task, private conversation, tool evidence, provider/model changes |
| Turn input | Agent runtime | Resolved project revision + session history + current task + provider conversion |
| Pane | Native UI | View of an existing agent; not the owner of its execution lifetime |
| Shared finding | Workspace | Attributed content with evidence and revisions; not automatically treated as an instruction |

“Private conversation” here means separate from sibling agents by default; it does not
mean hidden from the user. All agent conversations should remain inspectable.

## Revision and update rules to test

1. New agents inherit a specific project context revision. Store the manifest and
   resolved instruction sources so we can explain what they received.
2. A turn pins its input revision. Publishing new context during execution cannot
   mutate that in-flight request. Display “new context available.”
3. Applying an update produces an explicit session event before the next turn. Record
   which items changed rather than silently rewriting prior conversation messages.
4. Rules changed on disk need content hashes or captured content, not only filenames.
   Worktree paths need a clear mapping back to their source project and revision.
5. Published findings carry author, evidence references, revision, and status. Separate
   accepted project constraints from tentative agent conclusions and ordinary tool output.
6. Continuing another conversation records its source session and cutoff event. It
   must not replay already executed tool calls as fresh actions.
7. Provider conversion occurs after canonical context assembly. Unsupported inputs and
   summarization must be visible; sharing a revision does not guarantee identical token
   streams, hidden reasoning, or provider caches.

## Working defaults and remaining decisions

Decision 002 selects project-only context for new tasks, explicit conversation continuations,
next-turn instruction refresh, and user acceptance before findings become shared context.
The questions below remain validation topics; instruction precedence and canonical runtime
storage still require evidence.

- Adopt native `WARP.md` precedence or make `AGENTS.md` the primary portable format?
  Inventory existing semantics and migration effects before changing behavior.
- Automatically apply project updates at every turn boundary or require consent per
  agent? Use visible revision status either way.
- Which findings may agents publish autonomously, and which become shared only after
  user acceptance? Prevent one mistaken conclusion from silently becoming universal truth.
- How much prior conversation should a new pane inherit by default? Compare project-only,
  selected snapshot, and full-history options with realistic token costs.
- Which store owns canonical events when Pi is selected? Avoid two independently
  mutable stores that disagree after a crash.

## Experiments before claiming shared context works

| Experiment | Pass evidence |
| --- | --- |
| Two panes inherit v1 | Redacted actual requests contain identical intended rules/materials, with separate session IDs |
| Publish v2 while agent A runs | A's in-flight input remains v1; A and B visibly adopt v2 at chosen boundaries |
| Change instructions and cwd | Deterministic applicable-rule set, visible source/version, no stale path assumption |
| Fork a conversation after a file edit | New agent receives the result as evidence without rerunning the edit |
| Provider A → B with smaller context | Original events survive; any summary/omission is recorded and visible |
| Conflicting published findings | Provenance and supersession are inspectable; no silent overwriting |
| Restore two panes and a child | Session/revision/parent links survive, with no duplicate execution |

Next step: trace the exact native and Pi request conversion paths, then construct a
two-session fixture with recorded context manifests. This report does not complete R06.
