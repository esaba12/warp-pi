# R16 — Visual outputs that work from a terminal

Status: user-reported failure recorded; implementation and reproduction pending.
Date: 2026-12-06.

## Problem in plain language

The dashboard concept was delivered through a chat-specific inline visualization marker.
The user saw “visualization unavailable” while using a CLI through Warp. The exact failure
has not been reproduced: the renderer, local-file access, or client integration could be
responsible. Regardless of cause, the user was left without a usable visual.

The fork should make agent-created diagrams, charts, mockups, and interactive previews
accessible from agent panes and ordinary terminal sessions. An unsupported inline renderer
must not be the only way to see the result.

## Required experience

- Every visual has a short plain-text description that works in terminal output.
- Persist the visual as a real artifact with a title, producing agent, and session reference.
- Offer an explicit **Open preview** action in the dashboard, plus a usable path or URL
  in CLI output. Include a copyable command where terminal hyperlinks are unavailable.
- If inline rendering is unavailable, offer a browser-openable export or static image.
  Do not label a host-dependent fragment as standalone HTML without exporting it properly.
- Let users open an artifact beside an agent conversation and find it after reopening
  the session. A preview pane must not accidentally create or stop an agent.
- If the artifact is missing, expired, or inaccessible, show the text summary and explain
  recovery. Do not display a permanently broken placeholder as the only result.

## Research questions

1. Can the client reliably advertise supported output types, or do we need an explicit
   setting with a conservative text-and-link default?
2. Which Warp preview, editor, terminal hyperlink, and artifact primitives can we reuse?
3. What artifact event can all runtime adapters produce: title, MIME type, location,
   text summary, producer/session ID, revision, and optional static fallback?
4. How do references survive restart, working-directory changes, worktree removal, and
   artifacts created by child agents? Where should durable copies live?
5. Which previews can be exported to ordinary HTML without host-only APIs or network
   dependencies? When should we generate a static fallback instead?
6. How does a local desktop open a remote/SSH/container artifact? A path on the agent's
   machine is not automatically a path on the user's machine.
7. What isolation is needed for generated HTML/JavaScript? Opening a preview must not
   implicitly grant access to terminal credentials, shell execution, or arbitrary files.
8. How should renderer errors, unavailable browsers, and offline operation be handled?

## Proposed delivery contract

| Surface | Delivery |
| --- | --- |
| Native agent pane | Artifact entry, text summary, explicit preview action |
| Terminal/CLI | Text summary, artifact path/link, copyable open instruction |
| Browser preview | Exported self-contained document or clearly managed preview server |
| Unsupported/failed renderer | Text summary and a static/exported alternative |
| Remote workspace | Explicit transfer or reachable preview URL, not a misleading local path |

Prefer a file export when it works; do not start an exposed web server just to display a
diagram. If a local server is required, research loopback binding, lifecycle, and access
before implementing it. The same artifact should remain discoverable from its producing
agent and the workspace's artifact list.

## Later text-agent delivery

For the later [textable agent](17-messaging-and-phone.md), provide a short text summary
and an explicitly reachable preview link when appropriate. A local filesystem path or
loopback-only URL cannot be treated as accessible from the user's phone. This extends
the same artifact contract; it does not select Photon or any messaging infrastructure.

## Acceptance experiments

1. Produce the same dashboard concept in native GUI and plain CLI; both offer a usable
   visual and text summary, without proprietary inline-renderer support in the CLI.
2. Export an interactive concept; verify its primary interactions in an ordinary browser.
3. Disable the renderer or delete the artifact; verify clear fallback and recovery behavior.
4. Restart the app and reopen the artifact from its producing session.
5. Create an artifact in a child worktree, remove the worktree, and retain the saved result.
6. Produce an artifact over SSH; verify the user can actually reach the offered preview.
7. Test paths with spaces, narrow terminal widths, and clients without clickable links.
8. Verify preview code cannot invoke privileged agent/shell operations without a separate,
   explicit product permission boundary.

Done when those supported delivery paths are demonstrated and renderer failure does not
strand the user. This report adds the requirement; it does not fix the current CLI renderer.
