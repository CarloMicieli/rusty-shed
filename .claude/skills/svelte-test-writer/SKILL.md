---
name: svelte-test-writer
description: Use this skill when writing Svelte 5 component tests to ensure they are reliable and don't hang on awaited promises that never resolve or mishandle effects.
---

# 🧪 svelte-test-writer Skill Definition

## Skill Name
**svelte-test-writer**

## Purpose
Write **reliable, non-hanging Svelte 5 component tests** that properly handle Runes (`$state`, `$derived`, `$effect`) and asynchronous operations.

## When to Use This Skill
✅ Writing new Svelte component tests
✅ Fixing failing or hanging Svelte tests
✅ Testing components with effects, onMount, or reactive state
✅ Testing async operations (IPC, data fetching, user interactions)
✅ Setting up mocks for Tauri commands or services

## Constraints & Hard Rules

### Rule 1: Mocks Resolve by Default; Never Await a Pending One
```typescript
// ✅ Default: the mock resolves
mockFetch.mockResolvedValue({ ok: true, data: 'value' });

// ✅ Fine: a never-resolving promise to test a loading or pending state
it('shows the loading status', () => {
  mockFetch.mockReturnValue(new Promise(() => {}));
  render(MyComponent);
  expect(screen.getByRole('status')).toBeInTheDocument();
});

// ❌ WRONG: the test awaits something that never happens
mockFetch.mockReturnValue(new Promise(() => {}));
await mockFetch(); // Runs until the test timeout
render(MyComponent);
await waitFor(() => expect(screen.getByText('value')).toBeInTheDocument()); // Times out
```

`vi.clearAllMocks()` keeps implementations, so a pending mock carries over to later tests. Set the resolved value again in `beforeEach`, or use `mockReturnValueOnce` when the component makes a single call.

**Reason:** Svelte 5 effects don't wait for promises, so a pending mock leaves the component in its loading state and blocks nothing else. Only a test that awaits the promise, or content that depends on it, times out.

---

### Rule 2: Keep `createRawSnippet` to Static Markup
```typescript
// ✅ Fine: a static placeholder for a required `children` prop
function createChildrenSnippet() {
  return createRawSnippet(() => ({
    render: () => '<span data-testid="layout-slot"></span>'
  }));
}
render(Layout, { props: { children: createChildrenSnippet() } });
```

When the children need state, events or effects, use a wrapper component instead.

**Reason:** A raw snippet renders an HTML string; any behavior has to be wired by hand in `setup`.

---

### Rule 3: Always Use `await waitFor()` for State Assertions
```typescript
// ❌ WRONG (DOM not updated yet)
mockFetch.mockResolvedValue({ ok: true, data: 'value' });
render(MyComponent);
expect(screen.getByText('value')).toBeInTheDocument(); // Fails!

// ✅ CORRECT (wait for effects to settle)
mockFetch.mockResolvedValue({ ok: true, data: 'value' });
render(MyComponent);
await waitFor(
  () => {
    expect(screen.getByText('value')).toBeInTheDocument();
  },
  { timeout: 2000 }
);
```

**Reason:** Svelte 5 batches updates. The DOM doesn't reflect state changes immediately.

---

### Rule 4: Never Use Raw Proxy Mocks
```typescript
// ❌ WRONG (conflicts with Svelte's reactivity)
vi.mock('#lib/state.ts', () => ({
  myState: new Proxy({}, { get: () => 'value' })
}));

// ✅ CORRECT (plain objects)
vi.mock('#lib/state.ts', () => ({
  myState: {
    value: 'test',
    fetch: vi.fn().mockResolvedValue(undefined)
  }
}));
```

**Reason:** Svelte uses Proxies internally; custom Proxies create conflicts.

---

### Rule 5: Always Call `cleanup()` in `beforeEach`
```typescript
// ✅ REQUIRED
describe('MyComponent', () => {
  beforeEach(() => {
    cleanup(); // CRITICAL
    vi.clearAllMocks();
  });
});
```

**Reason:** Prevents stale mocks, DOM leaks, and test interference.

---

## Process: Writing a Svelte 5 Test

### Step 1: Set Up Mocks with Resolved Promises
```typescript
const mockFetch = vi.fn().mockResolvedValue({
  ok: true,
  data: { id: 1, name: 'Test' }
});
```

