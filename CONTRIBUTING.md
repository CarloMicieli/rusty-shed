# Contributing

Thanks for your interest in contributing to this project! The following guidelines will help you get started and ensure a smooth collaboration.

## Code of Conduct

Please read and follow the project's Code of Conduct: see [CODE_OF_CONDUCT.md](CODE_OF_CONDUCT.md).

## How to File Issues

- Search existing issues before opening a new one.
- Use clear titles and provide a reproducible description with steps, expected vs actual behavior, and environment details.
- For feature requests, explain the use case and possible approaches.

> Use the GitHub templates when opening issues: Bug reports and Feature requests are available under `.github/ISSUE_TEMPLATE/`.

## Recommended IDE Setup

[VS Code](https://code.visualstudio.com/) + [Svelte](https://marketplace.visualstudio.com/items?itemName=svelte.svelte-vscode) + [Tauri](https://marketplace.visualstudio.com/items?itemName=tauri-apps.tauri-vscode) + [rust-analyzer](https://marketplace.visualstudio.com/items?itemName=rust-lang.rust-analyzer).

**`.vscode/mcp.json`**

```json
{
  "servers": {
    "github-mcp": {
      "type": "http",
      "url": "https://api.githubcopilot.com/mcp"
    },
    "rust-analyzer": {
      "command": "rust-analyzer-mcp",
      "args": [],
      "cwd": "./src-tauri",
      "env": {
        "LSP_TIMEOUT": "300",
        "RA_LOG": "info",
        "CARGO_TARGET_DIR": "target/mcp-analyzer"
      }
    },
    "rust-mcp-server": {
      "command": "rust-mcp-server",
      "args": ["--workspace", "..", "--log-file", ".log/rust-mcp-server.log"],
      "cwd": "./src-tauri",
      "env": {
        "RUST_BACKTRACE": "1"
      }
    },
    "svelte-mcp": {
      "type": "stdio",
      "command": "npx",
      "args": ["-y", "@sveltejs/mcp"]
    },
    "sqlite-mcp": {
      "command": "npx",
      "args": [
        "-y",
        "mcp-server-sqlite-npx",
        ".local/share/io.github.carlomicieli.rustyshed/database.sqlite"
      ]
    }
  },
  "inputs": []
}
```

## Development Setup

Prerequisites:

- Node.js (use nvm to manage versions)
- pnpm
- Rust and cargo (stable)

Common commands (adjust if your local layout differs):

```bash
pnpm install
pnpm dev          # run frontend dev server (Vite)
# For Tauri development (if configured):
pnpm tauri dev
# Build for production
pnpm build
pnpm tauri build
```

If the repository includes a `src-tauri` directory, run `cargo fmt` and `cargo clippy` as part of your workflow.

## Google Drive backup

Google Drive backup works only on desktop, and needs an OAuth client of your own:

1. In the [Google Cloud Console](https://console.cloud.google.com/), create a project and enable the **Google Drive API**.
2. Configure the OAuth consent screen with the `drive.appdata` and `userinfo.email` scopes, and add your account as a test user.
3. Create an OAuth client of type **Desktop app**.
4. Put its credentials in `.env`, which git ignores:

   ```bash
   GOOGLE_CLIENT_ID=...
   GOOGLE_CLIENT_SECRET=...
   ```

The values are read when the app is compiled, so export them in the shell that builds it:

```bash
set -a; source .env; set +a
pnpm tauri dev
```

When several people or agents work on the same machine, give each development instance its own
data folder with `RUSTY_SHED_DATA_DIR`. See
[Isolated development instances](README.md#isolated-development-instances).

## Contributing Seed Data

When adding or updating railway rolling-stock prototypes and translations, follow the detailed guidelines in [`src-tauri/seed/README.md`](src-tauri/seed/README.md). This includes:

- Identifying the correct railway company
- Adding master-data rows with proper structure
- Adding translated labels and friendly names
- Ensuring CSV validity
- Pre-commit validation steps

## Branching & PRs

- Create a topic branch from `main` named `feat/brief-description` or `fix/brief-description`.
- Keep changes focused and small; one logical change per PR.
- Include tests or screenshots where applicable.

> Use the repository Pull Request template at `.github/PULL_REQUEST_TEMPLATE.md`. Start your PR title with a Conventional Commit-style summary (e.g. `feat(ui): add model details panel`).

## Commit Messages

This project follows Conventional Commits. Commit messages should follow the format:

```
<type>(<scope>): <subject>

<body>

(BREAKING CHANGE: )<footer>
```

Common types: `feat`, `fix`, `docs`, `style`, `refactor`, `perf`, `test`, `build`, `ci`, `chore`.

A few examples:

- `feat(ui): add model details panel`
- `fix: correct date parsing in exporter`
- `docs: update contributing guide`

## Code Style & Tests

- Run `cargo fmt` for Rust code and `pnpm` formatting tools for frontend code if configured.
- Add or update tests for new features or bug fixes.

## Reviewing & Merging

- PRs should include a description of what changed and why.
- Maintain a respectful tone in reviews; reference the Code of Conduct when necessary.
- Maintainers may squash, rebase, or request changes before merging.

## Thank You

We appreciate your contributions. If you need help getting started, open an issue labeled `good first issue` or ask in the project's communication channels.
