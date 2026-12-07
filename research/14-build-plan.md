# R14 — Next work after the first research pass

Status: provisional research-to-build sequence; G1 remains open. Updated 2026-12-07.

## In plain language

The most promising path is to keep Warp's native panes and conversation UI, reuse its
existing external-agent integration points, and add a workspace layer that tracks agents
and shares context. Subscription usage means the workspace probably needs more than one
execution engine. We should prove these boundaries before implementing the full dashboard.

## Latest progress

The unchanged macOS app built and restored two terminal panes after a clean restart.
Standalone Codex and Claude initialization passed. Pi ACP created a session and returned
the local fixture model. [E00](experiments/2026-12-06-runtime-preflight.md)
Two separate Pi adapters then streamed concurrently. One acknowledged cancellation while
the other completed its turn. See the [two-agent cancellation experiment](experiments/2026-12-06-pi-cancellation.md).

Two Warp terminal panes then handled independent pending writes. A second run through the
compiled bridge verified cancellation and approval. See the [pane approval experiment](experiments/2026-12-06-pi-pane-approval.md).

The macOS debug app then displayed two independent Pi write requests in native conversations.
Cancel, allow once, deny, and a late click passed. A subsequent headless check verified the same pinned context in two independent turns
and a new revision in Beta while Alpha retained the original. [Context acceptance run](experiments/2026-12-06-pi-project-context.md)
[Native acceptance run](experiments/2026-12-06-native-pi-approval.md) · [Current handoff](HANDOFF.md)

Two attended Pi panes now accept free-form tasks and follow-ups. A desktop user handed off
Beta mid-turn, continued in its new session, reopened the source and submitted another
task in Alpha. Relaunch restored both panes with the same Warp and Pi IDs. The remaining
desktop checks are typing in both restored panes, opening the source after relaunch and
confirming an interrupted write executes only once. All three passed headlessly.
[Acceptance runs and reproduction steps](HANDOFF.md)

## Ordered tasks

1. **Maintain the terminal baseline.** The macOS build, split, and clean restart passed.
   Use [R02](02-build.md) for reproduction and storage measurements.
2. **Prove official subscription integration boundaries.** Follow R15. Start with
   no-inference protocol initialization using isolated configuration. Pass: supported
   adapter starts without changing the user's existing agent settings or requesting a model.
3. **Prove existing Pi/ACP reuse.** Use the versions from E00 with a separate adapter process per agent. Pass: local lifecycle,
   event rendering, model discovery and an explicit attended-approval contract are understood.
4. **Record G1 as a decision with evidence.** Compare native, existing adapters, direct RPC
   and SDK sidecar. Select runtime/session/tool ownership per supported route. Pass: one
   dashboard contract maps to every chosen runtime without pretending their tools are identical.
5. **Define the shared workspace and agent registry.** Agent ID, runtime, selected model,
   auth/billing source, status, parent, working directory/worktree, context revision, session
   reference and pane bindings. Pass: hiding a pane does not lose or silently cancel its agent.
6. **Build two native panes with real independent agents.** Reuse pane/conversation code.
   Add explicit model selection, lifecycle controls and context inspector. Pass: cancellation
   and input reach only the intended agent; applied context revisions are visible.
7. **Add a Handoff button to each agent pane.** One click builds a compact continuation
   prompt, clears the active view, and starts a new conversation and runtime session in
   the same pane. Keep its working directory, model, and billing route. The button is
   available while idle, streaming, awaiting approval, or interrupted. A cross-runtime
   handoff and a model switch remain separate controls.
8. **Add read-only delegated children.** User-created and agent-created runs use the same
   registry. Pass: parent/child identity, bounds, usage source and cancellation are correct.
9. **Complete persistence and editing isolation.** Test partial runs and conflicting edits
   before enabling concurrent writing children. Pass: no unexamined duplicate side effects.
10. **Later: a textable agent like Photon.** Follow R17 after the dashboard and recovery
    work. Text it for status, task submission, and coordination of existing agents.
    Provider choice remains open; Photon is the experience reference. Evaluate voice
    calls separately as an optional later extension.

Do not estimate a release date until the first three tasks resolve compatibility and build
unknowns. Later implementation tasks should use narrow tests/checks from AGENTS.md. These
are sequenced outcomes, not permission to enable unattended approval behavior or change
provider billing silently.

## Handoff button behavior and acceptance

The attended Pi implementation passed the four-state headless check on macOS arm64.
[Observed results and input comparison](experiments/2026-12-06-pi-project-context.md#compact-handoff)

- Capture the source conversation and a cutoff when the user clicks. Stop an active turn,
  expire pending approvals, and record the last confirmed tool outcomes. If a tool may
  already have acted, include what the next agent should inspect before taking action.
- Build a bounded first prompt from the goal, current instructions and revision, decisions,
  progress, outstanding work, and relevant file or commit references. Link back to the
  source for long logs and prior messages. Keep the exact generated prompt inspectable.
- Open the fresh session and submit that prompt once. Switch the pane to the new conversation
  after submission is accepted, preserving the source transcript for reference. If setup
  fails, keep the source visible. Deduplicate repeated clicks and handle an uncertain
  delivery by checking the destination before retrying.
- Verify headlessly from each state. Check new session and conversation IDs, exactly one
  opening prompt, continued access to the source, and isolation from the sibling pane.
  For a long fixture conversation, compare first-request input tokens with a same-session
  follow-up using the same model and instructions. Check the actual provider payload for
  the required facts and absence of the bulk transcript. Record input estimates separately
  if the fixture provider supplies no token usage.

## Decisions still open

- Validate the adopted context update/inheritance defaults against real adapter behavior.
- Supported subscription routes for the user's actual plans.
- Existing Pi/ACP integration versus direct RPC/SDK fallback.
- How much native tool execution to retain for each official agent runtime.
- Measure whether the initial two-running-agent limit should change.
- Distribution identity and runtime installation/update strategy.
