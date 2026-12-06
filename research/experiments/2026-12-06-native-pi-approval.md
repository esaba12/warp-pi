# Native Pi write approvals on macOS

Warp OSS on macOS arm64 ran two Pi 1.8.0 / pi-acp 0.0.35 adapter processes concurrently.
Each pane opened a native conversation, displayed its own user query and showed the
adapter’s confirmation message above the conversation. The app held both JSON-RPC
requests open while keyboard focus moved between panes. The Node fixture supplied only
the isolated adapter environments and synthetic model endpoint.

| Action in the native conversation | Observation |
| --- | --- |
| Start Alpha and Beta | Both showed **Allow once**, **Deny**, and **Cancel turn**. Neither marker existed. |
| Click **Cancel turn** in Alpha, then click its former **Allow once** location | Alpha displayed `Cancelled`. Beta still displayed all three controls. Alpha’s marker remained absent. |
| Click **Allow once** in Beta | Beta displayed `EndTurn` and the conversation showed `beta-finished`. Its marker contained exactly the four bytes `beta`. |
| Start a fresh conversation in the denial directory and click **Deny** | Pi returned `end_turn` and the conversation showed `deny-finished`. Its marker remained absent. |

The final desktop run used revision `21e4c7d`. The ACP suite passed all 218 tests,
including a stale action after cancellation and reuse of a wire request ID. Targeted
GUI crate Clippy passed with warnings treated as errors. The trial used Warp’s
`warp-pi-research` data profile and made no live provider calls.

## Reproduce

1. Build the macOS OSS debug bundle and install the pinned probe packages following
   [the build notes](../02-build.md) and [runtime preflight](2026-12-06-runtime-preflight.md).
2. Run the fixture from the checkout and leave it running.

   ```sh
   .note/runtime-probe/node_modules/node/bin/node research/scripts/pi-acp-native.cjs
   ```

3. Copy the printed `WARP_PI_FIXTURE_ADAPTER` assignment into the shell that will
   launch the app. Export it and start the debug executable.

   ```sh
   export WARP_PI_FIXTURE_ADAPTER
   WARP_DATA_PROFILE=warp-pi-research target/debug/bundle/osx/WarpOss.app/Contents/MacOS/warp-oss
   ```

4. Use the printed `cd` commands in two local panes to enter the Alpha and Beta
   directories. Click **Run Pi write fixture** in each. Check both directories for
   `marker.txt` before acting. Repeat the actions in the table. Use **ESC for terminal**
   to change to the denial directory for the third run.
5. Check the marker files before stopping the fixture. Ctrl-C removes its temporary
   homes and closes the loopback server. Restart the fixture for a fresh set of cases.

The debug-only launcher runs one fixture turn per click. The existing ACP mapper
renders its messages, and Warp’s policy can reject a recognized operation before any
approval is offered. Pi’s extension in the isolated home asks for confirmation of
the fixture write. Provider billing, general Pi tool enforcement, multi-turn session
retention, and shared project context remain outside the observed results.
