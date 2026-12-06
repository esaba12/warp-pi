# Pi write approval in two Warp terminal panes

On macOS arm64, two Warp OSS terminal panes each ran a Pi agent with a pending write.
Both showed the request while both marker files were absent. Cancelling in Alpha ended
its turn with `cancelled` and left its marker absent. Beta still showed its pending
request. Approving in Beta wrote the expected contents and ended its turn with
`end_turn`. A separate denial in a Warp pane produced `end_turn` with the marker absent.

A second run used two terminal sessions with the compiled Warp OSS `acp-bridge` worker
between each research client and pi-acp. Both reached a pending approval. Alpha cancelled
and Beta completed its approved write. Both workers exited successfully.

## Reproduce

Use the local Node and Pi packages installed for [E00](2026-12-06-runtime-preflight.md).
From the repository root in the first pane run the following command.

```sh
.note/runtime-probe/node_modules/node/bin/node research/scripts/pi-acp-pane.cjs alpha
```

Run the same command with `beta` in another pane. Wait until both show
`write pending [allow/deny/cancel]>`. Enter `cancel` in Alpha, confirm Beta is still
waiting, then enter `allow` in Beta. Run again with `deny` to check rejection.
To exercise the compiled bridge, append the following executable path to each command.

```text
target/debug/bundle/osx/WarpOss.app/Contents/MacOS/warp-oss
```

Each client uses an isolated temporary Pi home and a loopback provider that emits a
fixed call to Pi’s write tool. The fixture extension asks for confirmation before the
write and blocks it unless approved. The client checks the session ID on the ACP request,
checks marker absence both before and after the decision is typed, and checks the file
contents or absence at turn completion. No external model or account is needed.

## Native integration boundary

The Warp GUI supplied the terminal panes and keyboard focus. The research client rendered
the prompt and answered ACP requests. In the bridge run, the compiled worker handled
transport while the research client still owned the decision.

The product integration needs an attended request handler bound to the originating
conversation and pending request. pi-acp 0.0.35 maps extension confirmations
to tool kind `other`. Warp’s current unattended handler treats an unclassified request
as allowed. A native control must retain the request until an explicit decision or
cancellation and discard late decisions after cancellation. Tool coverage beyond the
fixture extension and native conversation rendering remain unverified.
