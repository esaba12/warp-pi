# R17 — A textable workspace agent, inspired by Photon

Status: later-stage research track; initial vendor documentation reviewed, no integration
implemented. Date: 2026-12-06. User clarification: Photon is a text agent. Treat that
as an experience reference; the specific product/link and infrastructure are not confirmed.

## In plain language

Give the workspace an address you can text. Ask
“How is the review going?”, start a task, or stop an agent while away from the desktop.
The request should reach the same agents and task history shown in Warp, rather than a
separate chatbot that knows nothing about the project.

The target is a textable agent like Photon: a conversational entry point that can report
progress and coordinate workspace tasks. Choosing a messaging API is a separate technical
decision. The vendor research below does not establish that photon.codes is the product
the user meant or that its API should be selected.

Place this after the native dashboard, persistent agent registry, and session recovery.
Text is the planned experience; voice calls are an optional later extension. The initial
proposed audience is the workspace owner. Customer-facing
bots and agents calling other people are separate scope decisions, not assumed requirements.

## Infrastructure candidates, separate from the experience reference

| Candidate | Documented capability | What to verify later |
| --- | --- | --- |
| Photon (`photon.codes`) | Photon 2.0 advertises a unified platform including iMessage, SMS/RCS, WhatsApp, Telegram, email and voice | Correct product identity, available plans/channels, setup, hosted versus self-hosted requirements, region/number availability and actual voice interface |
| Twilio | Agent Connect documents connecting existing LLM applications to messaging and voice | Minimal SMS/voice integration, operating costs, phone number setup and whether its orchestration is needed |

Sources checked 2026-12-06:
- [Photon 2.0 announcement](https://photon.codes/blog/introducing-photon-2.0).
- [Twilio Agent Connect](https://www.twilio.com/docs/conversations/agent-connect).
- [Photon webhook quickstart](https://github.com/photon-hq/docs/blob/main/webhooks/quickstart.mdx).
- [Photon webhook delivery](https://github.com/photon-hq/docs/blob/main/webhooks/delivery.mdx).

Photon's webhook docs describe signed events and bounded at-least-once delivery, which
means duplicate events and offline handling matter. The indexed Spectrum webhook docs
and newer 2.0 announcement use different API surfaces. Pin and verify the current supported
API before implementing; do not mix examples across generations. No numeric price, service
availability, delivery guarantee, or account eligibility has been established here.

## Proposed architecture

```text
Your text (voice optional later)
    -> channel adapter (provider to be selected)
    -> authenticated workspace inbox and durable queue
    -> existing agent registry / session
    -> existing runtime and tool permissions
    -> concise reply + desktop activity record
```

The channel carries requests and responses; it should not become a second source of
truth for coding-agent context. Map the sender and thread to an explicitly selected
workspace/agent. Ask for clarification if “fix it” could target several projects.

If the Mac is asleep, either queue the task and say it is queued or route it to an
explicitly configured always-on worker. A messaging service does not automatically keep
the local coding runtime alive. Research relay hosting and remote-worker subscription
conditions separately from the local-only auth conclusions in R15.

## Questions to resolve

1. Which behaviors of the referenced Photon text agent should we emulate? Confirm the
   specific product before researching its UX. Which text channels should ship first,
   and is voice still desirable as a later extension?
2. Dedicated agent number versus existing account/number; hosted versus local bridge;
   installation and ongoing cost for each option.
3. Secure pairing of the workspace owner, sender identity changes, group-message behavior,
   revocation, and routing to the correct project/agent.
4. Webhook verification, atomic event deduplication, ordering, acknowledgments, retries,
   expiry, delivery receipts, and queued/offline status.
5. Which actions may be requested remotely? Start with status and bounded task submission;
   keep the same tool policy and require a clear action identity for consequential approvals.
6. How are desktop and phone steering coordinated? Define cancellation, queued messages,
   concurrent input, and stale approvals without replaying an already-completed operation.
7. Which project content can leave via messaging? Summarize long logs; keep credentials
   out of replies; use explicit artifact links instead of dumping whole transcripts.
8. How does a voice call handle interruption, transcription errors, disconnects, and
   work that outlasts the call? Can a text recap continue the same task afterward?
9. Separate channel charges, speech processing, and model/subscription usage in the UI.
   Do not assume Claude Code/Codex subscriptions cover phone or speech service costs.
10. Recheck provider-specific number registration, outbound contact requirements and
    recording/transcription settings when choosing actual regions and call behavior.

## Later-stage delivery sequence

1. Text status/completion updates for one explicitly paired owner and workspace.
2. Text task submission and steering into existing sessions, with visible desktop history.
3. Durable offline queue and explicit worker reachability; restart/retry verification.
4. Optional, if selected later: voice status/task interface, interruption handling, and text recap.
5. Broader channels or other recipients only after separately defining that product scope.

Acceptance: a text selects an existing agent, appears in its desktop activity, executes
at most one logical task despite duplicated delivery, and returns accurate status. Offline
requests are labeled queued. An unknown sender cannot control the workspace. A canceled
or disconnected call must not cause hidden repeated tasks. Test with signed local fixtures
before connecting numbers or sending messages.

This research authorizes no number purchase, account connection, live text/call, public
webhook deployment, or change to the current build milestone.
