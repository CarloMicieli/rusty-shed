#!/usr/bin/env bash

set -Eeuo pipefail

# ============================================================
# Update frontend (pnpm) and Rust (cargo) dependencies to the
# most recent published versions, including breaking changes.
#
# Usage:
#   scripts/update-dependencies.sh            # apply the updates
#   scripts/update-dependencies.sh --dry-run  # only list what would change
#
# Requirements: pnpm, cargo, cargo-edit (provides `cargo upgrade`)
#   Install cargo-edit with: cargo install cargo-edit --locked
#
# TypeScript is held back: typescript-eslint, svelte-check and the
# architecture tests do not support TypeScript 7 yet.
#
# Breaking changes are NOT fixed by this script: run the Workflow
# Protocol checks afterwards (svelte-check, lint, Vitest, clippy,
# cargo test) and fix whatever the new major versions broke.
# ============================================================

readonly SCRIPT_DIR="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)"
readonly ROOT_DIR="$(cd -- "$SCRIPT_DIR/.." && pwd)"
readonly MANIFEST_PATH="$ROOT_DIR/src-tauri/Cargo.toml"

DRY_RUN=false

die() {
    printf '\n\033[1;31m[ERROR]\033[0m %s\n' "$*" >&2
    exit 1
}

section() {
    printf '\n\033[1;36m==>\033[0m %s\n' "$*"
    printf '%s\n' "------------------------------------------------------------"
}

usage() {
    awk 'NR > 1 && /^# =+$/ { divider++; next } divider == 1 { sub(/^# ?/, ""); print } divider >= 2 { exit }' "${BASH_SOURCE[0]}"
}

for arg in "$@"; do
    case "$arg" in
        --dry-run) DRY_RUN=true ;;
        -h | --help)
            usage
            exit 0
            ;;
        *) die "Unknown argument: $arg (see --help)" ;;
    esac
done

require_command() {
    local cmd="$1"
    local hint="$2"
    if ! command -v "$cmd" >/dev/null 2>&1; then
        die "'$cmd' is required. $hint"
    fi
}

require_command pnpm "Install pnpm: https://pnpm.io/installation"
require_command cargo "Install Rust with rustup: https://rustup.rs/"
if ! cargo upgrade --version >/dev/null 2>&1; then
    die "cargo-edit is required for 'cargo upgrade'. Install it with: cargo install cargo-edit --locked"
fi

cd -- "$ROOT_DIR"

# ------------------------------------------------------------
# Frontend (package.json + pnpm-lock.yaml)
# ------------------------------------------------------------

section "Frontend dependencies (pnpm)"

if [[ "$DRY_RUN" == true ]]; then
    # pnpm outdated exits non-zero when anything is outdated; that is expected here.
    pnpm outdated || true
else
    pnpm update --latest '!typescript'
fi

# ------------------------------------------------------------
# Rust (src-tauri/Cargo.toml + src-tauri/Cargo.lock)
# ------------------------------------------------------------

section "Rust dependencies (cargo upgrade, incompatible and pinned versions)"

if [[ "$DRY_RUN" == true ]]; then
    cargo upgrade --manifest-path "$MANIFEST_PATH" --incompatible allow --pinned allow --dry-run
else
    cargo upgrade --manifest-path "$MANIFEST_PATH" --incompatible allow --pinned allow --recursive false
    section "Rust lockfile (cargo update)"
    cargo update --manifest-path "$MANIFEST_PATH"
fi

# ------------------------------------------------------------
# Done
# ------------------------------------------------------------

printf '\n\033[1;32m[OK]\033[0m '
if [[ "$DRY_RUN" == true ]]; then
    printf 'Dry run finished. No files were changed.\n'
else
    printf 'Dependencies updated. Review the diff (git diff --stat), then run the checks:\n'
    printf '  pnpm specta:generate\n'
    printf '  pnpm lint\n'
    printf '  pnpm check\n'
    printf '  pnpm test\n'
    printf '  pnpm rust:clippy\n'
    printf '  pnpm rust:test\n'
fi