### Step 2: Render the Component
```typescript
render(MyComponent, { props: { onFetch: mockFetch } });
```

### Step 3: Wait for State Updates
```typescript
await waitFor(
  () => {
    expect(screen.getByText('Test')).toBeInTheDocument();
  },
  { timeout: 2000 }
);
```

### Step 4: Verify Mock Calls
```typescript
expect(mockFetch).toHaveBeenCalled();
```

---

## Example Test Template

An illustrative starting point; adapt it to the component:

```typescript
import { render, screen, waitFor, cleanup } from '@testing-library/svelte';
import { describe, it, expect, vi, beforeEach } from 'vitest';
import MyComponent from './MyComponent.svelte';

describe('MyComponent', () => {
  beforeEach(() => {
    cleanup();
    vi.clearAllMocks();
  });

  // Mock with resolved promise
  const mockData = vi.fn().mockResolvedValue({
    ok: true,
    data: { name: 'Test' }
  });

  it('renders without throwing', () => {
    expect(() => render(MyComponent)).not.toThrow();
  });

  it('loads and displays data', async () => {
    render(MyComponent, { props: { onFetch: mockData } });

    await waitFor(
      () => {
        expect(screen.getByText('Test')).toBeInTheDocument();
      },
      { timeout: 2000 }
    );
  });

  it('handles errors', async () => {
    mockData.mockRejectedValueOnce(new Error('Network error'));

    render(MyComponent, { props: { onFetch: mockData } });

    await waitFor(
      () => {
        expect(screen.getByText(/Network error/)).toBeInTheDocument();
      },
      { timeout: 2000 }
    );
  });
});
```

---

## Pre-Commit Verification Checklist

Before submitting a test, verify:

- [ ] **No awaited pending promises** — Mocks resolve by default; never-resolving ones only test a loading or pending state
- [ ] **`createRawSnippet` only for static markup** — Use a wrapper component for interactive children
- [ ] **All state assertions use `await waitFor()`** — No synchronous assertions after state changes
- [ ] **No raw Proxy mocks** — Mocks return plain objects
- [ ] **`cleanup()` in `beforeEach`** — Tests don't interfere with each other
- [ ] **Reasonable timeout** — Max 2-5 seconds per test
- [ ] **No test hangs** — If a test hangs, check rules 1, 2, 3
- [ ] **Mock all async calls** — Don't let real Tauri/API calls happen

---

## Debugging Hanging Tests

If a test hangs or times out:

1. **Check whether the test awaits a pending promise:**
   ```bash
   grep -rn "new Promise" src/__tests__
   ```
   A match is only a problem if the test awaits that promise or content that needs it to resolve. Loading-state tests use never-resolving mocks on purpose.

2. **Check for a pending mock left over from an earlier test:** `vi.clearAllMocks()` doesn't reset implementations (see rule 1).

3. **Run with verbose output:**
   ```bash
   pnpm test -- --reporter=verbose
   ```

4. **Check `beforeEach` for cleanup:**
   ```bash
   grep -A 3 "beforeEach" src/__tests__ | grep -v cleanup
   ```

---

## Common Patterns

### Pattern: Component with onMount Fetch
```typescript
it('fetches data on mount', async () => {
  mockFetch.mockResolvedValue({ ok: true, data: 'loaded' });
  render(MyComponent);

  await waitFor(
    () => expect(screen.getByText('loaded')).toBeInTheDocument(),
    { timeout: 2000 }
  );
});
```

### Pattern: User Interaction with Async Effect
```typescript
it('saves data on button click', async () => {
  mockSave.mockResolvedValue({ ok: true, data: undefined });

  const { getByRole } = render(MyComponent);
  await userEvent.click(getByRole('button', { name: 'Save' }));

  await waitFor(
    () => expect(mockSave).toHaveBeenCalled(),
    { timeout: 2000 }
  );
});
```

### Pattern: Error Handling
```typescript
it('shows error on fetch failure', async () => {
  mockFetch.mockRejectedValue(new Error('Failed'));
  render(MyComponent);

  await waitFor(
    () => expect(screen.getByText(/Failed/)).toBeInTheDocument(),
    { timeout: 2000 }
  );
});
```

---

## Resources

- Project testing guide: `docs/testing.md`
- Project tests: `src/__tests__/`
- Testing Library: https://testing-library.com/docs/svelte-testing-library/intro
