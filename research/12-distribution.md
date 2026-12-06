# R12 — Development packaging and maintenance audit

Status: initial source audit; distribution verification pending. Date: 2026-12-06.
Source baseline: `46ce2b203bfefa4fb11b05abffcca2dc1d22f07f`.

## In plain language

The fork can reuse Warp's existing OSS build identity for development, with an additional
debug data profile. A distributable product will still need its own identity and a reliable
way to locate or install the agent runtimes. We should not assume copying Warp's release
scripts gives us working releases or that subscription support permits rebundling anything.

## Evidence found

| Area | Source observation | Work still needed |
| --- | --- | --- |
| Native bundle | `app/Cargo.toml:1056` defines WarpOss, bundle identifier, resources and icon | Choose fork identity before distribution |
| Debug data profile | `crates/warp_core/src/channel/state.rs:136` supports `WARP_DATA_PROFILE` only with debug assertions | Audit all stores/keychain paths; release identity must not depend on debug flag |
| OSS defaults | `crates/warp_core/src/channel/state.rs:40–50` initializes OSS identity without telemetry/autoupdate configuration | Audit other network services; this does not establish a network-silent app |
| macOS runner | `script/macos/run` bundles, prepares resources, compiles icons, and signs, with ad-hoc fallback | Verify clean-machine bundle and signing expectations |
| Native licensing | Root README identifies `warpui`/`warpui_core` as MIT, remaining code as AGPL v3 | Retain notices; inventory added dependencies and distribution obligations before release |
| Pi | R04 pins inspected source at Pi 1.8.0, requiring Node >=22.19.0 | Pin compatible Pi + pi-acp + runtime and verify installation/updates |
| Official coding agents | Existing adapters launch external executables | Decide user-installed discovery versus permitted installation; preserve official auth choices |
| CI | `.github/workflows/ci.yml` references GCP auth, Trunk token, and runner-specific behavior | Design a fork-owned minimal build/test workflow before enabling release automation |

The license entries are an inventory of repository declarations, not a completed legal
review. Claude distribution/auth conditions are separately researched in R15, with official
sources. Do not modify the official Claude Code binary or extract its subscription tokens.

## Proposed development packaging

Initially discover user-installed supported executables and show their version and readiness.
Keep project state, context manifests, and run metadata in the fork's own data namespace.
Avoid silently modifying the user's Claude/Codex configuration just to make a pane work.
Use the official process's authentication surface; evaluate supported config isolation without
assuming that copying credential files is the solution.

For Pi, first pin both the engine and ACP adapter and verify their compatibility. A project-local
runtime avoids upgrading the user's global Node as a side effect of a research spike. Production
bundling is a separate decision after the adapter experiments pass.

## Maintenance approach to test

- Keep dashboard orchestration/context ownership separate from individual harness adapters.
- Prefer existing pane/conversation interfaces to changing terminal emulation or rendering.
- Preserve upstream remotes/history and record the code baseline used by research.
- Maintain a small adapter compatibility suite: startup, model discovery, approvals, stream,
  cancel, resume, and usage/auth-source reporting.
- Audit changes to inherited unattended/default permission behavior on every upstream sync.
- Keep fork release/signing workflows separate from upstream infrastructure assumptions.

## Exit criteria still open

The later [text-agent milestone](17-messaging-and-phone.md) adds a separate deployment
decision: local inbox with offline queuing versus an always-on relay/worker. No provider
is selected, and local subscription-integration findings do not automatically apply to
hosted workers. Resolve that before deploying messaging; it is not a prerequisite for
the first desktop build. Voice infrastructure is optional future scope.

Build on a clean profile, identify every writable store, test runtime discovery and missing
runtime recovery, establish signed distribution, inventory licenses/dependencies, and perform
an upstream-update rehearsal. No package was built or released in this research pass.
