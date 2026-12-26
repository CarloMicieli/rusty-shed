# Frontend Testing Guide

How to write the tests of the frontend. What each layer has to prove is in
[Frontend architecture](frontend-architecture.md#11-testing); the backend has its own strategy in
[ADR 0011](adr/0011-automated-testing-strategy.md).

Unit and component tests use **Vitest** with **happy-dom**, and run without Tauri. End-to-end tests
use WebdriverIO with the real application.

## Quick Start

```bash
# Run tests in watch mode (development)
pnpm test:unit

# Run tests once (CI mode)
pnpm test

# Run tests with coverage report
pnpm test:frontend:coverage

# Run the end-to-end tests
pnpm test:e2e
```

## Where Tests Go

Tests are in `src/__tests__/`, with the same path as the file they test:

| Code                                              | Test                                                    |
| ------------------------------------------------- | ------------------------------------------------------- |
| `src/lib/features/depot/services/DepotService.ts` | `src/__tests__/lib/features/depot/DepotService.test.ts` |
| `src/lib/features/depot/DepotState.svelte.ts`     | `src/__tests__/lib/features/depot/DepotState.test.ts`   |
| `src/lib/components/FilterChip.svelte`            | `src/__tests__/lib/components/FilterChip.test.ts`       |
| `src/routes/depot/+page.svelte`                   | `src/__tests__/routes/depot-page.test.ts`               |

`src/__tests__/setup.ts` runs before every test. It installs fake timers that advance by themselves,
and clears the mocks. Data that several tests need goes in a `fixtures.ts` next to them, with
functions such as `makeVehicle('1', { category: 'RAILCAR' })`.

## What to Mock

Mock the layer directly below the one under test:

| Under test        | Mock                                    |
| ----------------- | --------------------------------------- |
| Pure functions    | Nothing                                 |
| Service           | `commands` of `#lib/bindings.ts`        |
| State             | The service module                      |
| Component         | Nothing, if it gets its data from props |
| Page              | The service module, with a real state   |
| `TauriAdapter.ts` | `invoke` of `@tauri-apps/api/core`      |

- Don't mock Paraglide messages. The real ones work in tests, and a mock has to be changed whenever
  a component uses a new message. The language is English.
- Variables used by a `vi.mock` factory must be made with `vi.hoisted`, as the factory runs before
  the rest of the file.

Older tests mock `invoke` through `tauriMock` (`src/__tests__/mocks/tauri.ts`) or `safeInvoke`. They
stay as they are until the code they test moves to the generated commands.

## Testing Each Layer

### Services

Check the command, its arguments, and both results. An error must have the shape that Rust sends:

```typescript
// src/__tests__/lib/features/depot/DepotService.test.ts
import { beforeEach, describe, expect, it, vi } from 'vitest';

const commands = vi.hoisted(() => ({ getDepot: vi.fn() }));
vi.mock('#lib/bindings.ts', () => ({ commands }));

import { getDepot } from '#lib/features/depot/services/DepotService.ts';
import { makeVehicle } from './fixtures';

describe('getDepot', () => {
  beforeEach(() => {
    vi.clearAllMocks();
  });

  it('asks for the depot in the language of the app', async () => {
    const depot = { rollingStocks: [makeVehicle('1')] };
    commands.getDepot.mockResolvedValue(depot);

    expect(await getDepot()).toEqual({ ok: true, data: depot });
    expect(commands.getDepot).toHaveBeenCalledWith('en');
  });

  it('normalizes the failure of the command', async () => {
    commands.getDepot.mockRejectedValue({
      DatabaseError: { message: 'Depot unavailable', error_id: 'ERR-1234-A' }
    });

    expect(await getDepot()).toMatchObject({
      ok: false,
      error: { kind: 'database', errorId: 'ERR-1234-A' }
    });
  });
});
```

### State

`$state` and `$derived` of a class are up to date as soon as they are read. No `waitFor` or
`flushSync` is needed.

Test the answers that arrive in the wrong order by resolving them by hand, not with delays:

```typescript
// src/__tests__/lib/features/depot/DepotState.test.ts
import { beforeEach, describe, expect, it, vi } from 'vitest';
import type { DepotView } from '#lib/bindings.ts';
import type { SafeResult } from '#lib/shared/domain/index.ts';

const getDepot = vi.hoisted(() => vi.fn<() => Promise<SafeResult<DepotView>>>());
vi.mock('#lib/features/depot/services/DepotService.ts', () => ({ getDepot }));

import { DepotState } from '#lib/features/depot/DepotState.svelte.ts';
import { makeVehicle } from './fixtures';

const depotWith = (...ids: string[]): SafeResult<DepotView> => ({
  ok: true,
  data: { rollingStocks: ids.map((id) => makeVehicle(id)) }
});

describe('DepotState', () => {
  beforeEach(() => {
    vi.clearAllMocks();
  });

  it('keeps the vehicles when loading again fails', async () => {
    const state = new DepotState();
    getDepot.mockResolvedValueOnce(depotWith('1'));
    await state.load();

    getDepot.mockResolvedValueOnce({
      ok: false,
      error: { kind: 'database', message: 'Depot unavailable', retryable: true }
    });
    await state.load();

    expect(state.error?.kind).toBe('database');
    expect(state.vehicles).toHaveLength(1);
  });

  it('ignores an answer that arrives after a newer one', async () => {
    const first = Promise.withResolvers<SafeResult<DepotView>>();
    const second = Promise.withResolvers<SafeResult<DepotView>>();
    getDepot.mockReturnValueOnce(first.promise).mockReturnValueOnce(second.promise);

    const state = new DepotState();
    const loads = [state.load(), state.load()];
    second.resolve(depotWith('1', '2'));
    first.resolve(depotWith('1'));
    await Promise.all(loads);

    expect(state.vehicles).toHaveLength(2);
    expect(state.isLoading).toBe(false);
  });
});
```

### Components

Test what the user sees and does. Find elements by role and name, and act with `userEvent`:

```typescript
// src/__tests__/lib/components/FilterChip.test.ts
import { render, screen } from '@testing-library/svelte';
import userEvent from '@testing-library/user-event';
import { expect, it, vi } from 'vitest';
import FilterChip from '#lib/components/FilterChip.svelte';

it('selects the option when it is clicked', async () => {
  const user = userEvent.setup();
  const onSelect = vi.fn();
  render(FilterChip, {
    props: { option: { label: 'Railcars', count: 3, selected: false, onSelect } }
  });

  await user.click(screen.getByRole('button', { name: /railcars/i }));

  expect(onSelect).toHaveBeenCalledOnce();
});
```

The DOM changes a moment after the state. After an operation that is not awaited, use
`findBy…` or `waitFor(() => expect(…))`.

### Pages

A page reads its state from a context, which must be set by a parent. Render it through a small
harness component that sets the context, as `src/__tests__/routes/PublicationsPageHarness.svelte`
does. Cover the four cases of a page: not loaded yet, failed, empty, and with data.

### SvelteKit and toasts

`$app/*` is replaced by the modules in `src/__tests__/mocks/sveltekit/`. To check a navigation or a
toast, mock the module and look at the call:

```typescript
const toaster = vi.hoisted(() => ({ success: vi.fn(), error: vi.fn() }));
vi.mock('#lib/toaster.ts', () => ({ toaster }));
```

### End to end

The specs are in `test/e2e/`. Cover the main path of a feature and leave the edge cases to the
other tests.

- The specs share one session, to start the application only once. Each one creates its own
  records, and does not count on the totals that another leaves.
- A test that needs an empty application, or a restart, opens its own with `openInstance`.
- Data that a test needs but is not about goes through the backend commands, with the helpers of
  `support.js`.
- A new spec must be added to the list in `wdio.conf.js`.

### Architecture test

`src/__tests__/architecture/` checks the [layer rules](frontend-architecture.md#what-checks-the-rules)
on the imports of the whole frontend. It runs with the other tests; to run it alone:

```bash
pnpm test src/__tests__/architecture
```

- **A new violation** fails the test of the rule that it breaks. Change the import. Don't add it to
  `known-violations.json`, which is only for the code that is older than the test.
- **A corrected violation** fails too, until its line is removed from `known-violations.json`. This
  way it can't come back.
- **A moved file** changes its lines in the list.
- **A new rule** goes in `rules.ts`, with sources that it refuses and accepts in
  `architecture.test.ts`. A rule that never matches anything would pass as well.

## Running Tests

### Watch Mode (Development)

```bash
pnpm test:unit
```

- Runs tests on file changes
- Shows only failed tests after initial run
- Fastest feedback loop

### CI Mode

```bash
pnpm test:ci
```

- Runs all tests once
- Exits with non-zero code on failure
- Use in GitHub Actions / CI pipelines

### Coverage

Frontend coverage uses Vitest with the V8 provider. The provider is already
installed as a development dependency.

```bash
pnpm test:frontend:coverage
```

- Generates the HTML report at `coverage/frontend/index.html`
- Generates the machine-readable summary at
  `coverage/frontend/coverage-summary.json`
- Prints line, function, statement, and branch coverage in the terminal
- Includes TypeScript and Svelte files under `src/`, including files without
  tests
- Excludes test/support files, declaration files, configuration files, and
  generated files
- Does not enforce arbitrary coverage thresholds yet; the report establishes
  the current baseline

Backend coverage uses `cargo-llvm-cov`. The backend command fails with
installation instructions when its required tools are unavailable:

```bash
cargo install cargo-llvm-cov --locked
```

`rust-toolchain.toml` lists the `llvm-tools` component, so `rustup` installs it with the toolchain.

Run backend coverage independently with:

```bash
pnpm test:backend:coverage
```

- Runs Rust unit and integration test targets once
- Generates the HTML report at `coverage/backend/html/index.html`
- Generates the machine-readable JSON report at
  `coverage/backend/coverage.json`
- Prints a coverage summary in the terminal
- Does not silently skip coverage or enforce arbitrary thresholds

The local validation script runs both coverage tasks without running the same
test suites a second time:

```bash
scripts/check.sh
```

Coverage collection is intentionally local-only; `scripts/check.sh` and the
coverage scripts do not modify CI/CD workflows.

## Troubleshooting

### The test calls the real module instead of the mock

The path in `vi.mock` must lead to the same file that the code imports. A state that imports
`./services/DepotService` is mocked with `#lib/features/depot/services/DepotService.ts`.

### "Cannot access … before initialization" in a mock

The factory of `vi.mock` uses a variable of the file. Make the variable with `vi.hoisted`.

### A change is not in the DOM yet

Wait for it with `findBy…` or `waitFor`. If the test is about the state and not the DOM, test the
state class instead.

### "Cannot find module '$app/…'"

The module has no mock in `src/__tests__/mocks/sveltekit/`, which `vitest.config.ts` uses for
`$app`. Add it there.

## Related Documentation

- [Vitest](https://vitest.dev/)
- [Svelte Testing Library](https://testing-library.com/docs/svelte-testing-library/intro)
- [Testing in Svelte](https://svelte.dev/docs/svelte/testing)
- [Tauri tests](https://v2.tauri.app/develop/tests/)
