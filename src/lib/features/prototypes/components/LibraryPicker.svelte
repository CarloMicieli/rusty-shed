<script lang="ts" generics="T extends { id: string }">
  import { tick, type Component, type Snippet } from 'svelte';
  import Check from '@lucide/svelte/icons/check';
  import Plus from '@lucide/svelte/icons/plus';
  import Search from '@lucide/svelte/icons/search';
  import X from '@lucide/svelte/icons/x';
  import * as Popover from '#lib/components/ui/popover/index.ts';

  interface Props {
    id: string;
    label: string;
    icon: Component<{ size?: number | string; class?: string }>;
    selectedId: string | null;
    /** What the closed picker shows; the placeholder when missing */
    selectedLabel: string | null;
    placeholder: string;
    searchPlaceholder: string;
    noResults: string;
    addLabel: string;
    clearLabel?: string;
    /** The items that match what the user typed */
    find: (query: string) => T[];
    item: Snippet<[T]>;
    onSelect: (item: T) => void;
    /** Adds an item that is not in the list, starting from what the user typed */
    onAdd: (query: string) => void;
    /** Missing when something has to be selected */
    onClear?: () => void;
    required?: boolean;
    disabled?: boolean;
    error?: string;
  }

  const {
    id,
    label,
    icon: Icon,
    selectedId,
    selectedLabel,
    placeholder,
    searchPlaceholder,
    noResults,
    addLabel,
    clearLabel,
    find,
    item,
    onSelect,
    onAdd,
    onClear,
    required = false,
    disabled = false,
    error
  }: Props = $props();

  let query = $state('');
  let open = $state(false);
  let searchInput = $state<HTMLInputElement | null>(null);
  let trigger = $state<HTMLButtonElement | null>(null);

  // The library is long, so it is only listed while it is on screen
  const items = $derived(open ? find(query) : []);

  function handleOpenChange(isOpen: boolean) {
    query = '';
    if (isOpen) void tick().then(() => searchInput?.focus());
  }

  function select(choice: T) {
    open = false;
    onSelect(choice);
  }

  function add() {
    const typed = query.trim();
    open = false;
    onAdd(typed);
  }
</script>

<div class="space-y-1">
  <label for={id} class="text-[10px] font-bold text-muted-foreground uppercase">
    {label}{required ? ' *' : ''}
  </label>
  <div class="flex items-center gap-2">
    <Popover.Root bind:open onOpenChange={handleOpenChange}>
      <Popover.Trigger
        {id}
        {disabled}
        bind:ref={trigger}
        aria-invalid={error ? 'true' : undefined}
        aria-describedby={error ? `${id}-error` : undefined}
        class="flex h-11 min-w-0 flex-1 items-center gap-2 rounded-sm border border-border bg-background px-3 text-left text-sm transition-colors hover:border-primary/50 focus-visible:ring-1 focus-visible:ring-primary focus-visible:outline-none disabled:cursor-not-allowed disabled:opacity-50 sm:h-10"
      >
        <Icon size={14} class="shrink-0 text-muted-foreground" />
        <span class={['truncate', selectedLabel ? 'text-foreground' : 'text-muted-foreground']}>
          {selectedLabel ?? placeholder}
        </span>
      </Popover.Trigger>

      <Popover.Content
        align="start"
        sideOffset={4}
        style="width: {Math.max(trigger?.offsetWidth ?? 0, 280)}px;"
        class="rounded-sm border border-border bg-card p-0 shadow-lg"
      >
        <div class="flex items-center border-b border-border">
          <Search size={14} class="ml-3 shrink-0 text-muted-foreground" aria-hidden="true" />
          <input
            bind:this={searchInput}
            type="search"
            bind:value={query}
            aria-label={searchPlaceholder}
            placeholder={searchPlaceholder}
            class="h-11 min-w-0 flex-1 bg-transparent px-2 text-sm text-foreground placeholder:text-muted-foreground focus:outline-none sm:h-10"
            onkeydown={(event) => {
              if (event.key !== 'Enter') return;
              // Enter would submit the form behind the list
              event.preventDefault();
              if (items.length === 1) select(items[0]);
            }}
          />
        </div>
        <ul class="max-h-60 overflow-y-auto py-1">
          {#each items as choice (choice.id)}
            <li>
              <button
                type="button"
                aria-pressed={choice.id === selectedId}
                class={[
                  'flex w-full items-start gap-2 px-3 py-2 text-left text-sm hover:bg-primary/10 focus-visible:bg-primary/10 focus-visible:outline-none',
                  choice.id === selectedId && 'bg-primary/15'
                ]}
                onclick={() => select(choice)}
              >
                <span class="mt-0.5 w-3.5 shrink-0" aria-hidden="true">
                  {#if choice.id === selectedId}<Check size={14} class="text-primary" />{/if}
                </span>
                <span class="min-w-0 flex-1">{@render item(choice)}</span>
              </button>
            </li>
          {:else}
            <li class="px-3 py-6 text-center text-sm text-muted-foreground">{noResults}</li>
          {/each}
        </ul>
        <button
          type="button"
          class="flex h-11 w-full items-center gap-2 border-t border-border px-3 text-left text-sm text-[color:var(--primary-text,var(--primary))] hover:bg-primary/10 focus-visible:bg-primary/10 focus-visible:outline-none sm:h-10"
          onclick={add}
        >
          <Plus size={14} aria-hidden="true" />
          <span class="truncate">{addLabel}{query.trim() ? `: ${query.trim()}` : ''}</span>
        </button>
      </Popover.Content>
    </Popover.Root>

    {#if onClear && selectedLabel}
      <button
        type="button"
        onclick={onClear}
        title={clearLabel}
        aria-label={clearLabel}
        {disabled}
        class="flex size-11 shrink-0 items-center justify-center rounded-sm border border-border bg-background text-muted-foreground transition-colors hover:border-destructive/50 hover:text-destructive sm:size-10"
      >
        <X size={14} aria-hidden="true" />
      </button>
    {/if}
  </div>
  {#if error}
    <p id="{id}-error" class="text-xs text-destructive">{error}</p>
  {/if}
</div>
