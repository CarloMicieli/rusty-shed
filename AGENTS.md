# 🧬 Project

- **Framework**: Tauri 2.0 + Svelte 5 (**Runes only**, strictly no legacy stores).
- **UI Architecture**: `shadcn-svelte` (bits-ui) + Tailwind CSS.
  - **Rule**: All components must use `$props()` and `$state()`. Refactor any `export let` or `$:` from shadcn CLI imports immediately.
- **Backend**: Clean Architecture in `src-tauri/`.
  - **Layers**: Domain (Logic/Traits), Application (Services), Infrastructure (Adapters/Tauri Commands).
- **Localization (i18n)**:
  - **No Hardcoded Strings**: All user-facing text must use **Paraglide-JS**.
  - **Four Languages**: Every new key **must** be defined in English (`en`), Italian (`it`), German (`de`) and French (`fr`) before a task is considered complete.
- **Error Handling**: No `unwrap()` in Rust. Use `Result` mapping with custom serializable error enums for the frontend.
- **Rust Tests**:
  - Name every test `it_should_<behaviour>`.
  - Import `assert_eq` / `assert_ne` from `pretty_assertions`.
- **Rustdoc**: No hanging doc comments. `///` goes directly above the item it documents, never above a `use`; use `//!` to document a module.

# 🛑 Hard Constraints

- **Package Manager**: Always use `pnpm`. Never use `npm` or `yarn`.
- **Type Safety**:
  - Use `tauri-specta` bindings; **never** redefine types manually on the frontend.
  - **Strict TypeScript**: No `any`. Use `unknown` or specific interfaces. Use `as const` for literals.
- **Architecture**: Consult `docs/adr/` before changes; adhere to established decisions.
- **Testing Integrity**: Never skip, disable, or delete a failing test. Fix the logic, not the check.
- **Dependencies**: Never update or add packages without explicit user confirmation.

# 🔄 Workflow Protocol

A task is **Complete** only when this sequence passes with **zero** errors/warnings:

1. **Plan**: Describe logic and architectural impact. Identify the layer affected.
2. **Implement**:
   - **Backend**: Logic in Domain/Application before Infrastructure.
   - **Frontend**: Modular structure. Ensure shadcn components are Runes-compliant.
   - **i18n**: Add keys to messages/en.json, messages/it.json, messages/de.json and messages/fr.json.
3. **Sync Bindings**: If Rust types or commands change, run `pnpm specta:generate` and verify the `.ts` binding updates.
4. **Format & Lint**: Run project formatters. **Clippy warnings are errors** (`cargo clippy -- -D warnings`).
5. **Verify**: Run `pnpm svelte-check`, Vitest, and Cargo tests.

**Keep output short**: Send the output of heavy commands to a log file outside the repository, keep the exit code, and print only the last 40 lines. On failure, search the log instead of running the command again. Use `git diff --stat` before a full diff, and read large files in ranges.

# 🧠 Memory Limits (local Linux machines)

Builds, tests and the Android emulator can together fill the memory and halt the desktop. This applies to agents working on a developer's machine, not to CI.

- **One shared cap**: Run every heavy command in the same systemd slice. A separate `MemoryMax` per command is not enough, because the limits add up.

  ```bash
  systemctl --user set-property --runtime rustyshed.slice MemoryHigh=8G MemoryMax=10G MemorySwapMax=512M
  systemd-run --user --scope -q --slice=rustyshed.slice <command>
  ```

  - Heavy commands: `cargo build` / `clippy` / `test`, `pnpm specta:generate`, `pnpm check`, `pnpm lint`, the full Vitest suite, `pnpm tauri build`, e2e tests, Gradle and the emulator.
  - The first line is needed once per login. It does not survive a reboot.

- **One at a time**: Never run two heavy commands in parallel, including in the background or from subagents. Run the frontend checks, clippy and the Cargo tests one after the other.
- **Limit the workers**: Use `-j4` for Cargo and `--maxWorkers=4` for Vitest. While iterating, run only the affected test files.
- **Android**: Run the emulator only when the task needs it, headless, and never during another build or test. Stop it right after use. Build with `GRADLE_OPTS="-Dorg.gradle.daemon=false"`, otherwise the Gradle daemon keeps its memory after the build.
- **Check first**: Run `free -m` before a heavy command. With less than 12 GB available, stop your own leftover processes, or ask the user. Never stop processes you did not start.
- **When a command is killed** (exit code 137, or an `oom-kill` in `journalctl --user`): do not run it again unchanged. Lower the number of workers or split the work, and never raise the cap without asking.

# 📝 Commit Convention

- Follow the commit conventions configured in the root `.cz.toml`.
- Use its configured prefixes and message format; do not hardcode conventions.
- Only commit after the full **Workflow Protocol** has been satisfied.
