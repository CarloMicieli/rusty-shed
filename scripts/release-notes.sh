#!/usr/bin/env bash

# Writes the notes of a release, in Markdown, from the commits since the previous version tag.
# Only the commits that a user of the app may notice are listed: features, fixes and performance.
#
# Usage: scripts/release-notes.sh vX.Y.Z

set -Eeuo pipefail

readonly TAG="${1:?Usage: scripts/release-notes.sh vX.Y.Z}"
readonly REPOSITORY_URL="https://github.com/${GITHUB_REPOSITORY:-CarloMicieli/rusty-shed}"

previous=$(git describe --tags --abbrev=0 --match 'v[0-9]*.[0-9]*.[0-9]*' "$TAG^" 2>/dev/null || true)
subjects=$(git log --no-merges --format='%s' "${previous:+$previous..}$TAG")

# Prints a section with the commits whose type matches, or nothing when there are none
section() {
    local title="$1" pattern="$2" entries

    entries=$(sed -nE "s/^$pattern: *//p" <<< "$subjects" | sed -E 's/^(.)/- \U\1/')
    if [[ -n "$entries" ]]; then
        printf '## %s\n\n%s\n\n' "$title" "$entries"
    fi
}

section 'Breaking changes' '[a-z]+(\([^)]*\))?!'
section 'Added' 'feat(\([^)]*\))?'
section 'Fixed' 'fix(\([^)]*\))?'
section 'Performance' 'perf(\([^)]*\))?'

if [[ -n "$previous" ]]; then
    printf '**All changes**: %s/compare/%s...%s\n' "$REPOSITORY_URL" "$previous" "$TAG"
fi
