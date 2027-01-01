<script lang="ts">
  import Search from '@lucide/svelte/icons/search';
  import ChevronDown from '@lucide/svelte/icons/chevron-down';
  import Plus from '@lucide/svelte/icons/plus';
  import Check from '@lucide/svelte/icons/check';
  import type { Component, Snippet } from 'svelte';
  import * as Popover from '#lib/components/ui/popover/index.ts';
  import * as m from '#lib/paraglide/messages.js';
  import type { CreateOption, SelectOption } from '#lib/types/select-option.ts';
  import { hasOptionNamed, searchOptions } from '#lib/utils/search-options.ts';
  import { cn } from '#lib/utils.ts';
  import SelectOptionLabel from './SelectOptionLabel.svelte';

  interface Props {
    /** All selectable options */
    options?: SelectOption[];
    /** Currently selected value — two-way bindable */
    value?: string;
    /** Placeholder shown when no value is selected */
    placeholder?: string;
    /** Optional item inserted at the top representing "no selection" */
    emptyOption?: SelectOption;
    /** Disable the trigger and prevent interaction */
    disabled?: boolean;
    /** HTML id applied to the trigger button */
    id?: string;
    /** Optional Lucide icon rendered left of the selected label */
    icon?: Component<{ size?: number | undefined; class?: string | undefined }>;
    /** Optional callback fired when a selection is made */
    onSelect?: (value: string) => void;
    /** Optional custom rendering for each list item */
    item?: Snippet<[SelectOption]>;
    /** Optional custom rendering for the trigger content */
    trigger?: Snippet<[SelectOption | undefined]>;
    /** What the button next to the list does, which an empty list points to */
    addLabel?: string;
    /** Lets the user add what was typed when no option has that name */
    onCreate?: CreateOption;
    /** Classes of the list, such as its layer over a panel */
    contentClass?: string;
    'aria-invalid'?: 'true';
    'aria-describedby'?: string;
  }

  let {
    options = [],
    value = $bindable(''),
    placeholder = m.form_new_model_select_placeholder(),
    emptyOption,
    disabled = false,
    id,
    icon: LeadingIcon,
    onSelect,
    item,
    trigger,
    addLabel,
    onCreate,
    contentClass,
    'aria-invalid': ariaInvalid,
    'aria-describedby': ariaDescribedby
  }: Props = $props();

  let open = $state(false);
  let filter = $state('');
  let triggerRef = $state<HTMLButtonElement | null>(null);
  let searchInputEl = $state<HTMLInputElement | null>(null);
  let contentWidth = $state(240);
  let isCreating = $state(false);
  let createError = $state<string | null>(null);

  // Measure trigger width once the element is available so content can match it
  $effect(() => {
    if (triggerRef) {
      contentWidth = triggerRef.offsetWidth;
    }
  });

  // Focus the search input as soon as the popover opens; clear on close
  $effect(() => {
    if (open) {
      // defer one tick to ensure the input is rendered
      const timer = setTimeout(() => searchInputEl?.focus(), 0);
      // A list that closes at once must not take the focus afterwards
      return () => clearTimeout(timer);
    }
    filter = '';
    createError = null;
  });

  const allOptions: SelectOption[] = $derived(emptyOption ? [emptyOption, ...options] : options);

  const filtered: SelectOption[] = $derived(searchOptions(allOptions, filter));

  const canCreate = $derived(
    onCreate !== undefined && filter.trim() !== '' && !hasOptionNamed(options, filter)
  );

  const selectedOption = $derived(allOptions.find((o) => o.value === value));

  function select(opt: SelectOption) {
    value = opt.value;
    onSelect?.(opt.value);
    open = false;
  }

  async function create() {
    if (!onCreate || isCreating) return;
    isCreating = true;
    createError = null;
    const result = await onCreate(filter.trim());
    isCreating = false;
    if (!result.ok) {
      createError = result.message;
      return;
    }
    value = result.value;
    onSelect?.(result.value);
    open = false;
  }

  /** Enter takes the first match of what was typed, or adds it when there is none */
  function handleSearchKeydown(event: KeyboardEvent) {
    if (event.key !== 'Enter' || event.isComposing) return;
    event.preventDefault();
    if (filter.trim() === '') return;
    if (filtered.length > 0) select(filtered[0]);
    else if (canCreate) void create();
  }
</script>

