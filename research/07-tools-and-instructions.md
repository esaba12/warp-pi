# R07 — Instructions, tools, and permission ownership

Status: bounded source investigation; cross-harness behavior not yet demonstrated.
Date: 2026-12-06. Upstream code revision: `46ce2b203bfefa4fb11b05abffcca2dc1d22f07f`.
Related findings: [runtime](03-warp-runtime.md), [providers](05-providers.md).

## Plain-language summary

The dashboard can give every agent the same project brief and instruction files, but
different agent products do not automatically interpret or enforce them identically.
We need to show which instructions reached each pane and distinguish guidance from
actual permission enforcement.

Warp already has a useful native permission engine. Its existing ACP adapter is built
for unattended work and deliberately auto-approves many requests that a normal Warp
session would ask the user about. An interactive dashboard must change that behavior.
It also needs to preserve Claude Code/Codex logins without overwriting their personal
settings. Neither shared `AGENTS.md` nor an ACP connection is a sandbox by itself.

## What native instruction discovery actually does

| Behavior | Source evidence |
| --- | --- |
| Recognizes project `WARP.md` and `AGENTS.md` | `crates/ai/src/project_context/model.rs:155` |
| At the same directory, `WARP.md` shadows `AGENTS.md` | `model.rs:63` |
| Includes rules whose parent directory contains the queried path | `model.rs:131` |
| Reports other indexed rule paths as available for later application | `model.rs:141` |
| Walks upward to the first indexed project root | `model.rs:550` |
| Prepends global rules, then project rules | `model.rs:579` |
| Global source currently includes `~/.agents/AGENTS.md` | `crates/ai/src/project_context/global_rules.rs:17` |
| Watches global source changes | `global_rules.rs:85`, `:280` |
| Packs applicable rules from the current working directory into agent context | `app/src/ai/blocklist/context_model.rs:369`, `:405` |

The source documents precedence as `global > project WARP.md > project AGENTS.md`.
The concrete mechanism observed is global-first assembly plus same-directory file
shadowing. That does not prove a model will resolve contradictory prose consistently.
It also does not prove all ancestor files outside an indexed project root are loaded,
or establish cross-harness equivalence for nested rules. Those need fixtures.

No `CLAUDE.md` equivalence is established by this native discovery path. The official
Claude Code and Codex harnesses have their own discovery rules, which must be verified
against their current documentation and actual launches. Do not rewrite or erase
existing harness instruction files to force superficial consistency.

## Current tool and approval boundaries

Native `BlocklistAIPermissions` distinguishes command, read, and write permissions,
including always-ask, explicit denylist, protected-file, and run-to-completion outcomes
(`app/src/ai/blocklist/permissions.rs:32`, `:67`, `:100`).

The native executor queues and starts actions through the action model
(`app/src/ai/blocklist/action_model.rs:491`, `:831`). File writes use
`can_write_files` (`permissions.rs:797`), commands use `can_autoexecute_command`
(`:938`), and MCP calls have a separate server/tool policy lookup (`:824`). These
are reusable policy concepts, not proof of an OS-level restriction on child processes.

External harnesses own their own tool execution; Warp does not run their tools again
(`app/src/ai/agent/conversation_driver.rs:33`,
`app/src/ai/blocklist/controller.rs:4091`). Consequently a central dashboard policy can
only govern tool requests that the adapter actually exposes or a runtime sandbox
actually restricts. Unreported subprocess activity is not controlled by a UI toggle.

The [pane approval experiment](experiments/2026-12-06-pi-pane-approval.md) exercised a real Pi write with a temporary
extension that requested confirmation. The extension prompt arrived with tool kind `other`.
The native attended path needs to preserve that question for the owning conversation.

### Concrete ACP gaps for an attended dashboard

- Policy explicitly allows actions native execution would ask about, except explicit
  command denylists and protected-file writes (`harness/acp/policy.rs:1`, `:78`).
- No bound native conversation currently results in allow (`policy.rs:86`).
- Tool kinds that cannot be mapped to a command/write request return no policy request
  (`policy.rs:35`); the caller treats that as allow (`harness/acp/mod.rs:1632`).
- Permission responses prefer `AllowAlways` over `AllowOnce` (`acp/mod.rs:1637`).
- ACP file reads call `std::fs::read_to_string` without the native read-permission
  evaluator in that function (`acp/mod.rs:1686`). Writes call the ACP policy evaluator
  before writing (`:1707`). Other execution paths still need inspection.

