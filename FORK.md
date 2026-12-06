# Warp Pi

Working name for a Warp fork that keeps the native terminal experience and adds a
consistent agent environment across models and providers.

## Product direction

- Switch providers and models within a conversation while retaining working context.
- Share project instructions (`AGENTS.md`), tools, permissions, and session history.
- Let an agent delegate to subagents with independently selected providers and models.
- Keep sessions on disk and resume them after restarting the application.

The intended experience is one agent runtime with interchangeable models. Selecting
between unrelated CLI agent products is not the primary goal.

## Repository

- Fork: https://github.com/esaba12/warp-pi
- Upstream: https://github.com/warpdotdev/warp
- Local folder: `/Users/ethansaba/code/warp-pi`
- `origin` points to the fork; `upstream` points to Warp.
- Initial upstream revision: `46ce2b203bfefa4fb11b05abffcca2dc1d22f07f`.

Upstream README, engineering instructions, and license files are retained. See
[RESEARCH.md](RESEARCH.md) for initial findings and decisions still to make, and
[RESEARCH_PLAN.md](RESEARCH_PLAN.md) for the sequenced research work and exit criteria.

## First milestone

Build the unmodified desktop app, then demonstrate a single conversation in which
model A investigates a task and model B continues with the same instructions and
tool evidence. Verify restart/resume before adding subagent orchestration.

## Setup status

The GitHub fork and local shallow checkout are created. No runtime changes have
been made and no app build has been attempted. Git LFS is not installed on this
machine; LFS-managed assets remain pointers. Install Git LFS and retrieve those
assets before claiming a complete build environment. Local checkout skipped LFS
smudging for that checkout command only; no global Git settings were changed.