<Popover.Root bind:open>
  <Popover.Trigger
    {id}
    {disabled}
    bind:ref={triggerRef}
    aria-invalid={ariaInvalid}
    aria-describedby={ariaDescribedby}
    class="flex h-11 w-full items-center justify-between rounded-sm border border-border bg-background px-3 text-sm text-foreground transition-colors
      focus-visible:border-primary/60 focus-visible:ring-1 focus-visible:ring-primary focus-visible:outline-none
      disabled:cursor-not-allowed disabled:opacity-50 aria-invalid:border-destructive sm:h-10
      {open ? 'border-primary/60' : ''}"
  >
    <span class="flex min-w-0 items-center gap-3">
      {#if LeadingIcon}
        <LeadingIcon size={16} class="shrink-0 text-muted-foreground" />
      {/if}
      <span class="truncate {value ? 'text-foreground' : 'text-muted-foreground'}">
        {#if trigger}
          {@render trigger(selectedOption)}
        {:else if selectedOption?.label}
          <SelectOptionLabel option={selectedOption} />
          {#if selectedOption.detail}
            <span class="text-xs text-muted-foreground">{selectedOption.detail}</span>
          {/if}
        {:else}
          {placeholder}
        {/if}
      </span>
    </span>
    <ChevronDown
      size={16}
      class="ml-2 shrink-0 text-muted-foreground transition-transform duration-150 {open
        ? 'rotate-180'
        : ''}"
    />
  </Popover.Trigger>

  <Popover.Content
    align="start"
    sideOffset={4}
    style="width: {contentWidth}px; min-width: min(15rem, calc(100vw - 2rem));"
    class={cn('rounded-sm border-border bg-card p-2 shadow-xl', contentClass)}
  >
    <!-- Filter input -->
    <div class="relative mb-2">
      <Search
        size={13}
        class="pointer-events-none absolute top-1/2 left-2.5 -translate-y-1/2 text-muted-foreground"
      />
      <input
        bind:this={searchInputEl}
        type="text"
        bind:value={filter}
        onkeydown={handleSearchKeydown}
        oninput={() => (createError = null)}
        placeholder={onCreate
          ? m.searchable_select_search_or_create_placeholder()
          : m.searchable_select_search_placeholder()}
        class="h-11 w-full rounded-sm border border-border bg-background pr-3 pl-7 text-xs text-foreground placeholder:text-muted-foreground focus:border-primary/60 focus:ring-1 focus:ring-primary focus:outline-none sm:h-8"
      />
    </div>

    <!-- Options list -->
    <div class="max-h-48 space-y-px overflow-y-auto">
      {#if filtered.length === 0 && !canCreate}
        <p class="px-2 py-3 text-center text-xs text-muted-foreground">
          {#if allOptions.length > 0}
            {m.app_search_no_results()}
          {:else if addLabel}
            {m.searchable_select_empty_add({ action: addLabel })}
          {:else}
            {m.searchable_select_empty()}
          {/if}
        </p>
      {:else}
        {#each filtered as opt, index (opt.value)}
          {#if opt.group && opt.group !== filtered[index - 1]?.group}
            <p class="px-3 pt-2 pb-1 text-[10px] font-bold text-muted-foreground uppercase">
              {opt.group}
            </p>
          {/if}
          <button
            type="button"
            class="flex min-h-11 w-full items-center gap-2 rounded-sm px-3 py-2 text-left text-sm transition-colors hover:bg-primary/10 hover:text-primary sm:min-h-9 {value ===
            opt.value
              ? 'border-primary bg-primary/10 text-primary'
              : 'text-foreground'}"
            onclick={() => select(opt)}
          >
            {#if value === opt.value}
              <Check size={13} class="shrink-0 text-primary" />
            {:else}
              <span class="w-[13px] shrink-0"></span>
            {/if}
            <span class="truncate">
              {#if item}
                {@render item(opt)}
              {:else}
                <SelectOptionLabel option={opt} />
                {#if opt.detail}
                  <span class="block truncate text-xs text-muted-foreground">{opt.detail}</span>
                {/if}
              {/if}
            </span>
          </button>
        {/each}
      {/if}
    </div>

    {#if canCreate}
      <button
        type="button"
        class="mt-1 flex w-full items-center gap-2 rounded-sm border-t border-border px-3 py-2 text-left text-sm text-primary transition-colors hover:bg-primary/10 disabled:opacity-50"
        disabled={isCreating}
        onclick={() => void create()}
      >
        <Plus size={13} class="shrink-0" aria-hidden="true" />
        <span class="min-w-0 wrap-anywhere">
          {m.searchable_select_create({ name: filter.trim() })}
        </span>
      </button>
      {#if createError}
        <p class="px-3 pt-1 text-xs text-destructive" role="alert">{createError}</p>
      {/if}
    {/if}
  </Popover.Content>
</Popover.Root>
