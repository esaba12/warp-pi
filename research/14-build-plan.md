# R14 — Next work after the first research pass

Status: provisional research-to-build sequence; G1 remains open. Date: 2026-12-06.

## In plain language

The most promising path is to keep Warp's native panes and conversation UI, reuse its
existing external-agent integration points, and add a workspace layer that tracks agents
and shares context. Subscription usage means the workspace probably needs more than one
execution engine. We should prove these boundaries before implementing the full dashboard.

## Ordered tasks

1. **Resolve local build prerequisites.** Use R02's audited setup plan. Verify assets,
   compiler, Metal, available disk and separate debug data paths. Pass: unchanged Warp runs.
2. **Prove official subscription integration boundaries.** Follow R15. Start with
   no-inference protocol initialization using isolated configuration. Pass: supported
   adapter starts without changing the user's existing agent settings or requesting a model.
3. **Prove existing Pi/ACP reuse.** Pin compatible Node, Pi, and pi-acp. Pass: local lifecycle,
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
7. **Add handoff and supported model switching.** Same-runtime switch and cross-runtime
   handoff are distinct operations. Pass: task/evidence survive, and any reconstructed or
   summarized context is inspectable.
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

## Decisions still open

- Shared-context update policy and conversation inheritance defaults.
- Supported subscription routes for the user's actual plans.
- Existing Pi/ACP integration versus direct RPC/SDK fallback.
- How much native tool execution to retain for each official agent runtime.
- Initial number of visible/running agents and concurrency limits.
- Distribution identity and runtime installation/update strategy.
