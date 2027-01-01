<script lang="ts">
  import Pencil from '@lucide/svelte/icons/pencil';
  import Plus from '@lucide/svelte/icons/plus';
  import Trash2 from '@lucide/svelte/icons/trash-2';
  import ActionMenu from '#lib/components/ActionMenu.svelte';
  import * as m from '#lib/paraglide/messages.js';

  interface Inventory {
    id: string;
    name: string;
    /** Units in stock */
    quantity: number;
  }

  interface Props {
    inventories: Inventory[];
    activeId: string | null;
    onSelect: (id: string) => void;
    onCreate: () => void;
    onRename: () => void;
    onDelete: () => void;
  }

  const { inventories, activeId, onSelect, onCreate, onRename, onDelete }: Props = $props();
</script>

<!-- A single inventory needs no tabs: the menu is there to add another one -->
<div class="flex items-center gap-2">
  {#if inventories.length > 1}
    <div
      role="group"
      aria-label={m.track_inventory_sidebar_title()}
      class="flex min-w-0 flex-1 gap-2 overflow-x-auto p-0.5"
    >
      {#each inventories as inventory (inventory.id)}
        {const active = $derived(inventory.id === activeId)}
        <button
          type="button"
          aria-pressed={active}
          onclick={() => onSelect(inventory.id)}
          class={[
            'flex h-11 shrink-0 cursor-pointer items-center gap-2 rounded-md border px-3 text-sm whitespace-nowrap transition-colors outline-none focus-visible:ring-2 focus-visible:ring-ring md:h-9',
            active
              ? 'border-primary bg-primary/15 font-medium text-foreground'
              : 'border-border text-muted-foreground hover:text-foreground'
          ]}
        >
          {inventory.name}
          <span class="text-muted-foreground tabular-nums">{inventory.quantity}</span>
        </button>
      {/each}
    </div>
  {/if}
  <div class="ml-auto">
    <ActionMenu
      label={m.track_inventory_actions()}
      actions={[
        { label: m.track_inventories_create_button(), icon: Plus, onSelect: onCreate },
        { label: m.track_inventory_rename_button(), icon: Pencil, onSelect: onRename },
        {
          label: m.inventory_delete_action(),
          icon: Trash2,
          destructive: true,
          onSelect: onDelete
        }
      ]}
    />
  </div>
</div>
