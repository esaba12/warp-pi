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
