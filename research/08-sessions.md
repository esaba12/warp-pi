# R08 — Sessions and crash recovery

Upstream source inspection on 2026-12-06. Baseline: upstream `46ce2b203bfefa4fb11b05abffcca2dc1d22f07f`.

## Plain-language summary

Warp already saves its native conversations locally and can reopen them. That is a
useful foundation, but it is not yet proof that an agent survives a crash safely or
that a Claude Code conversation can become a Codex conversation unchanged.

The dashboard should save an agent's identity separately from its pane and separately
from a harness's own session file. A pane can reopen the same agent, while an explicit
handoff can start another harness with the project briefing and selected evidence.
The interface should call that a handoff, rather than pretending to resume an identical
underlying session.

## Observed native persistence behavior

| Evidence | What the code establishes | Limit of the finding |
| --- | --- | --- |
| `app/src/persistence/agent.rs:50–142` | SQLite transaction updates conversation metadata, task snapshots, and derived summaries; absent tasks are deleted | Transactional database writes do not make external tools exactly-once |
| `app/src/persistence/agent.rs:44–48`, `:125–150` | Retention target is 200 conversations; eviction groups whole parent/child trees | Durable project history needs an explicit retention policy; this is not unlimited history |
| `app/src/ai/agent/conversation.rs:4030–4054` | Saving is conditional on driver persistence, restore-session settings, execution mode, and an available sender | Some sessions intentionally do not enter this local database |
| `app/src/ai/agent/conversation.rs:4083–4126` | Full task state and metadata are sent asynchronously to the SQLite writer | Enqueue success is not evidence of a committed write acknowledgment before a crash |
| `app/src/ai/restored_conversations.rs:20–52`, `:110–139` | Restore lazily loads local task data and hands each conversation out at most once; a failed load does not consume it | In-memory take-once behavior is not a persistent tool execution ledger |
| `app/src/ai/blocklist/history_model/conversation_loader.rs:66–104` | Empty child snapshots can be reconstructed with an optimistic root | The safety of resuming pending work still requires tests |
| `crates/persistence/src/model.rs:1172–1238` | Stored metadata includes parent links, harness type, run ID, pinned status, and event sequence | No cross-harness canonical transcript or shared-context revision contract is proven by these fields |

The source includes persistence and restoration tests, for example
`app/src/persistence/agent_tests.rs:62`, `:449`, `:564`, and
`app/src/ai/restored_conversations_tests.rs:51`. They were inspected, not executed in
this follow-up. They are useful starting points for targeted checks after build setup.

## Subscription-backed harness implications

Claude Code and Codex may own their own native session formats, identifiers, and resume
commands. Their current supported subscription and resume APIs require separate verified
research; source inspection here does not establish those external contracts.

The local launcher creates a fresh Claude session ID in
`app/src/pane_group/pane/local_harness_launch.rs:118–125`. That is evidence of a new-run
launch path, not a verified resume path. It also invokes Warp task registration later
in the same file (`:255–270`), so local execution is not synonymous with an entirely
local orchestration identity.

Proposed dashboard records:
- Stable workspace and agent IDs, independent of window/pane layout.
- Runtime/harness kind, native session locator, and supported resume capability.
- Parent/child links and task description.
- Last consumed shared-context revision and a handoff source/cutoff when applicable.
- Execution state with explicit unknown/interrupted outcomes after crashes.
- Provider/model history where observable, never inferred from a display label alone.

Keep native harness artifacts in their supported format. A shared handoff package can
carry goals, instructions, selected conversation evidence, file changes, unresolved
questions, and provenance. It should not replay tool calls or claim to transfer hidden
reasoning, provider caches, or native execution state.

## Attended Pi results · December 7

With session restoration enabled, the same Warp profile and the saved Pi transcript, two
completed panes resumed in a fresh test process. Warp verified the prior user messages
before forwarding each follow-up. A third pane whose process exited after a write showed
an unknown outcome, and the fixture counted one execution. Older conversations without
a saved Pi binding retain their Warp history. The desktop relaunch restored the IDs in
both panes. An instrumented macOS run then submitted through both composers,
reopened the original source and recovered the interrupted write with one execution. [Restart results](HANDOFF.md#restart-recovery)

## Gaps to resolve

1. What write acknowledgment and flush behavior exists at normal exit and forced crash?
2. How is a tool represented when its external side effect happened but its result was
   never committed? An uncertain state must not automatically rerun the mutation.
3. Which native/harness sessions are resumable after application restart versus only
   viewable as transcripts? Surface the distinction in the UI.
4. How should retention, pinning, archive/export, and deletion behave across a parent
   tree and its external harness artifacts?
5. How will the shared context manifest be stored without creating another conflicting
   copy of the session? Establish ownership before implementing adapters.

## Next bounded tests

| Test | Required observation |
| --- | --- |
| Normal native restart with two panes and a child | Same identities, parent links, context revisions, and layout references |
| Kill after tool mutation but before result commit | Recovery reports uncertainty; no silent repeated mutation |
| Interrupt writer / malformed snapshot | Actionable error, unaffected sessions still accessible |
| Restore hidden child with empty task snapshot | No duplicate launch and explicit interrupted/pending state |
| Exceed retention target with pinned work | Document actual behavior and choose user-facing retention policy |
| Claude/Codex native resume | Verify each supported native resume contract independently |
| Claude → Codex handoff | Preserved evidence and task continuity, visibly a new native session |

Broader crash coverage, child restoration and cross-harness continuity remain open.
