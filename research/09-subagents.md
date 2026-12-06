# R09 — Agents and subagents in the same dashboard

Date: 2026-12-06. Status: proposed contract informed by source research; not implemented.

## Plain-language summary

A pane should represent an agent, not a permanent model choice. You can add a reviewer,
choose its model, and give it the same project brief. The main agent can do the same thing
through a spawn tool. Both kinds of agents appear in the dashboard and follow the same rules.

Sharing context should let agents benefit from each other's findings without dumping every
partial sentence and unrelated tool result into every other conversation. The recommendation
is shared project knowledge plus a separate working conversation for each agent. The dashboard
must make that distinction visible instead of claiming every agent knows everything instantly.

## Evidence from this pass

Pi's pinned [SDK documentation](https://github.com/earendil-works/pi/blob/38884a82562f5dade0a86ba838e3c6c32c440462/packages/coding-agent/docs/sdk.md)
defines a session as one conversation with its model, tools, queues, and resources. Its
[session documentation](https://github.com/earendil-works/pi/blob/38884a82562f5dade0a86ba838e3c6c32c440462/packages/coding-agent/docs/sessions.md)
distinguishes branching within a session from copying an active branch into a separate
session. That is useful infrastructure, but not a complete multi-agent supervisor.

Warp already has child dispatch and aggregation in
`app/src/ai/blocklist/action_model/execute/run_agents.rs`, launch handling in `start_agent.rs`,
and native Pi ACP rendering/configuration described in [R04](04-runtime-options.md).
The next step is testing reusable launch and status machinery against the local dashboard
contract, not assuming hosted orchestration is the right architecture.

## Proposed shared contract for manually added and spawned agents

| Field | Meaning |
| --- | --- |
| `agent_id` | Stable identity used by pane, events, approvals, and persistence |
| `parent_agent_id` | Optional parent; manually created peers need no parent |
| `task` | Specific assignment and expected deliverable |
| `provider`, `model`, `thinking` | Selected from configured capabilities; changes recorded per turn |
| `context_version` | Shared workspace snapshot used to start or update the agent |
| `conversation_id` | Independent agent history; optionally cloned from a chosen parent branch |
| `workspace` | Repository and working directory, with optional isolated worktree |
| `permissions` | Explicit tool and execution policy, never broader than the launching authority |
| `limits` | Concurrency, delegation depth, deadline, and available usage/spend limits |
| `result` | Summary, evidence references, proposed edits, status, and known uncertainties |

The UI and spawn tool should call the same creation service. A user-added pane should not
become an untracked subprocess, and a model-spawned child should not be hidden from the user.

## Lifecycle proposal

```mermaid
stateDiagram-v2
    [*] --> Created
    Created --> Starting
    Starting --> Idle
    Starting --> Failed
    Idle --> Running
    Running --> WaitingForApproval
    WaitingForApproval --> Running
    WaitingForApproval --> Cancelling
    Running --> Idle
    Running --> Failed
    Running --> Cancelling
    Cancelling --> Stopped
    Idle --> Completed
    Completed --> [*]
```

This diagram separates an idle conversation from a completed assignment. Closing a pane
should not silently kill work; stopping an agent and hiding its pane are separate actions.
An unexpected process exit should surface a recoverable failure, not look like completion.

## Sharing rules to validate

- New panes inherit the selected workspace brief, instruction set, evidence, and permission
  policy. “Continue from this agent” additionally copies a specific conversation point.
- An agent's partial output is visible in its pane but not automatically authoritative shared
  knowledge. A published finding carries author, source, time, and context version.
- Shared updates are injected between turns; the UI shows pending or newer context. An
  agent currently in a tool loop cannot truthfully be shown as having consumed future updates.
- A coordinator receives child results once with a stable result ID. Reconnect/retry must
  not insert the same result repeatedly or repeat the child's file edits.
- Conflicting findings remain attributable. Do not overwrite an earlier conclusion silently.
- Child conversations and logs remain inspectable after the parent accepts a summary.

## Execution limits and cancellation

Initially permit read-only children while edit isolation is researched. Proposed defaults
should bound concurrent agents and nested delegation, but exact numbers are undecided.
Separate model-request cancellation, tool-process cancellation, and overall agent shutdown.
Stopping a parent should present or apply a defined policy for its descendants, not leave
unobserved background work. A child waiting for approval must be dismissible on cancellation.

Usage aggregation should avoid counting the same child usage twice when it is reported to
the parent. Treat provider-supplied usage and estimated dollar cost separately. A claimed
hard spend cap needs pre-request enforcement and explicit treatment of in-flight requests.

## Acceptance scenarios

1. Add two panes using different providers; both can identify the same project instructions.
2. Change one pane's model without replacing its identity, assignment, or conversation.
3. Parent spawns a reviewer on another provider; its pane appears immediately and its final
   finding returns with an evidence link.
4. Publish a finding; another pane shows its context update and uses it at the next turn.
5. Deny a child's tool call; no other pane accidentally grants it.
6. Cancel one child while a sibling continues; cancellation is visible in both child and parent.
7. Restart with a running child; restore identity and known work without replaying mutations.
8. Reach a configured concurrency/depth limit; explain the limit and queue or reject explicitly.

All scenarios remain untested. Research dependencies: R06 context, R07 permissions, R08
persistence, and R10 edit isolation. The dashboard is now a first-class acceptance surface,
not a future visualization layered over headless orchestration.
