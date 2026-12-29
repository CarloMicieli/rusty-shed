# Releasing Rusty Shed

Releases are created from annotated Git tags on `main`. Pushing a tag matching
`vMAJOR.MINOR.PATCH` starts the release workflow, which builds Linux and Android
artifacts in parallel and creates one GitHub release.

Before running Android builds, initialize the Tauri Android project locally:

```bash
pnpm tauri android init
```

Commit the generated Android project so it exists in release workflow checkouts.
The release workflow sets up the Android command-line tools, then explicitly
installs the platform, build tools, and NDK versions required by the generated
Tauri Android project. It skips the setup action's obsolete default `tools`
package.

## Version bump command

Use the following command to keep the app version aligned across:
`package.json`, `src-tauri/Cargo.toml`, and `src-tauri/tauri.conf.json`.

```bash
pnpm release:version 0.4.0
```

## Release checklist

1. Start from an up-to-date `main` branch:

   ```bash
   git switch main
   git pull --ff-only
   git status
   ```

2. Choose the next Semantic Version from the changes on `main`:
   - `MAJOR`: incompatible or breaking changes
   - `MINOR`: backwards-compatible features
   - `PATCH`: backwards-compatible bug fixes

3. Update the release version across all project files:

   ```bash
   pnpm release:version X.Y.Z
   ```

   Regenerate the Rust lock data if Cargo reports the package version changed:

   ```bash
   cargo check --manifest-path src-tauri/Cargo.toml
   ```

4. Update `CHANGELOG.md` with the release date and user-visible changes.
   Keep entries concise and organized by Added, Changed, Fixed, and Removed.

5. Run the complete local CI script from the repository root:

   ```bash
   scripts/check.sh
   ```

   Do not create or push the release tag if this script fails.

6. Commit the release preparation with a Conventional Commit message:

   ```bash
   git add package.json pnpm-lock.yaml src-tauri/Cargo.toml src-tauri/Cargo.lock src-tauri/tauri.conf.json CHANGELOG.md
   git diff --cached
   git commit -m "chore: prepare vX.Y.Z release"
   git push origin main
   ```

7. Confirm the release commit passes GitHub Actions CI. Only then create and push
   the release tag:

   ```bash
   git pull --ff-only
   git tag -a vX.Y.Z -m "Release version X.Y.Z"
   git push origin vX.Y.Z
   ```

## Verify the release

Open the `Release` workflow run and confirm the Linux and Android build jobs
complete successfully. The workflow keeps the GitHub release as a draft until
both builds finish, then publishes it automatically.

Then open the GitHub Releases page and verify:

- the tag is `vX.Y.Z`
- the release name is `rusty-shed vX.Y.Z`
- Linux AppImage and DEB artifacts are attached
- the Android APK artifact is attached
- the release is not marked as a prerelease
- the release notes list the changes since the previous tag

The workflow writes the notes with `scripts/release-notes.sh`, from the `feat`, `fix`, `perf`
and breaking commits since the previous tag. To see them before a release, run the script
with an existing tag:

```bash
scripts/release-notes.sh vX.Y.Z
```

## Tag rules

- Tags must use the exact `vMAJOR.MINOR.PATCH` format.
- Do not move or reuse an existing tag.
- Do not create a tag while the worktree or release commit is unvalidated.
- If a release fails, fix the issue on `main`, prepare a new patch or prerelease
  version, and create a new tag. Do not rewrite a published tag.
