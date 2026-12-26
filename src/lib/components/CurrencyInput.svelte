<script lang="ts">
  /**
   * CurrencyInput Component
   * A specialized input for monetary values using integer cents.
   *
   * Features:
   * - Two-way binding for 'value' (integer cents)
   * - Free typing (the text is read and formatted only on blur, or read on Enter)
   * - A text that isn't an amount stays in the field with a message, and the value is NaN
   * - Read-only currency symbol suffix
   * - Mobile-friendly numeric keyboard
   * - Svelte 5 Runes ($state, $derived, $props, $bindable)
   */
  import { Input } from '#lib/components/ui/input/index.ts';
  import * as m from '#lib/paraglide/messages.js';
  import { cn } from '#lib/utils.ts';
  import { parseCents } from '#lib/utils/user-input.ts';

  interface Props {
    /**
     * Integer cents amount, bound two-way: null when empty, NaN when the text can't be read.
     * NaN must never be saved, nor be taken for an empty price.
     */
    value: number | null | undefined;
    /** Display value (string representation), bound two-way */
    displayValue?: string;
    /** Currency symbol to display as suffix (e.g., €, $, CHF) */
    symbol: string;
    /** Form label for accessibility */
    label?: string;
    /** Unique identifier */
    id?: string;
    /** Placeholder when empty */
    placeholder?: string;
    /** Disable interaction */
    disabled?: boolean;
    /** Requirement flag */
    required?: boolean;
    /** Additional CSS classes for the container */
    class?: string;
    /** Additional CSS classes for the internal input element */
    inputClass?: string;
    /** Optional change notification */
    onchange?: (value: number | null) => void;
    /** Standard blur event */
    onblur?: (e: FocusEvent & { currentTarget: HTMLInputElement }) => void;
    /** Standard keydown event */
    onkeydown?: (e: KeyboardEvent & { currentTarget: HTMLInputElement }) => void;
    /** Automatically focus on mount */
    autofocus?: boolean;
    /** Set when the amount can be read but is refused, with the id of the message */
    'aria-invalid'?: 'true';
    'aria-describedby'?: string;
  }

  let {
    value = $bindable(null),
    displayValue: bindableDisplayValue = $bindable(''),
    symbol,
    label,
    id,
    placeholder = '0.00',
    disabled = false,
    required = false,
    class: className = '',
    inputClass = '',
    onchange,
    onblur,
    onkeydown,
    autofocus = false,
    'aria-invalid': ariaInvalid,
    'aria-describedby': ariaDescribedby
  }: Props = $props();

  const componentId = $props.id();
  const messageId = `${componentId}-unreadable`;
  const isUnreadable = $derived(Number.isNaN(value));

  /**
   * Helper: Format integer cents to decimal string (e.g., 1050 -> "10.50")
   */
  function toDecimalString(cents: number | null | undefined): string {
    if (cents === null || cents === undefined || Number.isNaN(cents)) return '';
    return (cents / 100).toFixed(2);
  }

  // Track the last value we synced from the parent to detect external changes
  let lastSyncedValue = $state(value);

  // Internal display state - what the user actually sees/types in the input
  let displayValue = $state(bindableDisplayValue || toDecimalString(value));

  // Keep internal display string in sync with external value if it changes programmatically
  $effect(() => {
    // Object.is, as NaN is never equal to itself
    if (!Object.is(value, lastSyncedValue)) {
      displayValue = toDecimalString(value);
      lastSyncedValue = value;
    }
  });

  // Sync displayValue back to parent
  $effect(() => {
    bindableDisplayValue = displayValue;
  });

  /**
   * Handle blur event:
   * 1. Finalize the parsed value to integer cents
   * 2. Re-format the display string to ensure 2 decimal places, unless it couldn't be read
   */
  function handleBlur(e: FocusEvent & { currentTarget: HTMLInputElement }) {
    const nextCents = parseCents(displayValue);
    value = nextCents;
    lastSyncedValue = nextCents;
    if (!Number.isNaN(nextCents)) displayValue = toDecimalString(nextCents);
    onchange?.(nextCents);
    onblur?.(e);
  }

  /**
   * Handle input event:
   * Keep the text as it is. Dropping characters here could turn it into another amount.
   */
  function handleInput(e: Event & { currentTarget: HTMLInputElement }) {
    displayValue = e.currentTarget.value;
  }

  /**
   * Handle keydown event:
   * 1. If Enter is pressed, sync the value immediately so handlers (like form submit) have latest data.
   */
  function handleKeyDownInternal(e: KeyboardEvent & { currentTarget: HTMLInputElement }) {
    if (e.key === 'Enter') {
      const nextCents = parseCents(displayValue);
      value = nextCents;
      lastSyncedValue = nextCents;
      onchange?.(nextCents);
    }
    onkeydown?.(e);
  }
</script>

<div class={cn('w-full', className)}>
  <div class="group relative flex w-full items-center">
    <Input
      {id}
      type="text"
      inputmode="decimal"
      value={displayValue}
      oninput={handleInput}
      onblur={handleBlur}
      {placeholder}
      {disabled}
      {required}
      class={cn('pr-12 text-right font-mono', inputClass)}
      aria-label={label}
      aria-invalid={isUnreadable ? 'true' : ariaInvalid}
      aria-describedby={isUnreadable ? messageId : ariaDescribedby}
      onkeydown={handleKeyDownInternal}
      {autofocus}
    />
    <div
      class="pointer-events-none absolute right-3 flex h-full items-center pl-2 text-sm font-medium text-muted-foreground transition-colors group-focus-within:text-foreground"
      aria-hidden="true"
    >
      {symbol}
    </div>
  </div>
  {#if isUnreadable}
    <p id={messageId} class="mt-1 text-xs text-destructive" role="alert">
      {m.input_invalid_amount()}
    </p>
  {/if}
</div>

<style>
  /* Optional: Ensure font-mono looks consistent for numbers across browsers */
  :global(.font-mono) {
    font-variant-numeric: tabular-nums;
  }
</style>
