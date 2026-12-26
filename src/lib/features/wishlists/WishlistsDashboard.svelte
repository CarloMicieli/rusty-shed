<script lang="ts">
  import { onMount } from 'svelte';
  import { MediaQuery } from 'svelte/reactivity';
  import { goto } from '$app/navigation';
  import { resolve } from '$app/paths';
  import { page } from '$app/state';
  import Heart from '@lucide/svelte/icons/heart';
  import LayoutGrid from '@lucide/svelte/icons/layout-grid';
  import PackagePlus from '@lucide/svelte/icons/package-plus';
  import Plus from '@lucide/svelte/icons/plus';
  import Rows3 from '@lucide/svelte/icons/rows-3';
  import type { WishlistItem, WishlistPreview } from '#lib/bindings.ts';
  import * as m from '#lib/paraglide/messages.js';
  import DisclosureSection from '#lib/components/DisclosureSection.svelte';
  import EmptyState from '#lib/components/EmptyState.svelte';
  import PageHeader from '#lib/components/PageHeader.svelte';
  import * as AlertDialog from '#lib/components/ui/alert-dialog/index.ts';
  import { Button } from '#lib/components/ui/button/index.ts';
  import { getErrorMessage } from '#lib/shared/domain/index.ts';
  import AddWishlistItemDrawer from './AddWishlistItemDrawer.svelte';
  import MoveModelModal from './components/MoveModelModal.svelte';
  import PurchaseDialog from './components/PurchaseDialog.svelte';
  import WishlistItems from './components/WishlistItems.svelte';
  import WishlistTableView from './components/WishlistTableView.svelte';
  import WishlistTabs from './components/WishlistTabs.svelte';
  import WishlistTotals from './components/WishlistTotals.svelte';
  import { announceChange } from './change-messages';
  import { ItemModel } from './ItemModel.svelte';
  import { getWishlistContext } from './WishlistState.svelte';
  import { groupWishlistItems } from './utils/wishlist-items';

  /** The dialog on screen, if any; only one can be open at a time */
  type OpenDialog =
    | { kind: 'purchase'; item: WishlistItem; name: string }
    | { kind: 'move'; item: WishlistItem }
    | { kind: 'remove'; item: WishlistItem; name: string }
    | { kind: 'deleteList'; wishlist: WishlistPreview };

  interface Props {
    /** A model was bought, and is now in the collection */
    onPurchased?: () => void;
  }

  const { onPurchased }: Props = $props();
  const wishlistState = getWishlistContext();
  // The table needs more width than a phone has, so phones always get the compact rows
  const fitsTable = new MediaQuery('min-width: 768px');

  const wishlists = $derived(wishlistState.wishlists);
  const activeWishlist = $derived(wishlistState.activeWishlist);
  const activeWishlistId = $derived(wishlistState.activeWishlistId);
  const items = $derived(wishlistState.wishlistItems);
  const groups = $derived(groupWishlistItems(items));
  const otherTargets = $derived(wishlists.filter((w) => w.id !== activeWishlistId));

  // The URL only gives the initial view: a shallow `goto` doesn't update `page.url`
  let viewMode = $state<'grid' | 'table'>(
    page.url.searchParams.get('view') === 'table' ? 'table' : 'grid'
  );

  let showAddModelDrawer = $state(false);
  let isSwitching = $state(false);
  let dialog = $state.raw<OpenDialog | null>(null);

  const isLoading = $derived((wishlistState.isLoading || isSwitching) && items.length === 0);

  onMount(async () => {
    await wishlistState.fetchWishlists();
    await selectFallback();
  });

  async function handleSelect(id: string) {
    isSwitching = true;
    try {
      await wishlistState.selectWishlist(id);
    } finally {
      isSwitching = false;
    }
  }

  /** Without a selected list (no default one, or it was just deleted), opens another. */
  async function selectFallback() {
    if (wishlistState.activeWishlistId) return;
    const next = wishlistState.defaultWishlist ?? wishlistState.wishlists[0];
    if (next) await handleSelect(next.id);
  }

  /** First free name in the series "My Wish List (1)", "My Wish List (2)"… */
  function getNextWishlistName(): string {
    const baseName = m.wishlists_default_name();
    const pattern = new RegExp(`^${baseName.replace(/[.*+?^${}()|[\]\\]/g, '\\$&')} \\((\\d+)\\)$`);
    const numbers = wishlists.map((w) => Number(w.name.match(pattern)?.[1] ?? 0));
    return `${baseName} (${Math.max(0, ...numbers) + 1})`;
  }

  async function handleCreate() {
    const name = getNextWishlistName();
    const created = await announceChange(() => wishlistState.createWishlist(name));
    if (created.ok) await handleSelect(created.data.id);
  }

  async function getModelName(item: WishlistItem): Promise<string> {
    const itemModel = new ItemModel();
    await itemModel.load(item.railwayModelId);
    return itemModel.model?.description ?? item.railwayModelId;
  }

  async function openItemDialog(kind: 'purchase' | 'move' | 'remove', itemId: string) {
    const item = items.find((i) => i.id === itemId);
    if (!item) return;
    dialog = kind === 'move' ? { kind, item } : { kind, item, name: await getModelName(item) };
  }

  function closeDialog() {
    dialog = null;
  }

  function handleMove(toId: string) {
    if (dialog?.kind !== 'move' || !activeWishlistId) return;
    const itemId = dialog.item.id;
    const fromId = activeWishlistId;
    void announceChange(() => wishlistState.moveItemToList(itemId, fromId, toId));
    closeDialog();
  }

  async function handleConfirm() {
    const confirmed = dialog;
    closeDialog();
    const listId = activeWishlistId;
    if (confirmed?.kind === 'remove' && listId) {
      await announceChange(() => wishlistState.removeItem(listId, confirmed.item.id));
    } else if (confirmed?.kind === 'deleteList') {
      await announceChange(() => wishlistState.deleteWishlist(confirmed.wishlist.id));
      await selectFallback();
    }
  }

  async function handleRetry() {
    await wishlistState.retry();
    await selectFallback();
  }

  function setViewMode(mode: 'grid' | 'table') {
    if (viewMode === mode) return;
    viewMode = mode;
    const url = new URL(page.url.href);
    url.searchParams.set('view', mode);
    goto(resolve(`wishlists?${url.searchParams.toString()}`), {
      shallow: true,
      replace: true,
      state: page.state
    });
  }
