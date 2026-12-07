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

Alpha’s first model request waits until Beta submits its second task. Alpha then reads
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

Run the command above. After Beta’s first turn completes, the test replaces the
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
The 219 regular ACP tests passed separately. The desktop control uses a fixture prompt.
Free-form composition, restart recovery, and live inference are outside this check.
