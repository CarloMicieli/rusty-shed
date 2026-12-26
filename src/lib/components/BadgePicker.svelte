<script lang="ts">
  /**
   * BadgePicker Component
   *
   * A constrained-selection popover anchored to a trigger element.
   * Clicking the trigger opens a picker panel with a list of options;
   * selecting one calls `onSelect` and closes the panel.
   *
   * @component
   * @example
   * ```svelte
   * <BadgePicker
   *   value="H0"
   *   options={[{ id: 'H0', label: 'H0 (1:87)' }, { id: 'N', label: 'N (1:160)' }]}
   *   onSelect={async (id) => { await commands.updateRailwayModelClassification({...}); }}
   * />
   * ```
   */
  import * as m from '#lib/paraglide/messages.js';
  import { toaster } from '#lib/toaster.ts';
  import Pencil from '@lucide/svelte/icons/pencil';

  interface Option {
    id: string;
    label: string;
  }

  interface Props {
    /** Currently selected display value. */
    value: string;
    /** Available options to pick from. */
    options: Option[];
    /** What the value is, for screen readers. */
    label?: string;
    /** Id of an element that explains the value. */
    describedby?: string;
    /** Shown in place of a missing value. */
    placeholder?: string;
    /** How to show the value once chosen, when shorter than in the list. */
    display?: (id: string) => string;
    /** Something to know before choosing, shown above the options. */
    note?: string;
    /** Called with the selected option id when the user picks a value. */
    onSelect: (id: string) => Promise<void>;
  }

  const { value, options, label, describedby, placeholder, display, note, onSelect }: Props =
    $props();

  let isOpen = $state(false);
  let isSaving = $state(false);
  /** Optimistic selected id/value — reverted if onSelect rejects. */
  let selectedValue = $derived(value);
  let focusedIndex = $state(0);
  let panelTop = $state(0);
  let panelLeft = $state(0);
  let triggerEl = $state<HTMLDivElement | null>(null);
  let listEl = $state<HTMLUListElement | null>(null);

  let displayValue = $derived.by(() => {
    if (display) return display(selectedValue) || (placeholder ?? '');
    if (placeholder && !selectedValue) return placeholder;
    const option = options.find((o) => o.id === selectedValue || o.label === selectedValue);
    return option?.label ?? selectedValue;
  });

  $effect(() => {
    if (isOpen && listEl) {
      listEl.focus();
    }
  });

  function open() {
    if (isSaving) return;
    focusedIndex = options.findIndex((o) => o.id === selectedValue || o.label === selectedValue);
    if (focusedIndex < 0) focusedIndex = 0;
    if (triggerEl) {
      const rect = triggerEl.getBoundingClientRect();
      panelTop = rect.bottom + 4;
      panelLeft = rect.left;
    }
    isOpen = true;
  }

  function close() {
    isOpen = false;
  }

  async function select(id: string) {
    if (isSaving) return;
    const previous = selectedValue;
    selectedValue = id;
    close();
    triggerEl?.focus();
    isSaving = true;
    try {
      await onSelect(id);
    } catch (err) {
      console.error('Failed to save the choice:', err);
      selectedValue = previous;
      toaster.error(m.edit_save_error());
    } finally {
      isSaving = false;
    }
  }

  function handleTriggerKeydown(e: KeyboardEvent) {
    if (e.key === 'Enter' || e.key === ' ') {
      e.preventDefault();
      open();
    }
  }

  function handleListKeydown(e: KeyboardEvent) {
    if (e.key === 'Escape') {
      e.preventDefault();
      close();
      triggerEl?.focus();
    } else if (e.key === 'ArrowDown') {
      e.preventDefault();
      focusedIndex = (focusedIndex + 1) % options.length;
    } else if (e.key === 'ArrowUp') {
      e.preventDefault();
      focusedIndex = (focusedIndex - 1 + options.length) % options.length;
    } else if (e.key === 'Enter') {
      e.preventDefault();
      const opt = options[focusedIndex];
      if (opt) void select(opt.id);
    }
  }

  function handleOutsideClick(e: MouseEvent) {
    if (
      isOpen &&
      triggerEl &&
      !triggerEl.contains(e.target as Node) &&
      listEl &&
      !listEl.contains(e.target as Node)
    ) {
      close();
    }
  }
</script>

<svelte:window onclick={handleOutsideClick} onkeydown={(e) => e.key === 'Escape' && close()} />

<!-- Trigger -->
<div
  bind:this={triggerEl}
  class="group relative inline-flex cursor-pointer items-center gap-1 rounded px-1.5 py-0.5 transition-colors outline-none hover:bg-primary/15 focus-visible:ring-2 focus-visible:ring-ring"
  role="button"
  tabindex="0"
  aria-label={label && `${label}: ${displayValue}`}
  aria-describedby={describedby}
  aria-haspopup="listbox"
  aria-expanded={isOpen}
  onclick={open}
  onkeydown={handleTriggerKeydown}
>
  <span
    class={[
      'text-sm',
      displayValue && displayValue !== placeholder && (selectedValue || display)
        ? 'text-foreground'
        : 'text-muted-foreground italic'
    ]}
  >
    {displayValue}
  </span>
  <Pencil
    size={10}
    class="absolute top-1/2 -right-1.5 -translate-y-1/2 text-muted-foreground opacity-0 transition-opacity duration-150 group-hover:opacity-100"
  />
</div>

<!-- Picker panel: position:fixed so it never affects document flow or scroll containers -->
{#if isOpen}
  <div
    class="fixed z-50 max-w-[13.5rem] min-w-[10rem] overflow-hidden rounded-lg border border-border bg-card shadow-xl"
    style="top: {panelTop}px; left: max(0.5rem, min({panelLeft}px, calc(100vw - 14rem)));"
  >
    <div class="flex items-center justify-between border-b border-border px-2 py-1">
      <span class="text-[10px] font-medium tracking-wider text-muted-foreground uppercase">
        {m.badge_picker_close()}
      </span>
    </div>
    {#if note}
      <p class="border-b border-border px-3 py-1.5 text-xs text-muted-foreground">{note}</p>
    {/if}
    <ul
      bind:this={listEl}
      role="listbox"
      aria-label={label}
      tabindex="-1"
      class="max-h-48 overflow-y-auto py-1 outline-none"
      onkeydown={handleListKeydown}
    >
      {#each options as option, i (option.id)}
        <li
          role="option"
          aria-selected={option.id === selectedValue || option.label === selectedValue}
          class="flex cursor-pointer items-center px-3 py-1.5 text-xs transition-colors
            {option.id === selectedValue || option.label === selectedValue
            ? 'bg-primary/20 text-primary'
            : 'text-foreground'}
            {i === focusedIndex ? 'bg-primary/10' : ''}
            hover:bg-primary/15 hover:text-primary"
          onclick={() => void select(option.id)}
          onkeydown={(e) => {
            if (e.key === 'Enter' || e.key === ' ') {
              e.preventDefault();
              void select(option.id);
            }
          }}
        >
          {option.label}
        </li>
      {/each}
    </ul>
  </div>
{/if}
