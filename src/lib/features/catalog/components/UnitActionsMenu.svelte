<script lang="ts">
  import Settings from '@lucide/svelte/icons/settings';
  import Trash2 from '@lucide/svelte/icons/trash-2';
  import ActionMenu, { type MenuAction } from '#lib/components/ActionMenu.svelte';
  import * as AlertDialog from '#lib/components/ui/alert-dialog/index.ts';
  import * as m from '#lib/paraglide/messages.js';
  import type { RollingStock } from '#lib/types/railway-model.ts';

  interface Props {
    unit: RollingStock;
    /** Tells the vehicle from the others, for screen readers */
    name: string;
    /** Left out where a button for it is next to the menu */
    onEditSpecs?: () => void;
    onDelete: (unitId: string) => Promise<void> | void;
    deletePending?: boolean;
  }

  const { unit, name, onEditSpecs, onDelete, deletePending = false }: Props = $props();

  let isConfirming = $state(false);
  let isDeleting = $state(false);
  const isPending = $derived(isDeleting || deletePending);

  const actions = $derived<MenuAction[]>([
    ...(onEditSpecs
      ? [{ label: m.rolling_stock_edit_specs_button(), icon: Settings, onSelect: onEditSpecs }]
      : []),
    {
      label: m.rolling_stock_delete_button(),
      icon: Trash2,
      destructive: true,
      onSelect: () => (isConfirming = true)
    }
  ]);

  async function confirmDelete() {
    if (isPending) return;
    isDeleting = true;
    try {
      await onDelete(unit.id);
      isConfirming = false;
    } finally {
      isDeleting = false;
    }
  }
</script>

<ActionMenu label={m.rolling_stock_more_actions({ name })} {actions} class="size-8 md:size-8" />

<AlertDialog.Root bind:open={isConfirming}>
  <AlertDialog.Content>
    <AlertDialog.Header>
      <AlertDialog.Title>{m.rolling_stock_delete_confirm_title()}</AlertDialog.Title>
      <AlertDialog.Description>
        {m.rolling_stock_delete_confirm_message()}
      </AlertDialog.Description>
    </AlertDialog.Header>
    <AlertDialog.Footer>
      <AlertDialog.Cancel>{m.common_cancel()}</AlertDialog.Cancel>
      <AlertDialog.Action onclick={confirmDelete} disabled={isPending}>
        {isPending ? m.rolling_stock_delete_loading() : m.common_delete()}
      </AlertDialog.Action>
    </AlertDialog.Footer>
  </AlertDialog.Content>
</AlertDialog.Root>
