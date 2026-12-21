---
name: rust
description: Use this skill when writing Rust code, working with Tauri backend, implementing domain logic, handling errors in Rust, or when the user asks about Rust best practices, Cargo commands, or Rust-specific patterns. Apply when working in src-tauri/ directory or *.rs files.
version: 1.0.0
---

# Rust & Tauri Development Standards

This skill provides comprehensive guidelines for writing idiomatic, safe, and maintainable Rust code in the Tauri 2.0 context.

## When This Skill Applies

Use this skill when:

- Writing or modifying Rust code in `src-tauri/` directory
- Implementing backend business logic, domain models, or infrastructure
- Handling errors, async operations, or database interactions
- Working with Tauri commands and state management
- User mentions: Rust, Cargo, backend, domain logic, error handling

## Project Context

- **Workspace Root**: `src-tauri/` contains `Cargo.toml`
- **Execution**: All `cargo` commands must run from `src-tauri/` or via `pnpm` scripts
- **Architecture**: Clean Architecture with domain-driven design

## Mandatory Workflow (The Execution Loop)

Before marking any Rust task as complete, you MUST execute this sequence:

1. **PLAN**: Detail the logic in chat. Mention specific crates (e.g., `sqlx`, `thiserror`)
2. **EXECUTE**: Implement logic in `src-tauri/src`
3. **DOCUMENT**: Add `///` docstrings to all public APIs
4. **FORMAT**: Run `pnpm rust:fmt` or `cd src-tauri && cargo fmt`
5. **VERIFY**: You MUST run and pass:
   - `cd src-tauri && cargo check`
   - `pnpm rust:clippy` or `cd src-tauri && cargo clippy` (treat warnings as errors)
   - `pnpm rust:test` or `cd src-tauri && cargo test`
   - If any command fails, read the compiler error, fix the code, and re-run verification
   - **Do not skip verification**

## Patterns to Avoid

- **Don't** use `unwrap()` or `expect()` unless absolutely necessary
- **Don't** panic in code—return `Result` instead
- **Don't** rely on global mutable state—use dependency injection
- **Don't** create deeply nested logic—refactor with functions or combinators
- **Don't** use `unsafe` unless required and fully documented
- **Don't** overuse `clone()`—prefer borrowing
- **Don't** make unnecessary allocations

## Testing

- Write comprehensive unit tests using `#[cfg(test)]` modules
- Use test modules alongside the code they test
- Write integration tests in `tests/` directory
- Include examples in rustdoc that use `?` operator, not `unwrap()`
- Test edge cases and error conditions

## Dependencies

Common crates in this project:

- **Error handling**: `thiserror`, `anyhow`
- **Serialization**: `serde`, `serde_json`
- **Database**: `sqlx` (with SQLite, tokio runtime)
- **Async**: `tokio`, `async-trait`
- **Validation**: `garde`
- **Tauri**: `tauri`, `tauri-specta`, `specta`, `specta-typescript`
- **Logging**: `tracing`, `tracing-subscriber` (ADR 0012)

## Tauri-Specific Guidelines

### State Management

- Use `tauri::State` for managed resources (DB pools, internal buffers)
- Inject state into commands rather than using globals

### Commands

- Use `tauri-specta` to generate TypeScript types from Rust
- Ensure commands return `Result<T, E>` for proper error handling
- Map internal errors to frontend-friendly error types

### Type Generation

- Use `specta` and `tauri-specta` to keep frontend/backend types in sync
- Generate TypeScript bindings with `specta-typescript`

## Resources

- [Rust API Guidelines](https://rust-lang.github.io/api-guidelines/)
- [RFC 430: Naming Conventions](https://github.com/rust-lang/rfcs/blob/master/text/0430-finalizing-naming-conventions.md)
- [Rust Style Guide](https://doc.rust-lang.org/1.0.0/style/)
