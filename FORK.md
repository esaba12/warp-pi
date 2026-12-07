# Warp Pi

Working name for a Warp fork that keeps the native terminal experience and adds a
consistent agent environment across models and providers.

The product direction is **Warp for agents**: a native workspace where agents are
visible as panes, with shared project context and independently selected models.

## Product direction

- Switch providers and models within a conversation while retaining working context.
- Share project instructions (`AGENTS.md`), tools, permissions, and session history.
- Let an agent delegate to subagents with independently selected providers and models.
- Keep sessions on disk and resume them after restarting the application.
- Make the agent/model dashboard a core surface: add, split, focus, hide, and reopen panes.
- Make manual agents and agent-spawned children visible in the same workspace.
- Research supported Claude Code and Codex subscription usage alongside API billing.
- Make visual artifacts usable in agent panes and CLI sessions, with browser previews
  and text fallbacks when inline rendering is unavailable.
- Later: a textable agent experience like Photon, reusing workspace tasks, project context,
  and dashboard activity. Messaging infrastructure is undecided; voice is an optional later extension.

The intended experience is one consistent agent workspace with interchangeable models.
The initial preference was one runtime. Subscription support now requires evaluating
official agent integrations too; runtime uniformity must not be promised at the cost
of unsupported authentication. Context sharing across different runtimes may require
an explicit handoff, while model changes within one runtime may preserve its session.

## Repository

- Push completed work to `origin/master` in [esaba12/warp-pi-desktop](https://github.com/esaba12/warp-pi-desktop).
- Use `fork` for upstream pull requests from [esaba12/warp-pi](https://github.com/esaba12/warp-pi).
- Track Warp through `upstream` at [warpdotdev/warp](https://github.com/warpdotdev/warp).
- Local folder: `/Users/ethansaba/code/warp-pi`
- Initial upstream revision: `46ce2b203bfefa4fb11b05abffcca2dc1d22f07f`.

Upstream README content, engineering instructions, and license files are retained. See
[RESEARCH.md](RESEARCH.md) for initial findings and decisions still to make, and
[RESEARCH_PLAN.md](RESEARCH_PLAN.md) for the sequenced research work and exit criteria.
Start with [the plain-language research summary](research/README.md) for current findings.

## First milestone

Build the unmodified desktop app, then demonstrate a dashboard with two agent panes
using the same project context. Show a model handoff and a visible delegated child.
Verify provider/auth routing and restart/resume. Investigate subscription-backed
Claude Code/Codex integration as part of runtime selection, not after it.

## Setup status

The unchanged macOS OSS bundle built with the pinned compiler, Metal toolchain, and all
seven verified LFS objects. Two terminal panes ran separate commands and restored a
command block each after a clean restart. Codex and Claude initialized independently of
Warp. Pi ACP created a session with a local fixture model. The attended Pi fixture now supports typed input, compact handoff and
session restoration. Live provider routing remains open. [Desktop and headless results](research/HANDOFF.md)
 See the [execution report](research/experiments/2026-12-06-runtime-preflight.md)
and [workspace defaults](research/decisions/002-workspace-contract.md).
