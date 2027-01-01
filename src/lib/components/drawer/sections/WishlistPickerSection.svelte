<script lang="ts">
  import * as m from '#lib/paraglide/messages.js';
  import * as Popover from '#lib/components/ui/popover/index.ts';
  import { DrawerSectionCard } from '#lib/components/drawer/index.ts';
  import type { WishlistPreview } from '#lib/bindings.ts';
  import ChevronDown from '@lucide/svelte/icons/chevron-down';
  import Check from '@lucide/svelte/icons/check';
  import Search from '@lucide/svelte/icons/search';
  import Plus from '@lucide/svelte/icons/plus';
  import { tick } from 'svelte';

  interface Props {
    wishlistId: string;
    newListName?: string;
    wishlists: WishlistPreview[];
    disabled?: boolean;
    disableWishlistSelection?: boolean;
    errors?: {
      wishlistId?: string;
    };
  }

  let {
    wishlistId = $bindable(),
    newListName = $bindable(''),
    wishlists,
    disabled = false,
    disableWishlistSelection = false,
    errors = {}
  }: Props = $props();

  const id = $props.id();

  let open = $state(false);
  let searchQuery = $state('');
  let searchInputEl = $state<HTMLInputElement | null>(null);

  const nameOf = ({ name, isDefault }: WishlistPreview) =>
    isDefault ? m.wishlist_picker_default({ name }) : name;

  const selectedWishlist = $derived(wishlists.find((l) => l.id === wishlistId));

  const filteredWishlists = $derived(
    searchQuery.trim() === ''
      ? wishlists
      : wishlists.filter((l) => l.name.toLowerCase().includes(searchQuery.trim().toLowerCase()))
  );

  const exactMatch = $derived(
    wishlists.some((l) => l.name.toLowerCase() === searchQuery.trim().toLowerCase())
  );

  const showCreateOption = $derived(
    !disableWishlistSelection && searchQuery.trim() !== '' && !exactMatch
  );

  const displayValue = $derived(
    selectedWishlist
      ? nameOf(selectedWishlist)
      : newListName
        ? `${m.wishlist_picker_new_badge()} ${newListName}`
        : ''
  );

  const isTriggerDisabled = $derived(disabled || disableWishlistSelection);

  async function handleOpenChange(value: boolean) {
    open = value;
    if (value) {
      searchQuery = '';
      await tick();
      searchInputEl?.focus();
    }
  }

  function selectExisting(list: WishlistPreview) {
    wishlistId = list.id;
    newListName = '';
    open = false;
    searchQuery = '';
  }

  function createNew() {
    const name = searchQuery.trim();
    if (!name) return;
    newListName = name;
    wishlistId = '';
    open = false;
    searchQuery = '';
  }
</script>

<DrawerSectionCard label={m.wishlist_modal_choose_or_create()}>
  <div class="space-y-1">
    <label for={id} class="text-[10px] font-bold text-muted-foreground uppercase">
      {m.wishlist_picker_label()} *
    </label>
    <Popover.Root bind:open onOpenChange={handleOpenChange}>
      <Popover.Trigger
        {id}
        class="flex h-11 w-full items-center justify-between rounded-sm border border-border bg-background px-3 text-sm text-foreground shadow-sm transition-colors hover:bg-accent/50 focus-visible:ring-1 focus-visible:ring-ring focus-visible:outline-none disabled:cursor-not-allowed disabled:opacity-50 aria-invalid:border-destructive sm:h-10"
        disabled={isTriggerDisabled}
        aria-invalid={errors.wishlistId ? 'true' : undefined}
        aria-describedby={errors.wishlistId ? `${id}-error` : undefined}
      >
        {#if displayValue}
          <span class="truncate font-mono">{displayValue}</span>
        {:else}
          <span class="truncate text-muted-foreground">
            {m.wishlist_picker_search_placeholder()}
          </span>
        {/if}
        <ChevronDown size={14} class="ml-2 shrink-0 text-muted-foreground" />
      </Popover.Trigger>

      <Popover.Content
        class="w-[var(--bits-popover-anchor-width)] p-0"
        align="start"
        sideOffset={4}
      >
        <!-- Search input -->
        <div class="flex items-center gap-2 border-b border-border px-3">
          <Search size={14} class="shrink-0 text-muted-foreground" />
          <input
            bind:this={searchInputEl}
            type="text"
            placeholder={m.wishlist_picker_search_placeholder()}
            bind:value={searchQuery}
            class="h-11 w-full bg-background py-2 text-sm outline-none placeholder:text-muted-foreground sm:h-9"
          />
        </div>

        <!-- List -->
        <div
          class="max-h-52 overflow-y-auto py-1"
          role="listbox"
          aria-label={m.wishlist_modal_select_list()}
        >
          {#each filteredWishlists as list (list.id)}
            <button
              type="button"
              role="option"
              aria-selected={wishlistId === list.id}
              class="flex min-h-11 w-full cursor-pointer items-center gap-2 px-3 py-2 text-left font-mono text-sm hover:bg-accent hover:text-accent-foreground focus-visible:bg-accent focus-visible:outline-none sm:min-h-9"
              onclick={() => selectExisting(list)}
            >
              <Check size={14} class={wishlistId === list.id ? 'text-primary' : 'invisible'} />
              <span class="truncate">
                {nameOf(list)}
              </span>
            </button>
          {/each}

          {#if filteredWishlists.length === 0 && !showCreateOption}
            <p class="px-3 py-2 text-sm text-muted-foreground">
              {m.wishlist_picker_no_results()}
            </p>
          {/if}

          {#snippet createOption()}
            <button
              type="button"
              class="flex min-h-11 w-full cursor-pointer items-center gap-2 border-t border-primary/30 px-3 py-2 text-left font-mono text-sm text-primary hover:bg-primary/10 focus-visible:bg-primary/10 focus-visible:outline-none sm:min-h-9"
              onclick={createNew}
            >
              <Plus size={14} class="shrink-0" />
              <span class="truncate">
                {m.wishlist_picker_create_label()} "{searchQuery.trim()}"
              </span>
            </button>
          {/snippet}

          {#if showCreateOption}
            {@render createOption()}
          {/if}
        </div>
      </Popover.Content>
    </Popover.Root>

    {#if errors.wishlistId}
      <p id="{id}-error" class="text-xs text-destructive">{errors.wishlistId}</p>
    {/if}
  </div>
</DrawerSectionCard>
