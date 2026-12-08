# Warp Pi

An experimental fork of the open-source [Warp](https://github.com/warpdotdev/warp) terminal
that runs coding agents as native conversations. Each agent gets its own session, write
approvals and history. A one-click **handoff** moves a conversation to a fresh session at
any point, including mid-stream or while waiting on an approval.

**Status:** research prototype on macOS. The agent pane is an opt-in debug fixture. Agents
run on [Pi](https://github.com/earendil-works/pi) through the Agent Client Protocol (pi-acp).
Every check below uses a local fixture or a loopback provider; live provider billing has not
been tested yet.

## What works (verified through December 7, 2026)

| Area | Result |
| --- | --- |
| Parallel agents | Two Pi agents streamed replies at the same time. Cancelling one left the other able to finish, in three consecutive runs. [Experiment](research/experiments/2026-12-06-pi-cancellation.md) |
| Write approvals | In the native macOS app, two conversations held write requests independently. **Allow once**, **Deny**, **Cancel turn** and a stale click all behaved correctly. [Acceptance run](research/experiments/2026-12-06-native-pi-approval.md) |
| Shared project context | Sibling agents read the same project instructions, pinned to a revision, without seeing each other's transcripts. [Context check](research/experiments/2026-12-06-pi-project-context.md) |
| Native composer | Click **New Pi task** in each pane, type a task and press Enter. After handing off Beta mid-turn, typing `continue` reached its new session. **Open source** reopened the original Beta conversation, and Alpha accepted its own follow-up. [Desktop observations](research/HANDOFF.md#desktop-composer-acceptance--december-7) |
| Compact handoff | Works from idle, streaming, waiting-on-approval and interrupted turns, with no extra model call. On a long fixture the first handoff cut the provider messages from 63,277 bytes to 3,703, keeping the goal, earlier evidence, current instructions and any unknown write outcome. [Results](research/experiments/2026-12-06-pi-project-context.md#compact-handoff) |
| Recovery | An exited idle adapter reconnects to its saved conversation. A write interrupted mid-turn is recorded as an unknown outcome, never reported as done or failed. |

With session restoration enabled in the same profile, the macOS app reopened both panes
with their original Warp conversation and Pi session IDs. Relaunch sent zero provider
requests. Submitting follow-ups after relaunch, reopening the source and handling an
interrupted write passed in both the headless restart check and an instrumented
macOS desktop run that submitted through the native composer. [Restart results and reproduction steps](research/HANDOFF.md#restart-recovery)

## Control an existing Pi session

The Unix debug fixture exposes `warpctrl agent list`, `read`, `send`, `status`, and
`stop` through Warp’s Scripting setting. Start the conversation with **New Pi task**
in the desktop app. Then use its conversation ID to send a follow-up, and use the
returned turn ID to check its status or stop it. The authenticated CLI flow was
verified on macOS without screen control.
[Setup, commands, and results](research/14-build-plan.md#first-agent-facing-workflow)

The next milestone is `warpctrl agent start`. It will let a client create a Pi
conversation in an explicit working directory, track the first turn, and reopen the
same conversation after restarting Warp.
[Acceptance criteria](research/14-build-plan.md#next-milestone-agent-start)

## Run the headless checks

The check uses in-memory test windows, the real Pi adapters and a loopback provider. It
needs no clicks, keystrokes or provider login. It expects Node 22.19.0, Pi 1.8.0 and
pi-acp 0.0.35 installed in the ignored `.note/runtime-probe` folder; see
[build notes](research/02-build.md).

```sh
source ~/.cargo/env
CARGO_INCREMENTAL=0 CARGO_PROFILE_TEST_DEBUG=0 \
  .note/runtime-probe/node_modules/node/bin/node research/scripts/pi-acp-context.cjs
CARGO_INCREMENTAL=0 CARGO_PROFILE_TEST_DEBUG=0 \
  .note/runtime-probe/node_modules/node/bin/node research/scripts/pi-acp-restart.cjs
```

The composer check recorded 12 requests across two panes, including four handoffs,
same-session follow-ups and adapter recovery. The restart check recorded four requests
before exit, one follow-up per completed pane after relaunch, and one additional
turn to test cancellation by ID. The interrupted write ran once.

## Where the code is

- [`attended.rs`](app/src/ai/agent_sdk/driver/harness/acp/attended.rs): the attended agent pane, its session and approval handling
- [`attended_handoff.rs`](app/src/ai/agent_sdk/driver/harness/acp/attended_handoff.rs): builds the compact handoff prompt from bounded Warp history
- [`attended_tests.rs`](app/src/ai/agent_sdk/driver/harness/acp/attended_tests.rs): native tests
- [`research/scripts/`](research/scripts): headless provider-request checks

## Not done yet

Live provider billing, handoffs across runtimes (Claude Code, Codex), delegated subagents, and the multi-agent
dashboard. See the [build plan](research/14-build-plan.md).

## Read more

[Current handoff](research/HANDOFF.md) · [Project direction](FORK.md) ·
[Research summary](research/README.md) · [Research plan](RESEARCH_PLAN.md) ·
[Runtime decision](research/decisions/001-runtime.md) · [Workspace decisions](research/decisions/002-workspace-contract.md)

---

## Upstream Warp README

Everything below is Warp's own README, unchanged. Warp's UI framework is MIT-licensed and
the rest is AGPL v3; this fork keeps both licenses.

<a href="https://www.warp.dev">
    <img width="1024" alt="Warp Agentic Development Environment product preview" src="https://github.com/user-attachments/assets/9976b2da-2edd-4604-a36c-8fd53719c6d4" />
</a>
&nbsp;
<p align="center">
  <a href="https://warp.dev/factories"><img height="20" alt="Built with Warp" src="https://raw.githubusercontent.com/warpdotdev/brand-assets/main/Github/Built-With-Warp-Export@2x.png" /></a>
</p>

<p align="center">
  <a href="https://www.warp.dev">Website</a>
  ·
  <a href="https://www.warp.dev/code">Code</a>
  ·
  <a href="https://www.warp.dev/agents">Agents</a>
  ·
  <a href="https://www.warp.dev/terminal">Terminal</a>
  ·
  <a href="https://www.warp.dev/drive">Drive</a>
  ·
  <a href="https://docs.warp.dev">Docs</a>
  ·
  <a href="https://www.warp.dev/blog/how-warp-works">How Warp Works</a>
</p>

> [!NOTE]
> OpenAI is the founding sponsor of the new, open-source Warp repository, and the new agentic management workflows are powered by GPT models.

<h1></h1>

## About

[Warp](https://www.warp.dev) is an agentic development environment, born out of the terminal. Use Warp's built-in coding agent, or bring your own CLI agent (Claude Code, Codex, Gemini CLI, and others).

## Installation

You can [download Warp](https://www.warp.dev/download) and [read our docs](https://docs.warp.dev/) for platform-specific instructions.

## Warp Contributions Overview Dashboard

Explore [build.warp.dev](https://build.warp.dev) to:
- Watch thousands of [Warp Factory](https://warp.dev/factories) agents triage issues, write specs, implement changes, and review PRs
- View top contributors and in-flight features
- Track your own issues with GitHub sign-in
- Click into active agent sessions in a web-compiled Warp terminal

## Automate development with Warp Factories

This repository is driven by [Warp Factories](https://warp.dev/factories): open, flexible infrastructure for teams to build cloud software factories of their own.

Warp Factories are defined in code and easy to deploy on any model or harness, with evals, benchmarks, and self-improvement built in. [Get early access](https://warp.dev/factories) or [book a demo](https://warp.dev/get-started) for a tailored walk-through of the platform. Eligible teams can receive up to $10,000 in free factory usage.

## Licensing

Warp's UI framework (the `warpui_core` and `warpui` crates) are licensed under the [MIT license](LICENSE-MIT).

The rest of the code in this repository is licensed under the [AGPL v3](LICENSE-AGPL).

## Open Source & Contributing

Warp's client codebase is open source and lives in this repository. We welcome community contributions and have designed a lightweight workflow to help new contributors get started. For the full contribution flow, read our [CONTRIBUTING.md](CONTRIBUTING.md) guide.

> [!TIP]
> **Chat with contributors and the Warp team** in the [`#oss-contributors`](https://warpcommunity.slack.com/archives/C0B0LM8N4DB) Slack channel — a good place for ad-hoc questions, design discussion, and pairing with maintainers. New here? [Join the Warp Slack community](https://go.warp.dev/join-preview) first, then jump into `#oss-contributors`.

### Issue to PR

Before filing, [search existing issues](https://github.com/warpdotdev/warp/issues?q=is%3Aissue+is%3Aopen+sort%3Areactions-%2B1-desc) for your bug or feature request. If nothing exists, [file an issue](https://github.com/warpdotdev/warp/issues/new/choose) using our templates. Security vulnerabilities should be reported privately as described in [CONTRIBUTING.md](CONTRIBUTING.md#reporting-security-issues).

Once filed, a Warp maintainer reviews the issue and may apply a readiness label: [`ready-to-spec`](https://github.com/warpdotdev/warp/issues?q=is%3Aissue+is%3Aopen+label%3Aready-to-spec) signals the design is open for contributors to spec out, and [`ready-to-implement`](https://github.com/warpdotdev/warp/issues?q=is%3Aissue+is%3Aopen+label%3Aready-to-implement) signals the design is settled and code PRs are welcome. Anyone can pick up a labeled issue — mention **@oss-maintainers** on an issue if you'd like it considered for a readiness label.

### Building the Repo Locally

To build and run Warp from source:

```bash
./script/bootstrap   # platform-specific setup
./script/run         # build and run Warp
./script/presubmit   # fmt, clippy, and tests
```

See [AGENTS.md](AGENTS.md) for the full engineering guide, including coding style, testing, and platform-specific notes.

## Joining the Team

Interested in joining the team? See our [open roles](https://www.warp.dev/careers).

## Support and Questions

1. See our [docs](https://docs.warp.dev/) for a comprehensive guide to Warp's features.
2. Join our [Slack Community](https://go.warp.dev/join-preview) to connect with other users and get help from the Warp team — contributors hang out in [`#oss-contributors`](https://warpcommunity.slack.com/archives/C0B0LM8N4DB).
3. Try our [Preview build](https://www.warp.dev/download-preview) to test the latest experimental features.
4. Mention **@oss-maintainers** on any issue to escalate to the team — for example, if you encounter problems with the automated agents.

## Code of Conduct

We ask everyone to be respectful and empathetic. Warp follows the [Code of Conduct](CODE_OF_CONDUCT.md). To report violations, email warp-coc at warp.dev.

## Open Source Dependencies

We'd like to call out a few of the [open source dependencies](https://docs.warp.dev/help/licenses) that have helped Warp to get off the ground:

- [Tokio](https://github.com/tokio-rs/tokio)
- [NuShell](https://github.com/nushell/nushell)
- [Fig Completion Specs](https://github.com/withfig/autocomplete)
- [Warp Server Framework](https://github.com/seanmonstar/warp)
- [Alacritty](https://github.com/alacritty/alacritty)
- [Hyper HTTP library](https://github.com/hyperium/hyper)
- [FontKit](https://github.com/servo/font-kit)
- [Core-foundation](https://github.com/servo/core-foundation-rs)
- [Smol](https://github.com/smol-rs/smol)
