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
    /** Facts worth seeing while the rest of the unit is folded away */
    summary?: string[];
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
    summary = [],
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
  <div class="flex items-center justify-between gap-3">
    <div class="min-w-0 space-y-0.5">
      <RollingStockIdentityCluster {unit} {editable} {onSaveRoadNumber} />
      <div class="flex flex-wrap items-center gap-x-1.5 text-sm text-muted-foreground">
        <div class={editable && specLoaded ? '-ml-1.5' : ''}>
          <RollingStockClassificationCluster
            {unit}
            {editable}
            {specLoaded}
            {formState}
            {onSaveCategory}
            {onSaveSubcategory}
          />
        </div>
        {#each summary as fact (fact)}
          <span aria-hidden="true">•</span>
          <span>{fact}</span>
        {/each}
      </div>
    </div>

    <div class="flex shrink-0 items-center justify-end gap-1">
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
