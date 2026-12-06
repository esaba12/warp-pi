# Working decision — First dashboard and shared context

Status: adopted as reversible implementation defaults, 2026-12-06; behavior unimplemented.
The user authorized proceeding after the recommendations and requested current documentation.
These are engineering defaults under that direction, not individually confirmed preferences.

## First milestone

Target macOS and two concurrently running, manually created agents. Reuse native panes and
conversation rendering. Each pane shows runtime, model, selected billing source, task,
status, working directory, and applied context revision. Both agents are separately
inspectable and cancellable. Hiding a pane preserves its registry entry and session.

The first demonstration uses read-only fixture tasks. Concurrent editing is deferred until
workspace isolation is tested. Supported switching/handoff and recovery follow the initial
two-pane demonstration; read-only delegated children follow that. These are delivery stages,
not removals from the product requirements. Texting and optional voice remain later work.

## Context defaults

- A new task inherits project instructions and selected workspace materials, with its own
  conversation. It does not inherit sibling transcripts automatically.
- “Continue from this point” explicitly references a source session and cutoff event.
  Prior tool results become evidence, not executable tool requests.
- Each turn pins an immutable context revision. Instruction changes are captured and applied
  before the next turn, with a visible revision event; an active turn keeps its original input.
- Agents may propose findings. The user accepts findings into shared context in the first
  milestone. Acceptance creates a new revision, applied at the next turn boundary.
- Preserve source paths, hashes, authorship, and supersession. Show newer context and what
  changed. Do not silently rewrite stored conversation history.
- Do not change native instruction precedence as part of this milestone. Record the actual
  resolved rules and runtime-specific discovery differences; cross-runtime equivalence needs
  fixtures before it can be promised.

## Switching and execution

A same-runtime model switch happens only after a turn settles and the runtime confirms the
selection. Keep the prior selection on failure. A cross-runtime handoff creates a destination
session with an inspectable task/context/evidence bundle and a link back to its source.
Neither promises transferable hidden reasoning or identical built-in tools.

Approvals belong to an identifiable agent, session, and request. Unsupported attended
approval behavior blocks enabling an adapter. The workspace must preserve explicit denials
and must not inherit unattended auto-approval defaults. Closing a pane and stopping an agent
are separate actions. Billing route changes require an explicit user selection.

## Acceptance and revisit criteria

The first native demonstration passes when two real agents receive the same intended context
revision, produce separate streams, and can be canceled independently. Both remain accessible
after hiding/reopening their panes. A context update cannot alter an in-flight input.

Recovery, handoff, and delegation each retain their own acceptance gates in
[R13](../13-validation.md). Revisit the two-agent limit after measuring resource use; revisit
context defaults after testing nested rules, conflicting findings, and smaller-context models.
Runtime/session ownership remains provisional until [G1](001-runtime.md) closes.
