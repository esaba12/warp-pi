# R05 — Providers, credentials, and endpoint feasibility

Status: initial source findings; live provider matrix not yet tested.
Date: 2026-12-06. Checkout: `49957e085de0a56695a85459760a9e3a28671383`.
Code baseline: `46ce2b203bfefa4fb11b05abffcca2dc1d22f07f`.

Updated requirement: the user wants to use Claude Code and Codex subscription usage,
not only API keys. Subscription compatibility is therefore an architecture gate.

## Plain-language summary

Warp already has model/provider settings, secure credential storage, custom endpoint
definitions, and subscription-related code. The built-in agent forwards eligible
credentials to its configured server. Its custom endpoints require public HTTPS, so
that path does not currently cover a model listening on your laptop's localhost.

The existing Pi adapter offers a different route: it writes provider credentials and
base URLs into a private Pi configuration directory. We need to verify how that adapter
launches and how its credentials are sourced before claiming it works independently
of Warp services. For the dashboard, each agent should select from one provider catalog
without copying raw keys into pane context or messages.

## Source-confirmed capability inventory

| Area | Observed support | Evidence |
| --- | --- | --- |
| Native provider identities | OpenAI, Anthropic, Google, xAI, Unknown | `crates/ai/src/llm_provider.rs:8` |
| Stored provider key fields | OpenAI, Anthropic, Google, OpenRouter | `crates/ai/src/api_keys.rs:89` |
| Custom protocols | OpenAI Chat Completions, OpenAI Responses, Anthropic Messages | `crates/ai/src/api_keys.rs:112` |
| Custom model identity | Stable UUID config key, provider model name, display alias | `crates/ai/src/api_keys.rs:414` |
| Model metadata | Reasoning level, vision support, usage metadata, host configuration, context window | `app/src/ai/llms.rs:393` |
| Native provider credential injection | Provider keys, Grok token, conditional Bedrock and Gemini Enterprise credentials | `crates/ai/src/api_keys.rs:1167` |
| Native custom provider injection | Base URL, API key, protocol and models included in request | `crates/ai/src/api_keys.rs:1116` |
| Secure local storage abstraction | Serializes key state and writes via platform secure storage | `crates/ai/src/api_keys.rs:1323` |
| Pi generic provider credentials | Provider ID, API key, optional base URL; writes auth/model config | `app/src/ai/agent_sdk/driver/harness/pi.rs:125` |
| ACP model selection | Chooses advertised model/thinking options; fails on unsupported value | `app/src/ai/agent_sdk/driver/harness/acp/model_config.rs:17` |

An enum or configuration field is not proof of an available service, successful
authentication, or end-to-end provider compatibility. Live tests remain required.

## Local models: a real current limitation

The native custom endpoint validator requires `https`, rejects `localhost`, and rejects
loopback, private, unspecified, and link-local IPs
(`crates/ai/src/api_keys.rs:371`). The request exporter also requires a nonempty API key
(`:1135`). Thus neither an ordinary `http://localhost` model server nor a keyless endpoint
fits this path unchanged.

Do not simply remove validation and retain server-mediated routing: localhost from
the remote server would refer to the server, not the user's computer. Local inference
requires transport that executes on the user's machine plus an explicit local endpoint
configuration path. Pi's base URL generation is a promising candidate, not a completed
local-model test.

## Credential and subscription boundaries

Native member keys and custom endpoint definitions are gated by workspace policy
(`app/src/ai/agent/api.rs:337`). Eligible keys are sent as request settings to the Warp
server; see [runtime trace](03-warp-runtime.md).

Grok OAuth tokens have separate storage and refresh behavior. The native stream path
refreshes expired Grok credentials and surfaces a reconnect error on failed refresh
(`app/src/ai/blocklist/controller/response_stream.rs:573`). Native ChatGPT subscription
handling is documented in source as server-delegated; an explicit OpenAI key takes
precedence (`app/src/ai/llms.rs:31`, `:71`). These code paths do not establish that the
same authentication may be reused by a forked independent runtime.

