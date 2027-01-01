---
name: release-it
description: Release a new version of Rusty Shed, one confirmed step at a time (version bump, changelog, checks, release commit, tag, GitHub release, next dev version). Bumps the minor version unless told otherwise.
argument-hint: '[patch|minor|major|X.Y.Z]'
disable-model-invocation: true
---

# Release Rusty Shed

`docs/releasing.md` and `.github/workflows/release.yml` are the source of truth. Read both
before step 1. If they disagree with this skill, stop and tell the user.

Requested version: `$ARGUMENTS`

## How to run it

- Do **one step**, report what you did and what you found, say what the next step will do,
  then **end your turn and wait** for the user to tell you to go ahead.
- Skip the waiting only for the steps the user explicitly told you to run without asking.
  An earlier "go ahead" covers one step, not the ones after it.
- A step that waits for GitHub Actions is finished only when the run has finished. Watch it
  with `gh run watch <run-id> --exit-status` in the background.
- If anything fails or looks wrong, stop. Show the output and do not start the next step.
- Never move, delete or reuse a tag, never force-push, and never delete a release unless the
  user asks for that exact thing.
- Never start `release.yml` by hand on a branch: it creates a release named after the branch.
- To resume an interrupted release, first find what is already done (version in the files,
  release commit on `origin/main`, tag on `origin`, workflow run), then continue from there.

## Step 1: Preflight and version

Nothing is changed in this step.

```bash
git switch main
git pull --ff-only
git fetch origin --tags
git status --porcelain
git tag --list 'v*' --sort=-v:refname | head -5
node -p "require('./package.json').version"
gh api 'repos/{owner}/{repo}/releases' --jq '.[] | [.tag_name, .draft, (.assets | length)] | @tsv'
gh run list --workflow release.yml --limit 5
```

Stop if the tree is not clean, or if `main` cannot be checked out here (for example because
another worktree has it).

Choose the version from the latest tag:

| `$ARGUMENTS` | From `0.6.0` |
| ------------ | ------------ |
| empty or `minor` | `0.7.0` (default) |
| `patch` | `0.6.1` |
| `major` | `1.0.0` |
| `X.Y.Z` | that version |

Keep the minor default even if the commits suggest another bump; mention it if they include a
breaking change (`!` or `BREAKING CHANGE`).

Between releases `package.json` has a development version, `X.Y.Z-dev`, higher than the latest
tag. It does not choose the release version: the table above does. Stop and ask if the version
is neither such a development version nor the one of the latest tag (a release may be half
done), or if the new tag already exists.

Report: the current and the new version, the commits since the latest tag
(`git log --oneline vPREVIOUS..HEAD`), and any draft releases or failed or stuck release runs.

## Step 2: Bump the version

```bash
pnpm release:version X.Y.Z
cargo check --manifest-path src-tauri/Cargo.toml
git diff --stat
```

Expected: `package.json`, `src-tauri/Cargo.toml`, `src-tauri/Cargo.lock` and
`src-tauri/tauri.conf.json`. In `Cargo.lock` only the version of this crate changes.

## Step 3: Update the changelog

Add a `## [X.Y.Z] - YYYY-MM-DD` section (today's date) to `CHANGELOG.md`, above the older
ones. Write it from the commits since the previous tag, under `Added`, `Changed`, `Fixed` and
`Removed`, leaving out empty headings. Describe what a user of the app notices; leave out
test, CI and refactoring work.

Show the new section so the user can edit it.

## Step 4: Run the local checks

Set the memory cap first, as described under "Memory Limits" in `AGENTS.md`.

```bash
systemd-run --user --scope -q --slice=rustyshed.slice \
  env -u WAYLAND_DISPLAY GDK_BACKEND=x11 CARGO_BUILD_JOBS=4 VITEST_MAX_WORKERS=4 scripts/check.sh
```

Run it in the background: it takes longer than a foreground command may. Unsetting
`WAYLAND_DISPLAY` and setting `GDK_BACKEND` keep the end-to-end tests from hanging under
`xvfb-run` on a Wayland desktop.

Do not go on if it fails. Never skip or disable a test to get past it. A fix is a separate
change that reaches `main` first; then start again from step 1.

## Step 5: Commit and push the release preparation

```bash
git add package.json src-tauri/Cargo.toml src-tauri/Cargo.lock src-tauri/tauri.conf.json CHANGELOG.md
git status --porcelain
git diff --cached
git commit -m "chore: prepare vX.Y.Z release"
git push origin main
git rev-parse HEAD
```

If `git status` shows other changed files, ask before going on. If the push is rejected, stop
and ask; do not rebase or open a pull request on your own.

Then wait for CI on that commit:

```bash
gh run list --workflow ci.yml --commit <release-sha>
gh run watch <run-id> --exit-status
```

Report the release commit SHA and the CI result.

## Step 6: Tag the release

Only when CI passed on the release commit. Pushing the tag publishes the release once the
builds succeed, so tell the user this before they confirm.

Tag the release commit itself, not `HEAD`: `main` may have moved since.

```bash
git tag -a vX.Y.Z -m "Release version X.Y.Z" <release-sha>
git push origin vX.Y.Z
```

## Step 7: Watch the release workflow

```bash
gh run list --workflow release.yml --branch vX.Y.Z
gh run watch <run-id> --exit-status
```

If a job fails, show `gh run view <run-id> --log-failed`. For a passing problem (network,
runner), offer `gh run rerun <run-id> --failed`. For a problem in the code or the workflow,
the fix goes to `main` and ships as a new patch version with a new tag.

## Step 8: Verify the release

```bash
gh api 'repos/{owner}/{repo}/releases' \
  --jq '.[] | select(.tag_name == "vX.Y.Z") | {name, draft, prerelease, assets: [.assets[].name]}'
```

Check that:

- there is exactly **one** release for the tag (drafts included)
- its name is `rusty-shed vX.Y.Z`
- it is neither a draft nor a prerelease
- it has the Linux AppImage and DEB, and the Android APK

Check also that the notes are not empty: the workflow writes them from the commits since the
previous tag with `scripts/release-notes.sh`.

Report the result and the release page URL.

## Step 9: Start the next development version

Only when step 8 passed. `A.B.0` is the minor after the released version.

```bash
git switch main
git pull --ff-only
pnpm release:version A.B.0-dev
cargo check --manifest-path src-tauri/Cargo.toml
git add package.json src-tauri/Cargo.toml src-tauri/Cargo.lock src-tauri/tauri.conf.json
git diff --cached
git commit -m "chore: start A.B.0-dev"
git push origin main
```
