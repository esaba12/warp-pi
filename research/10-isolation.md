# R10 — Agent workspaces and concurrent edits

Status: source inspection and design proposal; no worktrees created or merge experiments run.
Date: 2026-12-06. Baseline: upstream `46ce2b203bfefa4fb11b05abffcca2dc1d22f07f`.

## Plain-language summary

Sharing context does not require sharing the same writable files. Two agents can read
the same project briefing while editing separate Git worktrees. Their changes can then
be reviewed together instead of letting them overwrite each other during execution.

Warp already has a way to start sessions in worktrees. The inspected child-agent path
does not establish automatic worktree isolation, cleanup, or result merging. Those need
an explicit lifecycle if the dashboard will support several agents writing at once.

## Existing source foundations

| Source | Observed behavior |
| --- | --- |
| `app/src/tab_configs/session_config.rs:66–73` | Session selection includes directory and worktree options |
| `app/src/tab_configs/session_config.rs:109–148` | Builds `git worktree add`, then `cd`, then the selected CLI-agent command |
| `app/src/tab_configs/tab_config.rs:43–54` | Generated worktree locations use app data directory, repository basename, and worktree name |
| `app/src/tab_configs/tab_config.rs:420–475` | Worktree configs support a chosen base branch and generated/manual branch naming |
| `app/src/tab_configs/session_config_tests.rs:106–129` | Source test asserts worktree commands precede CLI-agent launch |
| `app/src/pane_group/child_agent/mod.rs:100–151` | Child creation inserts a hidden terminal pane and inherits settings |
| `app/src/pane_group/pane/local_harness_launch.rs:157–297` | Prepares child command/env/task registration; this inspected function does not create a worktree |

These are source observations, not an assertion that every agent launch bypasses
isolation. A complete call-path audit is still needed before concluding all launch modes
behave alike. Existing tests were not run in this follow-up.

## Important integration constraints

The inspected local Claude child launcher uses `--dangerously-skip-permissions`
(`app/src/pane_group/pane/local_harness_launch.rs:118–125`), with a comment explaining
that an off-screen pane cannot service approval prompts. The dashboard must not blindly
inherit this policy. Visible approvals, consistent limits, and cancellation are requirements
to resolve when adapting that launch path. A worktree is file separation, not a process
sandbox or a permission boundary.

The generic session config generates shell commands. Before reusing it as an automatic
agent allocator, verify quoting, branch-name validation, command failure propagation,
and paths containing unusual characters. Verify that a failed worktree creation cannot
fall through to launching an agent in the parent's directory.

Generated paths currently derive from repository basename. Two unrelated repositories
with the same basename need collision testing; a project identity plus run ID may be a
better allocator key for the dashboard.

## Proposed execution modes

| Mode | Intended use | Necessary contract |
| --- | --- | --- |
| Shared checkout, read-only | Search/review/research across panes | Enforce read-only tools, not merely a prompt requesting restraint |
| Shared checkout, single writer | Lead agent editing while others inspect | Explicit write ownership; other agents see file changes as changing evidence |
| Isolated worktree | Multiple editing agents | Record base commit, unique branch/path, parent task, and result provenance |
| Non-Git directory | Personal files or uninitialized projects | Initially single-writer/read-only; decide whether isolated copies are supported later |

These modes are proposals. Subscription-backed harnesses must demonstrate how they
enforce the selected permissions and working directory; matching a UI label is insufficient.

## Worktree lifecycle to specify

1. Resolve the project identity and explicit base revision.
2. Decide how dirty parent changes are handled: refuse ambiguous inheritance, make an
   explicit snapshot, or include a selected patch. Never silently claim the child has them.
3. Allocate a unique worktree and record ownership before launch.
4. Prepare dependencies/config intentionally. Do not automatically copy secrets, ignored
   data, or machine-specific files merely because they exist in the parent directory.
5. Launch with verified cwd and the shared project context revision; map evidence paths
   to the child's actual checkout so file citations remain meaningful.
6. Capture the resulting diff/commits and test evidence. Integrate through a reviewable
   operation; detect overlap with user or sibling changes.
7. Preserve unresolved/conflicting work after cancellation or failure. Cleanup must check
   for uncommitted work and active processes before deleting any owned resource.

Shared ports, databases, caches, and external services remain shared even when files
are isolated. Record these limits and test only the resource isolation the product claims.

## Next bounded experiments

- Two editing children change the same fixture file: preserve both results and surface
  the conflict without overwriting either branch or the user's checkout.
- Dirty parent: verify which changes a child receives and show the base/snapshot in UI.
- Failed worktree creation: confirm the harness never launches in an unintended directory.
- Cancel a child with uncommitted work: keep its work inspectable and stop its processes.
- Two repositories with the same basename: prove allocator paths do not collide.
- Repo/path/branch names with spaces and shell metacharacters: verify safe argument handling.
- Shared local service/dependency behavior: identify collisions separately from Git isolation.
- Claude/Codex subscription session launch in a worktree: verify cwd, permissions, resume,
  and context handoff independently for each harness.

Recommendation: prove shared-context read-only delegation first, then add a single
well-defined isolated-edit mode. Do not claim automatic merge or complete sandboxing
based solely on existing worktree creation UI.