The Pi harness creates a private directory with Unix mode `0700`, writes provider
credentials into `auth.json`, optionally writes provider `baseUrl` overrides into
`models.json`, and uses literal escaping for key values that Pi could otherwise interpret
(`app/src/ai/agent_sdk/driver/harness/pi.rs:34`, `:172`). Its credential input is managed
secrets plus selected environment resolution. Research must determine how to connect
this to locally configured user credentials without requiring hosted secret management.

Subscription support must be verified against the selected runtime and the provider's
current official documentation; no eligibility or terms conclusion is made here.
API keys alone no longer satisfy the requested product. See the dedicated subscription
research for current official integration options and constraints.

### Existing official-harness authentication seams

`CodexHarness` checks authentication with `codex login status`
(`app/src/ai/agent_sdk/driver/harness/codex.rs:77`). Its environment setup resolves the
existing Codex directory and skips API-key seeding if no key is available (`:577`).
The directory resolver uses `CODEX_HOME` or the default user directory (`:659`). When
seeding a key, the JSON type preserves unknown fields such as existing tokens (`:693`).
This demonstrates login-preserving configuration behavior, not a verified billing mode.

`ClaudeHarness` checks `claude auth status --json`
(`app/src/ai/agent_sdk/driver/harness/claude_code.rs:90`). Its setup modifies existing
configuration, including trust/onboarding and API-key approval metadata (`:722`, `:810`).
It also sets a dangerous-mode prompt preference (`:839`). Codex setup can write an
`AGENTS` override (`codex.rs:670`). These worker-oriented mutations must not be copied
unchanged into a user's shared CLI configuration for dashboard sessions.

The source suggests an honest integration direction: keep subscription authentication
inside the official Claude Code/Codex harnesses, while the dashboard shares workspace
instructions and explicit handoff context. Whether the product can also promise a
single interchangeable model runtime is a separate decision; do not conflate switching
harnesses with changing a model inside one runtime.

## Proposed provider catalog for the dashboard

Keep one workspace/application catalog, with entries containing:

- Provider ID and endpoint identity, protocol, credential reference, and health state.
- Model ID, display label, capabilities, context/output limits, and source/version of metadata.
- Optional reasoning controls, usage accounting method, and whether cost is known or estimated.
- Routing location: direct provider, local endpoint, or a deliberately configured proxy.

Each pane/run stores provider/model identity and settings by reference. Child agents
inherit allowed providers and permission limits, not raw credential strings in their
prompts. A model switch records an event and validates compatibility before the next turn.
Do not silently fall back to a different provider when authentication or rate limits fail.

## Experiments still required

| Experiment | Procedure | Pass condition |
| --- | --- | --- |
| Two provider protocols | One tool-using session each, then switch an existing session | Correct credentials/routing and preserved evidence |
| Local endpoint | Bind a test model-compatible endpoint to loopback | Requests originate locally and no remote proxy is needed |
| Keyless custom endpoint | Explicitly configure no-auth local transport | Intentional support or clear unsupported state |
| Missing/expired credentials | Inject a controlled auth failure | Recoverable pane error; no unrelated credential fallback |
| Rate limit/unavailable model | Mock controlled responses | Clear status, bounded retry, queued input retained |
| Different model capabilities | Switch to smaller/no-vision model | Explicit adaptation or refusal, preserved source history |
| Two simultaneous panes | Use different provider credentials/configurations | No cross-run credential or model leakage |
| Parent/child selection | Spawn reviewer with alternate allowed provider | Child uses chosen identity and returns attributable usage |
| Restart | Resume run after process exit | Model and credential reference restored safely |

Use mocked endpoints for fault injection and deliberately configured test credentials
for bounded live runs. Do not discover or use unrelated ambient keys merely because
they exist. Record provider/model versions and sanitized request shape; exclude secrets.

## Recommendations and open decisions

1. Reuse secure storage and model picker concepts, while separating the catalog from
   Warp's hosted entitlements and model discovery.
2. Evaluate the existing Pi/ACP credential path before writing a new provider adapter.
3. Make local endpoint support an explicit capability with local routing.
4. Keep API keys, subscription connections, and custom endpoint auth distinct in UX.
5. Decide whether provider availability is app-wide or workspace-scoped; workspace
   restrictions should constrain children consistently.

No provider calls, key writes, subscriptions, or endpoint configurations were performed
in this investigation. The live matrix remains unverified.
