# R02 — Build baseline

Status: environment audit complete; compilation and launch blocked by missing tools.
Date: 2026-12-06. Source baseline: `46ce2b203bfefa4fb11b05abffcca2dc1d22f07f`;
research started at fork revision `49957e085de0a56695a85459760a9e3a28671383`.

## In plain language

We have the actual Warp source and a usable Xcode installation. This machine does not
yet have the Rust compiler/tool manager or Git LFS needed to build it. Free disk space
is also low. We can continue architecture research now, but we have not proved that a
desktop build runs. Installing the full upstream bootstrap would change much more of
the machine than just these missing prerequisites.

## Observed environment

| Check | Result |
| --- | --- |
| Architecture | Apple silicon (`arm64`) |
| Xcode | 26.3, build 17C529 |
| Active developer directory | `/Applications/Xcode.app/Contents/Developer` |
| Cargo / Rust / rustup on PATH | Missing |
| Standard user Rust installation directories | Not found in checked locations |
| Git LFS | Missing; `git lfs version` fails |
| Homebrew, Node, npm | Available on PATH |
| Free disk | About 13 GiB at audit time, volume 97% full |
| Checkout size | About 441 MiB |
| Pinned compiler | Rust 1.100.1 (`rust-toolchain.toml`) |
| Classifier LFS assets | Three ONNX files remain pointer files |

These observations are a preflight, not a compilation result. `cargo --version` failed
because the command does not exist. No Rust compilation, GUI launch, SDK download,
global package installation, login, or installed-Warp data migration was performed.

Reproduce the read-only inventory with:

```sh
bash research/scripts/preflight.sh
```

## Source findings

- `script/bootstrap:150–167` checks Git LFS, configures it locally, and pulls assets.
- `script/macos/bootstrap:12–104` can change active Xcode, run first-launch setup,
  install/update Homebrew packages, install Cargo tools, PowerShell modules, Docker,
  and gcloud, and invoke cloud login. It is not a minimal build-only setup.
- `script/macos/install_build_deps:5` downloads the Metal toolchain.
- `script/install_cargo_bundle` pins cargo-bundle 0.11.0 and may compile it if a
  prebuilt package is unavailable.
- `script/run:26–35` attempts internal channel configuration but falls back to
  `warp-oss` / the OSS channel when that tool is unavailable.
- `script/install_channel_config` references an internal configuration repository;
  the run script explicitly tolerates its installation failing. This is not evidence
  that all other dependencies are accessible.
- `Cargo.toml` and `Cargo.lock` contain Git-pinned dependencies. A representative
  dependency, `warpdotdev/warp-proto-apis`, was confirmed public through GitHub's API;
  the complete dependency revision/access audit is still outstanding.
- `app/Cargo.toml:1056–1063` defines `WarpOss` with bundle ID `dev.warp.WarpOss`.
- `crates/warp_core/src/channel/state.rs:136–166` supports `WARP_DATA_PROFILE` in
  debug builds only; paths and data domains include the profile suffix.
- `crates/warp_core/src/paths.rs` separates OSS paths from the stable app's paths.
  This supports a development isolation strategy; keychain/updater/shared resources
  still need a complete audit before claiming full isolation.

## Proposed minimal path to a baseline

1. Provision sufficient build storage. No precise capacity requirement has been
   measured; 13 GiB is a risk, not a proven minimum failure threshold. Do not remove
   unrelated user data to make room. A larger build volume or another Mac is an option.
2. Install the pinned Rust toolchain and required Cargo tools, preferably with
   project-scoped caches where practical. Verify the pinned compiler is available.
3. Install Git LFS, run `git lfs install --local` and `git lfs pull`, and verify assets.
4. Verify Metal tools and other actual build dependencies before downloading the
   broader release/test toolchain. Audit all Git dependency revisions for access.
5. Build an OSS debug bundle without launching it. Skip common-skill installation.
   Candidate command after prerequisites: `WARP_SKIP_COMMON_SKILLS_INSTALL=1
   WARP_DATA_PROFILE=warp-pi-research ./script/run --dont-open` (one shell line).
   This is a source-derived recipe, not a command already verified on this machine.
6. Audit the bundle's identifiers, paths, auth storage, and updater behavior, then
   launch the debug binary with the same profile. Verify terminal input, splits,
   agent panels, shutdown, and restoration.
7. Record timings, peak disk use, and exact commands so the next setup is reproducible.

The current tool environment cannot write normal system/Homebrew installation paths
without additional permission. No automatic approval rejection occurred; we have not
attempted a broad installation. Source research and small workspace-local experiments
can proceed independently of this setup blocker.

## Still unknown

Actual compile time/storage, all dependency access, Metal availability, full app-data
isolation, first launch behavior, and GUI correctness. R02 remains blocked for execution
until prerequisites are provisioned; it is not checked off as complete.
