---
name: rust-backend
description: Use when writing or reviewing Rust in src-tauri/ - Tauri commands, use cases, queries, repositories, errors, or plugin permissions. Says which doc to read for each task, and where the docs are behind the code.
---

# Rust backend

`AGENTS.md` has the general rules. Read only what the task needs:

| Task                         | Read                                                        |
| ---------------------------- | ----------------------------------------------------------- |
| New feature, module layout   | `docs/feature-implementation.md`                            |
| Command that writes          | `docs/blueprints/use_case_command_blueprint.md`             |
| Query                        | `docs/query-system.md`, `docs/adr/0013-*.md`                |
| Command arguments, tracing   | `docs/adr/0008-*.md`, `0010-*.md`, `0012-*.md`              |
| Naming, mappers, conversions | `docs/rust-style-manifest.md`                               |
| Failing architecture test    | `docs/architecture-tests.md` (`pnpm rust:architecture`)     |

`src-tauri/src/sellers/` is a compact example of the four layers.

## Where the docs are behind the code

- **Queries use `state.read_session()`**, never `state.unit_of_work()`, which takes the write lock
  (ADR 13). The query blueprint and `query-system.md` still show a unit of work. Open one session
  for each query, and never store it.
- **Validation is `garde`**, not the `validator` of ADR 8. Argument structs in `interface/` end in
  `Args`; the `Payload` names in `sellers` are an exception.

## Commands

- A command that writes uses `state.unit_of_work()` and commits it. What it returns is read inside
  the same unit of work.
- Register the command in `collect_commands!` in `src-tauri/src/lib.rs`.
- A refusal that the user can meet needs its own `RefusalReason`, and a message in
  `src/lib/shared/domain/refusals.ts`. A new `CommandError` variant needs an `ErrorKind` in
  `src/lib/shared/services/TauriAdapter.ts`.
- SQL goes through `sqlx::query` and `query_as` with `bind`, not the `query!` macros.

## Plugins and permissions

Permissions are in `src-tauri/capabilities/`: `default.json`, and `android.json` for what only
Android needs. Keep them as narrow as possible. The app runs on desktop and Android, so check that
a plugin supports both.
