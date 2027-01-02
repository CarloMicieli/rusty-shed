# Rusty Shed — Model Railway Collection Manager

[![License](https://img.shields.io/badge/License-Apache%202.0-blue.svg)](https://opensource.org/licenses/Apache-2.0)
![GitHub last commit](https://img.shields.io/github/last-commit/CarloMicieli/rusty-shed)
[![CI](https://github.com/CarloMicieli/rusty-shed/actions/workflows/ci.yml/badge.svg)](https://github.com/CarloMicieli/rusty-shed/actions/workflows/ci.yml)

![Rusty Shed logo](logo.png)

Rusty Shed is a desktop application for model railway enthusiasts to organise their rolling stock
collections, track maintenance, manage wish lists and keep purchase records.

## Features

- **Collection and wishlists:** record your models, plan the next ones and search them all.
- **Workshop:** maintenance history, spare parts, depot and DCC decoders.
- **Layout:** track and scenery inventories, and train formations.
- **Library:** railway publications, prototypes and liveries.
- **Money:** purchases, currency conversion and budgets.
- **Your data:** stored on your device, with export and import.

See the [complete feature list](docs/features.md) for more details.

> A purchase in another currency than the preferred one is converted when it is saved, with a rate
> from [Frankfurter](https://frankfurter.dev). Only the two currencies and the date are sent.

## Technology stack

- **Frontend:** SvelteKit (Vite).
- **Backend:** Tauri (Rust).
- **Communication:** Tauri IPC, through `invoke`.

## Getting started

### Prerequisites

- Node.js 26 and pnpm.
- The Rust toolchain (`rustup` and `cargo`). The version is pinned in
  [rust-toolchain.toml](rust-toolchain.toml).
- The Tauri CLI comes with the project dependencies, as `pnpm tauri`.

### Ubuntu dependencies

These packages are needed on Linux only, to compile the GTK and webview dependencies:

```bash
sudo apt update
sudo apt install -y \
	libsoup-3.0-dev \
	libjavascriptcoregtk-4.1-dev \
	libgtk-3-dev \
	libwebkit2gtk-4.1-dev \
	librsvg2-dev \
	libdav1d-dev
```

To run the native end-to-end tests, also install the WebDriver and X11 helpers:

```bash
sudo apt install -y webkitgtk-webdriver xvfb
```

### Installing dependencies

```bash
pnpm install
```

`rustup` installs the pinned toolchain the first time you run `cargo` in the project.

### Building the application

```bash
pnpm tauri build
```

## Development

### Running the application

```bash
pnpm tauri dev
```

This starts the Vite dev server and launches the desktop app. To work on the frontend alone, run
`pnpm dev`.

### Rust commands

You can run common Cargo commands for the Tauri/Rust crate located in `src-tauri` using the `pnpm` scripts added to `package.json`.

Examples:

```bash
pnpm run rust:fmt     # runs `cargo fmt --manifest-path src-tauri/Cargo.toml`
pnpm run rust:build   # runs `cargo build --manifest-path src-tauri/Cargo.toml`
pnpm run rust:run     # runs `cargo run --manifest-path src-tauri/Cargo.toml`
pnpm run rust:test    # runs `cargo test --manifest-path src-tauri/Cargo.toml`
pnpm run rust:architecture # runs the dedicated ADR-based architecture tests
pnpm run rust:clean   # runs `cargo clean --manifest-path src-tauri/Cargo.toml`
pnpm run rust:clippy  # runs `cargo clippy` on all targets and features
```

Pass extra Cargo flags after `--`, for example:

```bash
pnpm run rust:build -- --release
pnpm run rust:run -- --example <example-name>
```

These commands let you invoke Cargo for the `src-tauri` crate without changing directories.

## Testing

### Running all checks

Run the complete local validation suite, including both coverage tasks and the
end-to-end test (Debian or Ubuntu only):

```bash
scripts/check.sh
```

### Frontend tests

Run the frontend test suite with Vitest:

```bash
pnpm test
```

### Coverage

Run frontend and backend coverage independently:

```bash
pnpm test:frontend:coverage
pnpm test:backend:coverage
```

Frontend reports are generated in `coverage/frontend/`. Backend coverage
requires `cargo-llvm-cov` and the Rust `llvm-tools-preview` component, and its
reports are generated in `coverage/backend/`.

```bash
cargo install cargo-llvm-cov --locked
rustup component add llvm-tools-preview
```

### Architecture tests

Run the Rust architecture safeguards independently:

```bash
pnpm rust:architecture
```

These tests enforce the backend boundaries documented in the ADRs and are
executed automatically in CI. See
[docs/architecture-tests.md](docs/architecture-tests.md) for the enforced rules
and instructions for adding new checks.

### End-to-end tests

Install `tauri-driver` once:

```bash
cargo install tauri-driver --version 2.0.6 --locked
```

Run the native end-to-end test against the Tauri app bundle on Linux:

```bash
xvfb-run pnpm test:e2e
```

The e2e harness starts `tauri-driver` and expects `WebKitWebDriver` to be available on the system PATH. On Ubuntu, that comes from the `webkitgtk-webdriver` package. The app under test uses a temporary data folder, so your own collection is not touched.

## Advanced development

### Isolated development instances

Debug builds keep their data where the installed app does, unless `RUSTY_SHED_DATA_DIR` says
otherwise. Set it to give each instance (for example each AI agent or Git worktree) its own
database, settings, images, logs and caches:

```bash
RUSTY_SHED_DATA_DIR=.dev-data/agent-1 pnpm tauri dev
```

A relative path starts from the root of the project (of the worktree), and `.dev-data/` is ignored
by git. An absolute path is used as it is. The app logs the folder it uses when it starts. Nothing is
copied from the default folder, so a new instance starts empty. Release builds ignore the variable.

`pnpm tauri dev` also starts the frontend dev server on port 1420. To run a second one at the same
time, give it another port:

```bash
RUSTY_SHED_DATA_DIR=.dev-data/agent-2 RUSTY_SHED_DEV_PORT=1430 \
  pnpm tauri dev --config '{"build":{"devUrl":"http://localhost:1430"}}'
```

The Google Drive sign-in is still shared between instances, as it is kept in the keyring of the system.
An instance with its own folder backs up to, and restores from, the same account.

## Commit conventions

This repository follows "Conventional Commits" (https://www.conventionalcommits.org/). Commit messages are composed using "Commitizen" (https://commitizen-tools.github.io/commitizen/), configured through the repository's ".cz.toml" file.

Install Commitizen using "uv" (https://docs.astral.sh/uv/) if you haven't already:

```bash
uv tool install commitizen
```

To create a commit, run:

```bash
cz commit
```

This launches an interactive prompt that guides you through composing a commit message using the project's configured prefixes (e.g. "feat", "fix", "docs", "chore").

The configuration is maintained in `.cz.toml` at the repository root.

## Release process

Follow [the release checklist](docs/releasing.md) to validate `main`, prepare
and commit the version, create the `vMAJOR.MINOR.PATCH` tag, and verify the
GitHub release.

## License

The code is under the [Apache License 2.0](LICENSE). The rolling stock symbols in
`src/lib/components/rolling-stock-symbol/symbols` are under
[CC BY-SA 3.0](src/lib/components/rolling-stock-symbol/symbols/LICENSE.md) instead.
