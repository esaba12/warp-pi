#!/usr/bin/env bash
# Read-only environment inventory; does not install tools or inspect credentials.
set -u
cd "$(dirname "$0")/../.."
printf 'Revision: '
git rev-parse HEAD
printf '\nArchitecture: '
uname -m
printf '\nDisk space:\n'
df -h .
printf '\nDevelopment tools:\n'
for tool in cargo rustc rustup git-lfs node npm brew protoc cargo-bundle codex claude pi pi-acp; do
  if command -v "$tool" >/dev/null 2>&1; then
    printf '%s: %s\n' "$tool" "$(command -v "$tool")"
  else
    printf '%s: MISSING\n' "$tool"
  fi
done
printf '\nPinned Rust toolchain:\n'
cat rust-toolchain.toml
if command -v xcodebuild >/dev/null 2>&1; then
  printf '\nXcode:\n'
  xcodebuild -version
fi
if command -v xcrun >/dev/null 2>&1; then
  printf '\nMetal execution check:\n'
  xcrun metal --version || true
fi
printf '\nLFS pointers remaining in classifier assets:\n'
if command -v rg >/dev/null 2>&1; then
  rg -l '^version https://git-lfs.github.com/spec/v1$' crates/input_classifier/models || true
fi
