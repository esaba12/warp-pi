# R15 — Use existing ChatGPT and Claude subscriptions

Checked: 2026-12-06. Status: official documentation, source review, and no-inference initialization; no login, token
inspection, credential changes, or paid inference performed. This is an integration
research finding, not a claim that this user's account or plan has been tested.

## The short answer

Subscription use is a realistic product requirement, but the routes differ by company.
For OpenAI, investigate the official **Sign in with ChatGPT** integration and Codex
app-server. For Claude, investigate running the **unmodified Claude Code binary** with
the user's own sign-in. Do not assume a subscription token is a general-purpose API key
that any agent runtime may reuse.

This changes our architecture comparison. We should preserve one dashboard and shared
workspace context while allowing a subscription-backed Claude Code session to have its
own execution engine. That is a recommendation to reconcile the new billing requirement
with the original single-agent experience; it is not a user-approved runtime decision.

## OpenAI: an official direct route exists

OpenAI's September 28, 2026 cookbook describes Sign in with ChatGPT for open-source
applications and local personal projects, with user consent to eligible plan usage.
Identity and permission to consume the plan are separate; neither grants the app access
to the user's ChatGPT conversations. Plan eligibility must be checked against current
registration docs and the actual account, rather than hard-coded from an example.
[Official integration cookbook](https://developers.openai.com/cookbook/articles/sign-in-with-chatgpt)

The model catalog and inference documentation specifies account-specific model discovery
and the public `https://api.openai.com/v1/responses` route. This flow must not be redirected
to ChatGPT's private `backend-api` endpoints. The UI should discover available models for
the selected account rather than promise every OpenAI model.
[Models and inference](https://developers.openai.com/siwc/token-sharing-open-source/models-and-inference)

Current preview constraints include streamed requests with storage disabled, explicit
history on HTTP requests, and restricted request fields/tools. The Responses `multi_agent`
field is unsupported, but the documentation distinguishes that from client-side child
agents using supported tools. Codex local thread resume still works. Token refresh and
process restart/resume requirements depend on the integration route.
[Preview limitations](https://developers.openai.com/siwc/token-sharing-open-source/preview-limitations)

The app must verify that consent includes `chatgpt.tokens.use.direct`. If consent is
absent or revoked, disable that billing route and explain recovery. OpenAI does not silently
switch plan-usage requests to API billing; our UI should not do that either.
[Errors and recovery](https://developers.openai.com/siwc/token-sharing-open-source/errors-and-recovery)

## OpenAI: Codex app-server is another supported integration surface

The app-server exposes authentication, history, approvals, streaming, and account/rate-limit
events for rich clients. Its docs distinguish Codex-managed ChatGPT authentication from
experimental externally managed tokens. They say local/open-source apps using app-server
auth can continue, recommend the newer Sign in with ChatGPT route, and exclude commercial
or hosted services from that legacy auth permission. A future commercial/hosted product
needs the appropriate integration arrangement rather than assuming local-fork rules apply.
[Codex app-server](https://learn.chatgpt.com/docs/app-server)

Codex's authentication guide distinguishes ChatGPT subscription access from API-key
usage-based access. Workspace administration can constrain access. A successful CLI login
therefore does not establish unlimited usage or permission to use every model.
[Authentication](https://learn.chatgpt.com/docs/auth)

## Claude: preserve the official runtime and sign-in boundary

Anthropic's current legal/compliance page explicitly permits end users to sign into an
unmodified Claude Code binary with their own subscription, including on platforms hosting
Claude Code under its stated conditions. The binary must remain unmodified, its authentication
choices must remain available, users authenticate for themselves, and the platform must not
resell/intermediate their usage. That page separately prohibits collecting or intermediating
Claude.ai credentials/session tokens and offering third-party Claude.ai login. For this
project, the promising route is an official Claude Code process owned by the user, not copying
its OAuth token into Pi or a new generic inference client.
[Claude Code legal and compliance](https://code.claude.com/docs/en/legal-and-compliance)

There is an important documentation nuance. The October 30, 2026 help article says Agent SDK
and `claude -p` runs signed in with a Claude plan still consume subscription limits; the
earlier announced billing change remains paused. It also distinguishes plan-bundled API
credits from subscription-authenticated usage.
[Claude plan billing help](https://support.claude.com/en/articles/15036540-use-the-claude-agent-sdk-with-your-claude-plan)

Meanwhile the Agent SDK overview describes running Claude Code as a library, but still
directs third-party products to API-key authentication unless previously approved. Do not
read the billing help article as unrestricted permission to implement Claude OAuth in our
own runtime. Prefer the explicit unmodified-CLI route for the first spike; clarify the SDK
product boundary before distributing an SDK-based subscription sign-in experience.
[Agent SDK overview](https://code.claude.com/docs/en/agent-sdk/overview)

## What Pi and Warp already provide

Pi source pinned at `38884a82562f5dade0a86ba838e3c6c32c440462` documents both `openai`
Sign in with ChatGPT and `openai-codex` subscription providers. Its current subscription
table does **not** list Claude. This supersedes assumptions based on older Pi tutorials.
Pi support is technical evidence; provider documentation remains the authority on permitted
auth routes. Validate its exact SIWC request/refresh behavior before reuse.
[Pinned Pi subscription docs](https://github.com/earendil-works/pi/blob/38884a82562f5dade0a86ba838e3c6c32c440462/packages/coding-agent/docs/subscriptions.md)

At Warp revision `46ce2b203bfefa4fb11b05abffcca2dc1d22f07f`:

| Source | Finding | Consequence |
| --- | --- | --- |
| `app/src/ai/chatgpt_subscription.rs:21` | Native link is owned by warp-server | Cannot assume the fork inherits Warp's hosted account linkage |
| `app/src/ai/agent_sdk/driver/harness/codex.rs:77` | Checks official `codex login status` | Reuse official CLI auth boundary in a local spike |
| Same file, `:577`, `:591` | API-key seeding is conditional on a resolved key | Audit launch environment so API credentials do not unexpectedly select billing |
| Same file, `:659` | Config directory comes from `CODEX_HOME` or default | Separate product state without overwriting existing user settings |
| `app/src/ai/agent_sdk/driver/harness/claude_code.rs:89` | Checks official Claude auth status | Existing adapter can inspect readiness through the CLI |
| Same file, `:722`, `:810`, `:839` | Launch setup modifies config/trust/permission-related settings | Do not reuse setup unchanged for interactive dashboard sessions |

These are source observations, not evidence that credentials or subscription billing work
in the fork. See R03/R05 for the broader transport and credential review.

## Proposed dashboard billing model

Show **runtime**, **provider/model**, and **billing source** separately. Examples:

- Pi → OpenAI model → ChatGPT plan via official SIWC.
- Codex → supported OpenAI model → ChatGPT plan.
- Claude Code → Claude model → user's Claude subscription.
- Pi/native runtime → configured provider → API billing.

Switching runtime is more than changing model. Share project instructions and published
evidence through the workspace layer, but disclose when a handoff reconstructs context in a
new engine. Do not promise identical hidden state or identical built-in tools. Multiple panes
also do not create independent allowances for one account. Display available provider usage
information; if exact remaining allowance is unavailable, say unknown rather than inventing it.

## Next verification steps

The later [textable agent feature](17-messaging-and-phone.md) should route to these same
workspace sessions. If it introduces hosted workers or a relay, recheck each provider's
integration conditions for that deployment. A text interface does not itself extend
subscription rights, remove limits, or cover messaging/speech charges. Infrastructure
is undecided and voice calls are optional.

1. Compare Pi's pinned SIWC implementation with official registration, consent, model
   discovery, request restrictions, token refresh, and revocation documentation.
2. Exercise Codex app-server and unmodified Claude Code adapters with isolated configuration
   and attended approvals, initially without any model request.
3. Before a later billing test, explicitly select account and billing source; remove
   ambiguous inherited API-key overrides from that child process's configuration.
4. Run one bounded task through each chosen subscription route and verify the reported
   authentication/billing mode and usage evidence. A “connected” badge alone is insufficient.
5. Test usage exhaustion, expired login, model unavailability, and no-consent behavior.
   Preserve work; offer a user-selected alternative without automatic paid fallback.
6. Resolve Claude SDK product-auth ambiguity if choosing that route, and recheck all policy
   and plan-specific details before distributing beyond the local/open-source prototype.

No numeric task quota or concurrency entitlement is asserted here. Those depend on current
plan/account policies and workload, and no account was inspected in this research pass.

## Executed startup probes

[E00](experiments/2026-12-06-runtime-preflight.md) records successful initialization and
clean shutdown for Codex 0.174.0 and Claude Code 2.1.337. Neither probe sends a model
request. Claude bare mode reports no token source and excludes OAuth/keychain use, so
this does not verify subscription authentication. Account-specific billing remains pending.
