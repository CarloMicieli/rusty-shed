import { untrack } from 'svelte';

/**
 * What tells one state of a form from another. A cleared field may hold null or an empty text,
 * whatever it started with. NaN is a text that can't be read, not an empty field.
 */
function fingerprint(values: object): string {
  return JSON.stringify(values, (_key, value: unknown) => {
    if (value === '') return null;
    return Number.isNaN(value) ? 'NaN' : value;
  });
}

/** Tells whether a form that keeps its own state differs from what it started with */
export function trackChanges(read: () => object) {
  let baseline = $state(untrack(() => fingerprint(read())));
  const hasChanges = $derived(fingerprint(read()) !== baseline);

  return {
    get hasChanges() {
      return hasChanges;
    },
    /** Starts again from what the form holds now */
    reset() {
      baseline = untrack(() => fingerprint(read()));
    }
  };
}

/**
 * Svelte 5 Runes-based form utility for drawers.
 *
 * Creates a reactive form object with:
 * - `values`  — the current form state (deeply reactive via $state)
 * - `errors`  — validation errors (only exposed after `touch()`)
 * - `isValid` — whether the form passes validation (always evaluated)
 * - `isDirty` — whether values differ from the initial snapshot
 * - `touched` — whether the user has attempted to submit
 * - `touch()` — marks the form as touched (call on submit attempt)
 * - `reset()`  — resets to initial state and clears touched flag
 */
export function createDrawerForm<
  T extends object,
  E extends Record<string, unknown> = Record<string, string>
>(opts: { initial: () => T; validate?: (values: T) => E }) {
  // Called only once: two results may differ, as with random ids
  const start = opts.initial();
  let values = $state<T>(start);
  let touched = $state(false);
  let baseline = $state(fingerprint(start));

  const errors = $derived(opts.validate ? opts.validate(values) : ({} as E));
  const isValid = $derived(Object.values(errors as Record<string, unknown>).every((e) => !e));
  const isDirty = $derived(fingerprint(values) !== baseline);

  return {
    get values() {
      return values;
    },
    get errors(): E {
      return touched ? errors : ({} as E);
    },
    get isValid() {
      return isValid;
    },
    get isDirty() {
      return isDirty;
    },
    get touched() {
      return touched;
    },
    touch() {
      touched = true;
    },
    reset(next?: T) {
      const v = next ?? opts.initial();
      values = v;
      baseline = fingerprint(v);
      touched = false;
    },
    syncInitial() {
      baseline = fingerprint(values);
    }
  };
}
