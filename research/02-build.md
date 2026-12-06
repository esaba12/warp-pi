# R02 — Build baseline

Status: macOS OSS build, terminal input, pane split, and clean restart passed.
Date: 2026-12-06. Source baseline: `46ce2b203bfefa4fb11b05abffcca2dc1d22f07f`;
research started at fork revision `49957e085de0a56695a85459760a9e3a28671383`.

## In plain language

The pinned Rust toolchain, Git LFS assets, Metal Toolchain, and bundler are installed.
The unchanged OSS app built in about 2m35s and opened its first-run window. Terminal
input worked in both panes, and a clean restart restored a command block in each. The build used about 10 GiB in `target`
and left 21 GiB free, so repeated clean builds need storage monitoring.

## Observed environment

| Check | Result |
| --- | --- |
| Architecture | Apple silicon (`arm64`) |
| Xcode | 26.3, build 17C529 |
| Active developer directory | `/Applications/Xcode.app/Contents/Developer` |
| Cargo / Rust / rustup | Rust 1.100.1 installed under user Rust directories |
| Git LFS | 3.8.1 installed; local hooks configured; all seven LFS assets fetched and verified |
| Homebrew, Node, npm | Available; Node 22.19.0 pinned in ignored `.note/runtime-probe` |
| cargo-bundle | 0.11.0 installed |
| Free disk | 35 GiB before build and 21 GiB afterward |
| Metal execution | Metal Toolchain 17C7003j installed; `xcrun metal --version` succeeds |
| Checkout size | About 441 MiB |
| Pinned compiler | Rust 1.100.1 (`rust-toolchain.toml`) |
| Classifier LFS assets | Three ONNX files hydrated; `git lfs fsck` passes |

Build and launch evidence is recorded in the [runtime preflight report](experiments/2026-12-06-runtime-preflight.md).
No installed-Warp data migration or account login was performed.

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

## Build and launch procedure that passed

1. Install pinned Rust 1.100.1 and cargo-bundle 0.11.0.
2. Install Git LFS, initialize it for this checkout, fetch all seven objects, and run `git lfs fsck`.
3. Install Metal Toolchain 17C7003j and verify with `xcrun metal --version`.
4. Build the OSS debug bundle with `WARP_BIN_NAME=warp-oss`, `WARP_CHANNEL=oss`, `FEATURES=gui`,
   `WARP_DATA_PROFILE=warp-pi-research`, and `CARGO_INCREMENTAL=0`, using `./script/macos/run --dont-open`.
5. Verify bundle identifier `dev.warp.WarpOss` and signature, then launch `Contents/MacOS/warp-oss`
   with the same data profile.
6. The window rendered onboarding and the startup log confirmed terminal-server, GPU, database,
   and workspace initialization.
7. On the account slide, press Command-Return and then Return to skip. In the terminal,
   run a shell marker command, split right with Command-D, then run a second marker.
   Verify both files. Quit with Command-Q and relaunch with the same data profile.
   The log recorded two restored terminal models, one saved block each, and two new shells.

## Still unknown

Peak clean-build storage, crash recovery, and full profile isolation remain unverified.

## Latest execution evidence

The [2026-12-06 follow-up](experiments/2026-12-06-runtime-preflight.md) records successful
tool installation, app build, signature verification, onboarding launch, and runtime probes.
Pi ACP initializes; session creation stops at its provider-auth requirement when no provider is configured.
