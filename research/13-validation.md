# R13 — Evidence ledger and next experiments

Updated 2026-12-07 with the attended Pi composer and restart results.

## What has actually been tested

| Check | Result | Limit |
| --- | --- | --- |
| Local fork and remotes | Existing checkout and fork configured | — |
| Build prerequisites | Rust 1.100.1, cargo-bundle 0.11.0, Git LFS assets, Metal Toolchain installed | First-build clean rebuild/storage not measured |
| Xcode and disk | Xcode 26.3; 21 GiB free after first build | target used about 10 GiB; clean-build peak not measured |
| Codex startup | 0.174.0 initialization and EOF shutdown passed | Standalone, no Warp adapter or inference |
| Claude startup | 2.1.337 control initialization and EOF shutdown passed | Bare mode, no token source; no subscription test |
| Pi ACP session | Local fixture returned a session ID and one model. Empty config reproduced the auth gate | No live provider or Warp adapter |
| Pi concurrent turns | Both streamed, Alpha cancelled, Beta completed in three runs | Local synthetic replies over ACP. See native Pi conversations below for UI routing |
| Pi attended write fixture | Cancel and deny left the marker absent. Approving in the sibling pane wrote its expected contents. The compiled bridge also passed the cancel/allow pair | Research client supplied the prompt. See the [pane approval experiment](experiments/2026-12-06-pi-pane-approval.md) |
| Native Pi conversations | Both writes waited. Cancel and a late click left Alpha absent. Allow once wrote exactly `beta`. A separate Deny ended the turn with its marker absent. | macOS arm64 debug build, single-turn local fixture. [Native acceptance run](experiments/2026-12-06-native-pi-approval.md) |
| Shared Pi project instructions | Two real adapters received the same first revision. A fresh Beta task received the update while Alpha retained the original revision across a tool call. Native display queries matched. | Headless Warp test views and a loopback HTTP endpoint. [Context acceptance run](experiments/2026-12-06-pi-project-context.md) |
| Idle Pi adapter exit | After two completed turns, Beta recovered with a new adapter PID, the same session and conversation, and both prior replies. A missing transcript stopped submission. | Warp stayed open. [Headless recovery experiment](experiments/2026-12-06-pi-project-context.md#idle-adapter-recovery) |
| In-flight Pi adapter exit | Warp recorded an unknown tool outcome in Beta’s conversation after a write, rejected a stale approval, and the fixture counted one execution. Alpha finished independently. | Local macOS headless fixture. [Interruption experiment](experiments/2026-12-06-pi-project-context.md#interruption-during-a-write) |
| Compact Pi handoff | Idle, streaming, pending approval and interrupted handoffs each submitted one compact opening prompt. The long fixture’s message payload shrank about 94%. | Headless macOS arm64, same Pi model. [Acceptance and measurements](experiments/2026-12-06-pi-project-context.md#compact-handoff) |
| Free-form Pi composer | Two desktop panes received distinct tasks. Beta accepted `continue` after mid-turn Handoff and reopened its source. Alpha accepted its own follow-up. Five provider requests. | Isolated macOS window and loopback provider. [Desktop observations](HANDOFF.md#desktop-composer-acceptance--december-7) |
| Warp restart with attended Pi panes | The restart check recorded four requests before exit, two follow-ups and one cancellation test after restart, and one interrupted write execution. Desktop relaunch preserved both panes’ Warp and Pi IDs with zero new requests. | Instrumented macOS desktop passed both composer submissions, source navigation and the interrupted write with one execution. OS keyboard focus was outside this run. [Restart fixture and results](HANDOFF.md#restart-recovery) |
| Authenticated local agent CLI | The macOS desktop broker listed and read restored sessions, delivered a follow-up once across retries, and stopped only the specified turn. Completed and cancelled outcomes survived relaunch. An interrupted write reported `unknown` and ran once. | Isolated desktop profile and loopback provider. Initial conversation creation still starts in the desktop app. [Commands and evidence](14-build-plan.md#first-agent-facing-workflow) |
| Terminal panes | Both marker commands ran. Clean relaunch restored two terminal models with one block each | Terminal history only |
| Source trace | Found native server routing, Pi/ACP integration, pane/session primitives | Source evidence, not executed behavior |
| Official auth docs | Subscription routes and constraints recorded in R15 | No account/plan eligibility or billing verified |

Concurrent Pi turns used a loopback fixture. See the [two-agent cancellation experiment](experiments/2026-12-06-pi-cancellation.md).
Live provider inference and subscription billing remain unverified. The proposed dashboard remains unimplemented.

Full commands, configuration isolation, and limitations: [E00](experiments/2026-12-06-runtime-preflight.md).
Working product defaults: [decision 002](decisions/002-workspace-contract.md).

## First executable experiments

| Order | Experiment | Pass evidence | Dependency |
| --- | --- | --- | --- |
| 1 (standalone passed; Warp integration pending) | No-inference official runtime handshake | Version, protocol initialization, supported capabilities, clean shutdown | Installed CLI and isolated configuration strategy |
| 2 (fixture session passed) | Pi + pi-acp compatibility | Verify events and tools through Warp | Local session fixture established |
| 3 (macOS baseline passed) | Unmodified Warp GUI | Terminal input, split, and clean restart passed | Full profile isolation audit open |
| 4 (Pi fixture passed) | Attended adapter approval | Approval-required action remains pending until the correct user's decision | Explicit policy changes in experimental integration |
| 5 | Two visible agent panes | Independent identity/stream/cancel; shared context revision shown | Native launch + tested adapter |
| 6 | Subscription routing smoke | Chosen official auth route, bounded task, provider-side usage evidence, no API fallback | Deliberately configured account and route |
| 7 | Per-pane Handoff button | From idle or mid-turn, one compact prompt starts a fresh session in the cleared pane. Required facts survive, input shrinks on a long fixture, and no tool or prompt repeats. | [Button behavior and acceptance](14-build-plan.md#handoff-button-behavior-and-acceptance) |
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
