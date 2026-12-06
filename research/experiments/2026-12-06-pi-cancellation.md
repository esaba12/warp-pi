# Pi ACP cancellation with two active sessions

On 2026-12-06, three consecutive runs passed on macOS arm64 with Node 22.19.0,
Pi 1.8.0, and pi-acp 0.0.35. Each agent had its own adapter process, Pi configuration,
session directory, and ACP session ID.

After the package setup in [E00](2026-12-06-runtime-preflight.md), run this from the repository root.

```sh
.note/runtime-probe/node_modules/node/bin/node research/scripts/pi-acp-isolation.cjs
```

The probe starts a loopback HTTP server on an ephemeral port. It holds two synthetic
model responses open until both agents forward their own opening text over ACP. Then it
sends `session/cancel` to Alpha. Only after Alpha returns `cancelled` does the server
release Beta’s final text. Beta returns `end_turn`. The probe checks the session ID on
every update, checks that neither stream contains the other agent’s marker, and requires
both adapter processes to exit successfully on EOF.

The first run passed the protocol assertions but hit a temporary-directory cleanup race.
The probe now disables Node’s compile cache in the child environment and retries directory
removal. All three subsequent runs exited successfully, including cleanup.

Use one pi-acp process per concurrently active agent in the Warp experiment. This result
covers cancellation after streaming has begun with synthetic replies. The next test must
send cancellation from a Warp pane, verify the sibling pane continues rendering, and
exercise an attended tool approval. Live inference, billing, and recovery remain open.
