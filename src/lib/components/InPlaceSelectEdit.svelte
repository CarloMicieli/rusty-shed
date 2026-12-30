<script lang="ts">
  /**
   * InPlaceSelectEdit Component
   *
   * A click-to-edit primitive for select/dropdown fields.
   * Opens a floating overlay panel (not a native <select>) so the dropdown
   * overlays content rather than expanding the container height.
   * Saves immediately on selection, no Save/Cancel buttons needed.
   *
   * @component
   * @example
   * ```svelte
   * <InPlaceSelectEdit
   *   value={item.condition}
   *   displayLabel={conditionLabel(item.condition)}
   *   options={conditionOptions.map(o => ({ value: o, label: conditionLabel(o) }))}
   *   placeholder="Not recorded"
   *   onSave={async (v) => { await commands.updateCondition({ value: v }); }}
   * />
   * ```
   */
  import { autoUpdate, computePosition, flip, offset, shift } from '@floating-ui/dom';
  import * as m from '#lib/paraglide/messages.js';
  import type { CreateOption, SelectOption } from '#lib/types/select-option.ts';
  import { hasOptionNamed, searchOptions } from '#lib/utils/search-options.ts';
  import SelectOptionLabel from './SelectOptionLabel.svelte';

  interface InPlaceSelectEditProps {
    /** Current selected value. */
    value: string;
    /** Label text shown in view mode. */
    displayLabel: string;
    /** Available options. */
    options: SelectOption[];
    /** Puts a search field above the options, for a long list. */
    isSearchable?: boolean;
    /** Lets the user add what was typed in the search field. */
    onCreate?: CreateOption;
    /** Placeholder shown when value is empty. */
    placeholder?: string;
    /** Called with the newly selected value when user picks an option. */
    onSave: (value: string) => Promise<void>;
    /** Additional CSS classes applied to the trigger element. */
    class?: string;
    /** Called when the user opens the picker (for cross-card coordination). */
    onActivate?: () => void;
    /** Called when the user closes the picker (for cross-card coordination). */
    onDeactivate?: () => void;
    /** What the field is called, for the button and its list. The button adds the value. */
    ariaLabel?: string;
  }

  let {
    value,
    displayLabel,
    options,
    isSearchable = false,
    onCreate,
    placeholder,
    onSave,
    class: extraClass = '',
    onActivate,
    onDeactivate,
    ariaLabel
  }: InPlaceSelectEditProps = $props();

  let isOpen = $state(false);
  let isSaving = $state(false);
  let error = $state<string | null>(null);
  let focusedIndex = $state(0);
  let position = $state({ x: 0, y: 0 });

  let triggerEl = $state<HTMLDivElement | null>(null);
  let panelEl = $state<HTMLDivElement | null>(null);
  let listEl = $state<HTMLUListElement | null>(null);
  let searchEl = $state<HTMLInputElement | null>(null);
  let search = $state('');

  const uid = $props.id();
  const shown = $derived(searchOptions(options, search));
  const canCreate = $derived(
    onCreate !== undefined && search.trim() !== '' && !hasOptionNamed(options, search)
  );
  const shownValue = $derived(
    value ? displayLabel : (placeholder ?? m.edit_field_placeholder_empty())
  );
  const optionId = (index: number) => `${uid}-option-${index}`;

  $effect(() => {
    if (isOpen) (searchEl ?? listEl)?.focus();
  });

  // Below the field, or above it when there is no room, also while the page scrolls
  $effect(() => {
    if (!isOpen || !triggerEl || !panelEl) return;
    const [trigger, panel] = [triggerEl, panelEl];
    let isCurrent = true;
    const stop = autoUpdate(trigger, panel, async () => {
      // Hidden in a wide window, where it has no height
      const navigation = document.getElementById('bottom-navigation');
      const padding = { top: 8, left: 8, right: 8, bottom: 8 + (navigation?.offsetHeight ?? 0) };
      const { x, y } = await computePosition(trigger, panel, {
        strategy: 'fixed',
        placement: 'bottom-start',
        middleware: [offset(4), flip({ padding }), shift({ padding })]
      });
      if (isCurrent) position = { x, y };
    });
    return () => {
      isCurrent = false;
      stop();
    };
  });

  // The option reached with the keyboard stays in sight
  $effect(() => {
    if (!isOpen) return;
    document.getElementById(optionId(focusedIndex))?.scrollIntoView?.({ block: 'nearest' });
  });

  function open() {
    if (isSaving) return;
    error = null;
    search = '';
    focusedIndex = options.findIndex((o) => o.value === value);
    if (focusedIndex < 0) focusedIndex = 0;
    isOpen = true;
    onActivate?.();
  }

  function close() {
    isOpen = false;
    onDeactivate?.();
  }

  async function select(newValue: string) {
    if (isSaving) return;
    isSaving = true;
    error = null;
    try {
      await onSave(newValue);
      close();
    } catch {
      error = m.edit_save_error();
    } finally {
      isSaving = false;
    }
  }

  async function create() {
    if (!onCreate || isSaving) return;
    isSaving = true;
    error = null;
    const result = await onCreate(search.trim());
    isSaving = false;
    if (result.ok) await select(result.value);
    else error = result.message;
  }

  function handleTriggerKeydown(e: KeyboardEvent) {
    if (e.key === 'Enter' || e.key === ' ') {
      e.preventDefault();
      open();
    }
  }

  function handleListKeydown(e: KeyboardEvent) {
    if (e.isComposing) return;
    if (e.key === 'Escape') {
      e.preventDefault();
      close();
      triggerEl?.focus();
    } else if (e.key === 'ArrowDown') {
      e.preventDefault();
      focusedIndex = (focusedIndex + 1) % Math.max(shown.length, 1);
    } else if (e.key === 'ArrowUp') {
      e.preventDefault();
      focusedIndex = (focusedIndex - 1 + shown.length) % Math.max(shown.length, 1);
    } else if (e.key === 'Enter') {
      e.preventDefault();
      const opt = shown[focusedIndex];
      if (opt) void select(opt.value);
      else if (canCreate) void create();
    }
  }

  function handleOutsideClick(e: MouseEvent) {
    if (
      isOpen &&
      triggerEl &&
      !triggerEl.contains(e.target as Node) &&
      panelEl &&
      !panelEl.contains(e.target as Node)
    ) {
      close();
    }
  }