</script>

{#snippet ItemList(list: WishlistItem[])}
  {const handlers = $derived({
    onRemove: (id: string) => void openItemDialog('remove', id),
    onMove: otherTargets.length > 0 ? (id: string) => void openItemDialog('move', id) : undefined,
    onPurchase: (id: string) => void openItemDialog('purchase', id)
  })}
  {#if viewMode === 'table' && fitsTable.current}
    <WishlistTableView items={list} {activeWishlistId} {...handlers} />
  {:else}
    <WishlistItems items={list} wishlistId={activeWishlistId ?? ''} {...handlers} />
  {/if}
{/snippet}

{#snippet ViewButton(mode: 'grid' | 'table', label: string, Icon: typeof LayoutGrid)}
  <button
    type="button"
    class={[
      'flex size-8 cursor-pointer items-center justify-center rounded transition-colors',
      viewMode === mode ? 'bg-muted text-foreground' : 'text-muted-foreground hover:text-foreground'
    ]}
    onclick={() => setViewMode(mode)}
    title={label}
    aria-label={label}
    aria-pressed={viewMode === mode}
  >
    <Icon size={16} />
  </button>
{/snippet}

<svelte:head>
  <title>{m.app_wishlists()}</title>
</svelte:head>

<div class="mb-10 flex flex-col">
  <div
    class="-mx-4 -mt-4 border-b border-border bg-card/50 px-4 py-3 md:px-6 md:py-4 lg:-mx-8 lg:-mt-8"
  >
    <PageHeader
      compact
      title={m.wishlists_title()}
      subtitle={m.wishlists_subtitle()}
      description={m.wishlists_description()}
    >
      {#snippet actions()}
        {#if activeWishlist}
          <Button variant="rusty" class="h-11 md:h-9" onclick={() => (showAddModelDrawer = true)}>
            <Plus size={18} aria-hidden="true" />
            {m.wishlist_add_model_button()}
          </Button>
        {/if}
      {/snippet}
    </PageHeader>
  </div>

  <div class="space-y-4 pt-4 md:pt-6">
    {#if wishlists.length > 0}
      <WishlistTabs
        {wishlists}
        {activeWishlist}
        onSelect={(id) => void handleSelect(id)}
        onCreate={() => void handleCreate()}
        onRename={(id, name) => void announceChange(() => wishlistState.renameWishlist(id, name))}
        onSetDefault={(id) => void announceChange(() => wishlistState.setDefaultWishlist(id))}
        onDelete={(wishlist) => (dialog = { kind: 'deleteList', wishlist })}
      />
    {/if}

    {#if wishlistState.error && !isLoading}
      <div
        class="space-y-4 rounded-lg border border-destructive/30 bg-destructive/10 p-6 text-center"
        role="alert"
      >
        <p class="font-semibold text-destructive">{m.wishlists_error_load()}</p>
        <p class="text-sm text-muted-foreground">{getErrorMessage(wishlistState.error)}</p>
        <Button variant="outline" onclick={() => void handleRetry()}>
          {m.maintenance_error_retry()}
        </Button>
      </div>
    {/if}

    {#if isLoading}
      <div class="grid gap-3 sm:grid-cols-2 sm:gap-4 xl:grid-cols-3">
        {#each Array.from({ length: 8 }, (_, i) => i) as i (i)}
          <div class="h-24 animate-pulse rounded-xl bg-muted sm:h-72"></div>
        {/each}
      </div>
    {:else if activeWishlist}
      <div class="flex min-h-9 items-center justify-between gap-4">
        {#if groups.open.length > 0}
          <WishlistTotals items={groups.open} />
        {/if}
        <div class="ml-auto hidden gap-1 rounded-lg border border-border p-0.5 md:flex">
          {@render ViewButton('grid', m.wishlist_view_grid(), LayoutGrid)}
          {@render ViewButton('table', m.wishlist_view_table(), Rows3)}
        </div>
      </div>

      {#if items.length === 0}
        <!-- After a failed load, nobody knows whether the list is empty -->
        {#if !wishlistState.error}
          <EmptyState
            icon={PackagePlus}
            title={m.wishlists_no_model_title()}
            description={m.wishlists_no_model_description()}
            ctaLabel={m.wishlists_add_model_button()}
            onCta={() => (showAddModelDrawer = true)}
          />
        {/if}
      {:else if groups.open.length === 0}
        <p class="py-6 text-center text-sm text-muted-foreground">{m.wishlists_all_closed()}</p>
      {:else}
        {@render ItemList(groups.open)}
      {/if}

      {#if groups.closed.length > 0}
        <DisclosureSection
          title={m.wishlists_closed_section()}
          summary={String(groups.closed.length)}
          class="border-t border-border pt-2"
        >
          {@render ItemList(groups.closed)}
        </DisclosureSection>
      {/if}
    {:else if wishlists.length === 0 && !wishlistState.error}
      <EmptyState
        icon={Heart}
        title={m.wishlists_empty_title()}
        description={m.wishlists_empty_state()}
        ctaLabel={m.wishlists_create_button()}
        onCta={() => void handleCreate()}
      />
    {/if}
  </div>
</div>

<AddWishlistItemDrawer
  open={showAddModelDrawer}
  preselectedWishlistId={activeWishlistId}
  onClose={() => (showAddModelDrawer = false)}
  onSaved={() => (showAddModelDrawer = false)}
/>

<MoveModelModal
  open={dialog?.kind === 'move'}
  {otherTargets}
  onClose={closeDialog}
  onMove={handleMove}
/>

{#if dialog?.kind === 'purchase' && activeWishlistId}
  <PurchaseDialog
    open
    wishlistId={activeWishlistId}
    wishlistItemId={dialog.item.id}
    itemName={dialog.name}
    initialPriceAmount={dialog.item.desiredPrice ? Number(dialog.item.desiredPrice.amount) : null}
    onClose={closeDialog}
    onSuccess={() => {
      closeDialog();
      onPurchased?.();
    }}
  />
{/if}

{#if dialog?.kind === 'remove' || dialog?.kind === 'deleteList'}
  <AlertDialog.Root open onOpenChange={(open) => !open && closeDialog()}>
    <AlertDialog.Content>
      <AlertDialog.Header>
        {#if dialog.kind === 'remove'}
          <AlertDialog.Title>{m.wishlists_remove_item_confirm_title()}</AlertDialog.Title>
          <AlertDialog.Description>{dialog.name}</AlertDialog.Description>
        {:else}
          <AlertDialog.Title>
            {m.wishlists_delete_list_confirm_title({ name: dialog.wishlist.name })}
          </AlertDialog.Title>
          <AlertDialog.Description>
            {m.wishlists_delete_list_confirm_message({ count: dialog.wishlist.count })}
          </AlertDialog.Description>
        {/if}
      </AlertDialog.Header>
      <AlertDialog.Footer>
        <AlertDialog.Cancel>{m.common_cancel()}</AlertDialog.Cancel>
        <AlertDialog.Action onclick={() => void handleConfirm()}>
          {dialog.kind === 'remove' ? m.wishlists_remove_item_confirm_action() : m.common_delete()}
        </AlertDialog.Action>
      </AlertDialog.Footer>
    </AlertDialog.Content>
  </AlertDialog.Root>
{/if}
