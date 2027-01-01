#!/usr/bin/env bash

# Fails unless the version in every project file is the one of the release tag, so that a tag on
# a development version (X.Y.Z-dev) can't be released.
#
# Usage: scripts/check-release-version.sh vX.Y.Z

set -Eeuo pipefail

readonly TAG="${1:?Usage: scripts/check-release-version.sh vX.Y.Z}"
readonly EXPECTED="${TAG#v}"

failed=0

check() {
    local file="$1" actual="$2"

    if [[ "$actual" != "$EXPECTED" ]]; then
        echo "::error file=$file::$file has version '$actual', but the tag is '$TAG'" >&2
        failed=1
    fi
}

check package.json "$(jq -r .version package.json)"
check src-tauri/tauri.conf.json "$(jq -r .version src-tauri/tauri.conf.json)"
check src-tauri/Cargo.toml "$(sed -nE '/^\[package\]/,/^\[[^p]/s/^version *= *"([^"]*)".*/\1/p' src-tauri/Cargo.toml)"

exit "$failed"
