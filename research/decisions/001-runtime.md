# G1 — Runtime selection

Status: open; candidate direction recorded 2026-12-06. This is not a completed gate.

## Direction

Use one native workspace over supported agent runtimes. Evaluate Codex app-server,
unmodified Claude Code, and Warp's existing Pi/ACP adapter before building a new bridge.
Prioritize Codex and Claude Code for subscription-route validation; Pi remains the
candidate for broader provider selection. This shortlist is not a support commitment.

The workspace should own agent identity, pane bindings, context revisions, parent links,
and routing. Each runtime should remain authoritative for its conversation and tool
execution unless a specific tested adapter delegates execution to Warp. Workspace events
may reference runtime sessions; they must not become a competing mutable transcript.

## Evidence

- Source findings and alternatives: [R04](../04-runtime-options.md).
- Codex 0.174.0 and Claude Code 2.1.337 both passed standalone, no-inference initialization
  and clean shutdown on macOS arm64: [experiment E00](../experiments/2026-12-06-runtime-preflight.md).
- Neither probe ran through Warp. Claude's probe used bare mode, which excludes subscription
  authentication. No account entitlement, live inference, or billing route was verified.
- Node 22.19.0, Pi 1.8.0, and pi-acp 0.0.35 initialized. The adapter created a session
  with the configured local fixture model and refused session creation with no provider.
- Use one pi-acp 0.0.35 process per active agent for the two-pane experiment. The installed
  adapter disposes other sessions in the same process when creating or loading a session.
  Two independent adapter processes passed the [targeted cancellation test](../experiments/2026-12-06-pi-cancellation.md)
  three times. The [pane approval experiment](../experiments/2026-12-06-pi-pane-approval.md) verified cancel, deny,
  and allow with a real Pi write in terminal panes, plus cancel and allow over the Warp bridge.
  Native conversation controls and attended policy integration remain open.
- The unchanged macOS OSS app built and restored two terminal models after a clean quit.
  Agent session persistence and approval routing still require separate experiments.

## Evidence required to close G1

For each selected adapter, record the exact version, launch configuration, session/tool
owner, instruction delivery mechanism, permission behavior, cancellation, recovery, and
auth/billing boundary. A startup handshake alone does not satisfy these requirements.

1. Run unchanged Warp with an isolated debug profile.
2. Pin and initialize Pi/ACP, or explicitly defer that route with a documented reason.
3. Demonstrate an approval-required action waiting for the correct pane's decision;
   deny and cancel must not execute it. Avoid inherited unattended policies.
4. Demonstrate context injection and interrupted-session restoration without replaying edits.
5. Verify supported auth selection and a bounded live task with provider-side billing evidence.
6. Map selected runtimes to the same workspace contract, with capability differences visible.

## Alternatives and reversal criteria

Native Warp inference remains a candidate only if its hosted-service dependencies have an
acceptable local path. Direct Pi RPC is the fallback when the existing ACP integration has
a demonstrated gap. An SDK sidecar is justified only by a concrete missing capability.

Revisit this direction if an adapter cannot preserve attended approvals or durable sessions,
or if a supported subscription route cannot be used in the intended deployment. Do not
silently replace subscription usage with API billing to make a prototype appear to work.

Next, exercise the adapters inside Warp, starting with attended approval routing. Product/context defaults are recorded separately in [decision 002](002-workspace-contract.md).
