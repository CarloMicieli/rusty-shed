<script lang="ts">
  import type { Snippet } from 'svelte';
  import type { RollingStock } from '$lib/types/railway-model';
  import Settings from '@lucide/svelte/icons/settings';
  import Trash2 from '@lucide/svelte/icons/trash-2';
  import { Button } from '$lib/components/ui/button';
  import * as m from '$lib/paraglide/messages';
  import * as AlertDialog from '$lib/components/ui/alert-dialog';
  import RollingStockIdentityCluster from './RollingStockIdentityCluster.svelte';
  import RollingStockClassificationCluster from './RollingStockClassificationCluster.svelte';
  import type { RollingStockUnitSpecsFormState } from './rolling-stock-unit-specs-form-state';

  interface Props {
    unit: RollingStock;
    editable: boolean;
    formState: RollingStockUnitSpecsFormState | undefined;
    specLoaded: boolean;
    onSaveRoadNumber: (value: string) => Promise<void>;
    onSaveCategory: (category: string) => Promise<void>;
    onSaveSubcategory: (subcategory: string) => Promise<void>;
    onEditSpecs: () => void;
    onDelete?: (unitId: string) => Promise<void> | void;
    deletePending?: boolean;
    extraActions?: Snippet;
  }

  const {
    unit,
    editable,
    formState,
    specLoaded,
    onSaveRoadNumber,
    onSaveCategory,
    onSaveSubcategory,
    onEditSpecs,
    onDelete,
    deletePending = false,
    extraActions
  }: Props = $props();

  let showDeleteDialog = $state(false);
  let confirmDeletePending = $state(false);

  async function handleConfirmDelete() {
    if (!onDelete || confirmDeletePending || deletePending) return;
    confirmDeletePending = true;
    try {
      await onDelete(unit.id);
      showDeleteDialog = false;
    } finally {
      confirmDeletePending = false;
    }
  }
</script>

<div class="@container">
  <div
    class="grid grid-cols-3 items-center gap-x-3 gap-y-1 @max-2xl:grid-cols-[minmax(0,1fr)_auto]"
  >
    <div class="flex min-w-0 items-center">
      <RollingStockIdentityCluster {unit} {editable} {onSaveRoadNumber} />
    </div>

    <div class="flex justify-center @max-2xl:order-last @max-2xl:col-span-2 @max-2xl:justify-start">
      <RollingStockClassificationCluster
        {unit}
        {editable}
        {specLoaded}
        {formState}
        {onSaveCategory}
        {onSaveSubcategory}
      />
    </div>

    <div class="flex items-center justify-end gap-1">
      {#if editable}
        <Button
          variant="ghost"
          size="icon"
          class="size-8 text-muted-foreground hover:text-destructive"
          aria-label={m.rolling_stock_delete_button()}
          disabled={deletePending}
          onclick={(event) => {
            event.stopPropagation();
            showDeleteDialog = true;
          }}
        >
          <Trash2 aria-hidden="true" />
        </Button>
        <Button
          variant="ghost"
          size="sm"
          class="text-muted-foreground"
          aria-label={m.rolling_stock_edit_specs_button()}
          onclick={onEditSpecs}
        >
          <Settings aria-hidden="true" />
          <span class="hidden @md:inline">{m.rolling_stock_edit_specs_button()}</span>
        </Button>
      {/if}
      {@render extraActions?.()}
    </div>
  </div>
</div>

<AlertDialog.Root bind:open={showDeleteDialog}>
  <AlertDialog.Content>
    <AlertDialog.Header>
      <AlertDialog.Title>{m.rolling_stock_delete_confirm_title()}</AlertDialog.Title>
      <AlertDialog.Description>
        {m.rolling_stock_delete_confirm_message()}
      </AlertDialog.Description>
    </AlertDialog.Header>
    <AlertDialog.Footer>
      <AlertDialog.Cancel>{m.common_cancel()}</AlertDialog.Cancel>
      <AlertDialog.Action
        onclick={handleConfirmDelete}
        disabled={confirmDeletePending || deletePending}
      >
        {#if confirmDeletePending || deletePending}
          {m.rolling_stock_delete_loading()}
        {:else}
          {m.common_delete()}
        {/if}
      </AlertDialog.Action>
    </AlertDialog.Footer>
  </AlertDialog.Content>
</AlertDialog.Root>