Paths prefixed `harness/` above are under `app/src/ai/agent_sdk/driver/`.
These are source findings about the current adapter, not claims that a provider CLI
always routes its tools through those methods. Adapter coverage must be measured.

## Setup mutations and isolation requirements

| Harness | Existing setup behavior | Dashboard implication |
| --- | --- | --- |
| Pi | Creates a private temporary agent/session directory; writes auth/config and system instruction slot | Useful isolation pattern, but durable sessions need an explicit managed home |
| Pi | Uses `AGENTS.md` instead of `APPEND_SYSTEM.md` when project Pi system files exist | Instruction injection depends on project configuration; test both cases |
| Codex | Resolves configured/default home, may write an AGENTS override and seed API auth | Do not overwrite personal instructions or change subscription billing implicitly |
| Claude Code | Updates trust/onboarding, API key approvals, and a dangerous-mode prompt preference | Worker defaults cannot be applied unchanged to interactive personal sessions |
| Shared skills | Publishes symlinks into harness-discovered skill roots and may update Git excludes | Inventory changes; preserve foreign files and make lifecycle cleanup explicit |

Evidence: `harness/pi.rs:34`, `:278`; `harness/codex.rs:577`, `:659`, `:670`;
`harness/claude_code.rs:722`, `:810`, `:839`;
`harness/skill_dirs_publish.rs:1`, `:271`, `:406`.

Claude setup also has a helper that defaults previously unset ACP sessions to manual
permission mode (`harness/claude_code.rs:849`). That is useful, but is not enough if the
receiving ACP client automatically answers those permission requests with allow.

## Proposed shared contract

Treat this as a design recommendation pending adapter experiments:

1. **Workspace instruction manifest:** paths, content hashes, scope, source format,
   effective ordering, exclusions, and a revision. Each pane records the revision it
   received. Show additions/changes instead of silently claiming all panes are current.
2. **Harness-specific projection:** supply the shared project brief through documented
   instruction mechanisms, preserve native harness instructions, and report conflicts
   or duplicate injection. A handoff includes task/evidence references, not hidden reasoning.
3. **One policy decision service:** normalize requests into run ID, tool ID, operation,
   target paths/command, cwd, and proposed scope; return allow-once, ask, or deny with
   reasons. Map that result into each adapter's protocol.
4. **Explicit enforcement coverage:** each harness declares which actions are mediated,
   which depend on its own policy, and which require sandbox enforcement. Do not label
   an agent read-only unless all applicable mutation paths are constrained.
5. **Bounded approvals:** user approval binds to a specific run/action and the scope
   shown. Closing a pane, switching model, or restarting cannot silently broaden it.
6. **Child inheritance:** children inherit the parent's policy ceiling and selected
   instruction/context revision. A child model cannot grant itself broader rights.

This permits one user-facing policy authority with different execution adapters. It
does not mean we can implement one identical tool executor inside every official CLI.
Subscription authentication remains in the supported official harness path.

## Concrete tests before implementation is accepted

| Test | Fixture/action | Required observation |
| --- | --- | --- |
| Instruction scope | Global, root, nested, and sibling instructions | Exact manifest for each cwd/file target, including exclusions |
| Shadowing/conflict | Same-directory WARP/AGENTS plus harness-native files | Visible, documented behavior; no claimed equivalence without evidence |
| Instruction refresh | Edit instructions while two panes are active | Explicit revision delivery at defined turn boundary |
| Worktree mapping | Child starts in isolated worktree | Correct repository-relative instructions without stale parent paths |
| Ask/deny parity | Harmless fixture command and write configured to ask or deny | Every supported harness pauses/refuses consistently |
| Unknown tool | Unclassified adapter request and missing conversation binding | Visible pending/error state; no accidental blanket approval |
| Read/MCP coverage | Restricted fixture read and MCP mutation | Trace every execution route; record unsupported enforcement |
| Approval lifecycle | Cancel/restart/model switch while approval is pending | No duplicate execution or inherited allow-always grant |
| Config preservation | Start/stop two agents with test CLI homes | Personal config untouched; isolated changes accounted for |
| Process boundary | Tool launches a child process and is canceled | Measured cleanup behavior; remaining processes explicitly reported |

Use disposable directories and synthetic credentials/configuration; do not inspect
or mutate the user's live auth files to test preservation. Source inspection performed
here did not run these tests, alter settings, or demonstrate sandbox coverage.