</script>

<svelte:window
  onclick={handleOutsideClick}
  onkeydown={(e) => e.key === 'Escape' && isOpen && close()}
/>

<!-- Trigger: always visible, shows current value -->
<div
  bind:this={triggerEl}
  class="group -mx-1 cursor-pointer rounded p-1 transition-colors duration-150 hover:border hover:border-dashed hover:border-primary/40 hover:bg-primary/15 {extraClass}"
  role="button"
  tabindex="0"
  aria-label={ariaLabel ? `${ariaLabel}: ${shownValue}` : undefined}
  aria-haspopup="listbox"
  aria-expanded={isOpen}
  onclick={open}
  onkeydown={handleTriggerKeydown}
>
  {#if value}
    <span class="text-sm text-foreground">{shownValue}</span>
  {:else}
    <span class="text-sm text-muted-foreground italic">
      {shownValue}
    </span>
  {/if}
</div>

<!-- Floating panel: position:fixed so it never affects document flow or container size -->
{#if isOpen}
  <div
    bind:this={panelEl}
    class="fixed z-50 max-w-[13.5rem] min-w-[10rem] overflow-hidden rounded-lg border border-border bg-card shadow-xl"
    style="top: {position.y}px; left: {position.x}px;"
  >
    {#if isSearchable}
      <div class="border-b border-border p-2">
        <input
          bind:this={searchEl}
          bind:value={search}
          type="text"
          role="combobox"
          aria-expanded="true"
          aria-controls="{uid}-list"
          aria-activedescendant={shown.length > 0 ? optionId(focusedIndex) : undefined}
          aria-label={ariaLabel
            ? `${ariaLabel}: ${m.searchable_select_search_placeholder()}`
            : m.searchable_select_search_placeholder()}
          placeholder={onCreate
            ? m.searchable_select_search_or_create_placeholder()
            : m.searchable_select_search_placeholder()}
          class="h-8 w-full rounded-sm border border-border bg-background px-2 text-xs text-foreground placeholder:text-muted-foreground focus:border-primary/60 focus:ring-1 focus:ring-primary focus:outline-none"
          oninput={() => (focusedIndex = 0)}
          onkeydown={handleListKeydown}
        />
      </div>
      {#if shown.length === 0 && !canCreate}
        <p class="px-2 py-3 text-center text-xs text-muted-foreground">
          {options.length > 0 ? m.app_search_no_results() : m.searchable_select_empty()}
        </p>
      {/if}
    {/if}
    <ul
      bind:this={listEl}
      id="{uid}-list"
      role="listbox"
      aria-label={ariaLabel}
      aria-activedescendant={!isSearchable && shown.length > 0 ? optionId(focusedIndex) : undefined}
      tabindex="-1"
      class="max-h-48 overflow-y-auto py-1 outline-none"
      onkeydown={handleListKeydown}
    >
      {#each shown as option, i (option.value)}
        {#if option.group && option.group !== shown[i - 1]?.group}
          <li
            role="presentation"
            class="px-3 pt-2 pb-1 text-left text-[10px] font-bold text-muted-foreground uppercase"
          >
            {option.group}
          </li>
        {/if}
        <li
          id={optionId(i)}
          role="option"
          aria-selected={option.value === value}
          class="flex cursor-pointer items-center px-3 py-1.5 text-sm transition-colors
            {option.value === value ? 'bg-primary/20 text-primary' : 'text-foreground'}
            {i === focusedIndex ? 'bg-primary/10' : ''}
            hover:bg-primary/15 hover:text-primary"
          onclick={() => void select(option.value)}
          onkeydown={(e) => {
            if (e.key === 'Enter' || e.key === ' ') {
              e.preventDefault();
              void select(option.value);
            }
          }}
        >
          <SelectOptionLabel {option} />
        </li>
      {/each}
    </ul>
    {#if canCreate}
      <button
        type="button"
        class="w-full border-t border-border px-3 py-2 text-left text-sm wrap-anywhere text-primary transition-colors hover:bg-primary/10 disabled:opacity-50"
        disabled={isSaving}
        onclick={() => void create()}
      >
        {m.searchable_select_create({ name: search.trim() })}
      </button>
    {/if}
    {#if error}
      <p class="px-3 pb-1 text-xs text-destructive" role="alert">{error}</p>
    {/if}
  </div>
{/if}
