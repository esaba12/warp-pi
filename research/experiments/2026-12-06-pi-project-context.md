# Shared project context across two Pi conversations

The attended Pi launcher accepts a UTF-8 project instructions file through
`WARP_PI_PROJECT_INSTRUCTIONS`. At the start of each turn, Warp reads the file once. The native
user query shows the first 12 hexadecimal digits of the file’s SHA-256 hash. The ACP
user message carries that label and the captured instructions. Each turn gets its own
snapshot. An unreadable or empty configured file stops the launch.

## Reproduce without taking focus

Run from the repo root with Cargo on PATH and the pinned local Node and Pi packages
from the [runtime preflight](2026-12-06-runtime-preflight.md).

```sh
CARGO_INCREMENTAL=0 CARGO_PROFILE_TEST_DEBUG=0 \
  .note/runtime-probe/node_modules/node/bin/node research/scripts/pi-acp-context.cjs
```

The script creates temporary Pi homes and a loopback model endpoint, then runs the
opt-in Rust test in WarpUI’s in-memory window manager. Each test window contains a
native terminal view and AI conversation model. The test supplies the fixture directories
directly to the same launch path used by the desktop control. It reads the display query
from the conversation model. The endpoint independently checks Pi’s actual HTTP requests.
The fixture cleans up when the test finishes.

Alpha’s first model request waits while Beta exercises the follow-up path. Alpha then reads
a file in its own temporary home, triggering a second model request after the context
change. Each request must contain its expected task, revision label, and instructions.
The endpoint rejects sibling markers and checks the revision on the current user message.

## Original fresh-launch experiment on macOS arm64

Two runs passed with Pi 1.8.0, pi-acp 0.0.35, and Node 22.19.0. In the repeat
run the endpoint recorded the following messages.

| Request | Pinned context | Workspace value |
| --- | --- | --- |
| Alpha, start | `9c2293f9bf47` | `JUNIPER-41` |
| Beta, first task | `9c2293f9bf47` | `JUNIPER-41` |
| Beta, new task after replacement | `775bf9d2ca28` | `COBALT-82` |
| Alpha, tool result in the original turn | `9c2293f9bf47` | `JUNIPER-41` |

Warp’s native display queries retained the matching revision labels. The endpoint found
Alpha’s private read result in its final request and no sibling task or reply markers
in any request. The ACP suite passed 219 tests. The opt-in headless test ran separately.

Beta’s second launch created a fresh Pi session and native conversation in the same
test pane. The extended check below retains this case.

## Same-session follow-up

The original follow-up check used five requests. After Beta’s first turn completes, the test replaces the
instructions and sends a follow-up to the same Warp conversation. The first reply
contains a private value that the follow-up prompt does not repeat. On macOS arm64,
the provider observed the following five requests.

| Request | Current instructions | History observed |
| --- | --- | --- |
| Alpha, start | `JUNIPER-41` | Alpha’s task |
| Beta, first turn | `JUNIPER-41` | Beta’s first task |
| Beta, follow-up | `COBALT-82` | Beta’s first task, its original instructions, and its reply containing `beta-private-ORCHID-73` |
| Alpha, tool result | `JUNIPER-41` | Alpha’s own read result |
| Beta, fresh launch | `COBALT-82` | Fresh task only, with all prior Beta markers absent |

The native test confirmed that Beta retained its adapter PID, ACP session ID and Warp
conversation ID across the follow-up. Its conversation held two user queries in order,
each labeled with the hash of that turn’s instructions. The fresh launch received new
session and conversation IDs. All five requests passed the sibling-history check.
The 219 regular ACP tests passed separately. This run used a fixed prompt. The subsequent desktop run exercised free-form
composition in both panes. [Desktop observations](../HANDOFF.md#desktop-composer-acceptance--december-7)

## Idle adapter recovery

The six-request recovery experiment ran while Warp and both test windows stayed open.
After Beta completes two turns, the test kills its adapter, waits for the process to exit,
and moves its transcript aside. A follow-up reports a restore error, leaves both displayed
queries intact, and makes no provider request. The test puts the transcript back and
submits another follow-up. Warp loads the previous ACP session in its original directory,
checks the replayed user messages against the ordered digest of the completed prompts, and
sends the new prompt. A load failure keeps the old session reference available for retry.

On macOS arm64 the loopback endpoint received six requests. Beta’s recovered request
contained its first private reply and its second reply, with `COBALT-82` on the new
prompt. Its adapter PID changed while both the ACP session ID and Warp conversation ID
stayed the same. Warp showed exactly three user queries after recovery. Alpha’s tool
result still carried `JUNIPER-41`, and Beta’s subsequent fresh launch excluded the
earlier transcript. All 219 regular ACP tests passed separately.

This run kept the session reference in memory. The later restart check exercised
persisted Pi bindings across two Warp processes. [Restart results](../HANDOFF.md#restart-recovery)

## Interruption during a write

The headless command also holds Alpha’s first response while Beta asks Pi to write
`beta-private-marker.txt` in Beta’s temporary directory. A Beta-only Pi extension records
one line after the write and holds the result at a confirmation prompt. The test waits
for that prompt, reads the changed file, then terminates Beta’s active adapter. This
places the interruption after the local side effect and before Warp receives its result.

On macOS arm64, Warp’s pane status and native conversation error both identified the
unconfirmed tool outcome. The stale approval could no longer be answered. Attempting a
follow-up on the interrupted session added no query or model request. An explicit fresh
launch started with clean history, and Alpha’s outstanding tool turn completed with its
original instructions. There were seven model requests and one recorded write. All 219
regular ACP tests passed separately.

The file and execution count are independent fixture evidence. At runtime Warp only knows
that the adapter stopped reporting before it confirmed the tool result.

## Compact handoff

Run the headless command at the top of this page. It invokes the desktop Handoff action
through two in-memory Warp terminal views, the pinned Pi adapters and one loopback model.

The button captures the source conversation and message cutoff, original goal, latest
request, up to six recent public outputs or tool records, and up to four open tasks.
The prompt carries current project instructions and any recorded uncertainty about tool
effects. A follow-on handoff carries forward the bounded brief. Long logs stay in the
source history. The destination uses the same working directory and configured Pi model.

| State at click | Headless observation |
| --- | --- |
| Interrupted after a write | A forced adapter launch failure kept the source selected. A subsequent handoff opened fresh Warp and ACP IDs. The prompt included the affected file and unknown outcome. |
| Idle | Two immediate clicks produced one destination prompt. The source transcript remained readable. |
| Streaming | The destination received the partial `streaming-checkpoint` visible at the cutoff. |
| Waiting for approval | A stale Allow action had no effect. The destination prompt named the pending approval and called for workspace inspection. |

The provider saw exactly one user message and zero prior assistant or tool messages
on each destination’s first request. All requests used the fixture model and stayed on
the correct agent’s route. Alpha finished independently. Beta’s original write count
remained one.

The macOS arm64 run compared the complete serialized `messages` arrays for Beta’s
long same-session follow-up and its first handoff. They measured 63,277 and 3,703 UTF-8
bytes respectively, about a 94% reduction. At four bytes per token, that estimates
15,820 and 926 tokens. The fixture reports no tokenizer or billing measurements.
The 219 regular ACP tests ran separately.
