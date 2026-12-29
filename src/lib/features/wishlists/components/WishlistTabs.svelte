<script lang="ts">
  import Pencil from '@lucide/svelte/icons/pencil';
  import Plus from '@lucide/svelte/icons/plus';
  import Star from '@lucide/svelte/icons/star';
  import Trash2 from '@lucide/svelte/icons/trash-2';
  import type { WishlistPreview } from '#lib/bindings.ts';
  import * as m from '#lib/paraglide/messages.js';
  import ActionMenu, { type MenuAction } from '#lib/components/ActionMenu.svelte';
  import { Button } from '#lib/components/ui/button/index.ts';
  import { Input } from '#lib/components/ui/input/index.ts';

  interface Props {
    wishlists: WishlistPreview[];
    activeWishlist: WishlistPreview | null;
    onSelect: (id: string) => void;
    onCreate: () => void;
    onRename: (id: string, name: string) => void;
    onSetDefault: (id: string) => void;
    onDelete: (wishlist: WishlistPreview) => void;
  }

  const { wishlists, activeWishlist, onSelect, onCreate, onRename, onSetDefault, onDelete }: Props =
    $props();

  let renaming = $state<{ id: string; name: string } | null>(null);

  /** Two lists with the same name can't be told apart, e.g. when deleting one */
  const isNameTaken = $derived.by(() => {
    if (!renaming) return false;
    const { id } = renaming;
    const name = renaming.name.trim();
    if (name === wishlists.find((wishlist) => wishlist.id === id)?.name) return false;
    return wishlists.some(
      (wishlist) => wishlist.id !== id && wishlist.name.trim().toLowerCase() === name.toLowerCase()
    );
  });

  const actions = $derived.by((): MenuAction[] => {
    const create = { label: m.wishlists_create_button(), icon: Plus, onSelect: onCreate };
    const list = activeWishlist;
    if (!list) return [create];
    return [
      create,
      {
        label: m.wishlist_header_rename(),
        icon: Pencil,
        onSelect: () => (renaming = { id: list.id, name: list.name })
      },
      ...(list.isDefault
        ? []
        : [
            {
              label: m.wishlist_header_set_default(),
              icon: Star,
              onSelect: () => onSetDefault(list.id)
            }
          ]),
      {
        label: m.wishlist_header_delete_list(),
        icon: Trash2,
        destructive: true,
        onSelect: () => onDelete(list)
      }
    ];
  });

  function submitRename(event: SubmitEvent) {
    event.preventDefault();
    if (!renaming || isNameTaken) return;
    const name = renaming.name.trim();
    const current = wishlists.find((wishlist) => wishlist.id === renaming?.id);
    if (name && current && name !== current.name) onRename(current.id, name);
    renaming = null;
  }
</script>

{#if renaming}
  <form class="flex flex-wrap items-center gap-2" onsubmit={submitRename}>
    <Input
      bind:value={renaming.name}
      class="h-11 min-w-0 flex-1 md:h-9 md:max-w-sm"
      aria-label={m.wishlists_rename_label()}
      aria-invalid={isNameTaken ? 'true' : undefined}
      aria-describedby={isNameTaken ? 'wishlist-name-error' : undefined}
      autofocus
      onkeydown={(e) => {
        if (e.key === 'Escape') renaming = null;
      }}
    />
    <Button type="submit" class="h-11 md:h-9">{m.common_save()}</Button>
    <Button type="button" variant="ghost" class="h-11 md:h-9" onclick={() => (renaming = null)}>
      {m.common_cancel()}
    </Button>
    {#if isNameTaken}
      <p id="wishlist-name-error" class="w-full text-xs text-destructive" role="alert">
        {m.wishlists_name_taken()}
      </p>
    {/if}
  </form>
{:else}
  <div class="flex items-center gap-2">
    <div
      role="group"
      aria-label={m.wishlists_sidebar_title()}
      class="flex min-w-0 flex-1 gap-2 overflow-x-auto p-0.5"
    >
      {#each wishlists as wishlist (wishlist.id)}
        {const active = $derived(wishlist.id === activeWishlist?.id)}
        <button
          type="button"
          aria-pressed={active}
          onclick={() => onSelect(wishlist.id)}
          class={[
            'flex h-11 shrink-0 cursor-pointer items-center gap-2 rounded-md border px-3 text-sm whitespace-nowrap transition-colors outline-none focus-visible:ring-2 focus-visible:ring-ring md:h-9',
            active
              ? 'border-primary bg-primary/15 font-medium text-foreground'
              : 'border-border text-muted-foreground hover:text-foreground'
          ]}
        >
          {#if wishlist.isDefault}
            <Star size={14} aria-hidden="true" />
            <span class="sr-only">{m.wishlist_header_default_badge()}</span>
          {/if}
          {wishlist.name}
          <span class="text-muted-foreground tabular-nums">{wishlist.openCount}</span>
        </button>
      {/each}
    </div>
    <ActionMenu label={m.wishlists_list_actions()} {actions} />
  </div>
{/if}
