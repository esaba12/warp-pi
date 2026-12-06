# R13 — Evidence ledger and next experiments

Status: baseline audit and source research only. Date: 2026-12-06.

## What has actually been tested

| Check | Result | Limit |
| --- | --- | --- |
| Local fork and remotes | Existing checkout and fork configured | No app behavior established |
| Read-only preflight script | Ran successfully | Reports missing Rust/Cargo, cargo-bundle, and LFS |
| Xcode and disk | Xcode 26.3; about 13 GiB free | Metal availability and build storage unmeasured |
| Source trace | Found native server routing, Pi/ACP integration, pane/session primitives | Source evidence, not executed behavior |
| Official auth docs | Subscription routes and constraints recorded in R15 | No account/plan eligibility or billing verified |

No app compilation/launch, provider inference, subscription authentication, concurrent
agent execution, or crash-recovery experiment has been performed. Any dashboard concept
shown in conversation is simulated and makes no network requests.

## First executable experiments

| Order | Experiment | Pass evidence | Dependency |
| --- | --- | --- | --- |
| 1 | No-inference official runtime handshake | Version, protocol initialization, supported capabilities, clean shutdown | Installed CLI and isolated configuration strategy |
| 2 | Pi + pi-acp compatibility | Pinned versions start and exchange initialization events | Compatible Node/runtime installation |
| 3 | Unmodified Warp GUI | OSS debug bundle launches with separate data profile | R02 toolchain/storage prerequisites |
| 4 | Attended adapter approval | Approval-required action remains pending until the correct user's decision | Explicit policy changes in experimental integration |
| 5 | Two visible agent panes | Independent identity/stream/cancel; shared context revision shown | Native launch + tested adapter |
| 6 | Subscription routing smoke | Chosen official auth route, bounded task, provider-side usage evidence, no API fallback | Deliberately configured account and route |
| 7 | Context handoff | Receiving agent gets instructions, task, and evidence; no repeated edit | Canonical context manifest + adapter injection |
| 8 | Cross-provider child | Same registry as manual agents, parent relation, bounded permissions and cancellation | Supervisor contract |
| 9 | Crash/restart | Restored identity/context; ambiguous tool outcome shown rather than retried | Persistence integration |

Use temporary fixture repositories. Preserve source history, pin tool versions, redact
credentials, and distinguish passing protocol tests from passing live provider calls.
Account-specific checks require real usage evidence; an authenticated status alone does
not prove which allowance was charged.

## Later text-agent validation

Later R17 validation is separate from the native build gate: a text request must map to
the existing workspace/session, appear in desktop activity, survive offline queuing, and
not start duplicate work on webhook retry. Test signed fixtures before live messaging.
Voice-call experiments are conditional on choosing that optional extension.

## Measurements not yet available

Build duration/storage, runtime memory per agent, first-event latency, switch/handoff
overhead, UI responsiveness with multiple panes, and exact provider cost/limits. Set targets
after collecting baseline data rather than inventing performance estimates.
