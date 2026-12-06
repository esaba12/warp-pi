# Shared project context across two Pi conversations

The attended Pi launcher accepts a UTF-8 project instructions file through
`WARP_PI_PROJECT_INSTRUCTIONS`. At launch, Warp reads the file once. The native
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
The endpoint rejects the other agent’s private markers or an unexpected revision.

## Observed on macOS arm64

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
test pane. Follow-ups in a persistent session and graphical layout remain unverified
by this check.
