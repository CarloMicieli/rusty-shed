<script lang="ts">
  import Wrench from '@lucide/svelte/icons/wrench';
  import type { CollectionItemView } from '#lib/bindings.ts';
  import * as m from '#lib/paraglide/messages.js';
  import { Button } from '#lib/components/ui/button/index.ts';
  import { categoryLabel, controlLabel } from '#lib/utils/enum-options.ts';
  import { regionalManager } from '#lib/state/regional.svelte.ts';
  import ModelThumbnail from '#lib/components/ModelThumbnail.svelte';
  import { collectionItemToCardData } from '../utils/cardDataMapper';
  import { isOwnedItem } from '#lib/utils/collection-item.ts';
  import DeleteModelButton from './DeleteModelButton.svelte';
  import { itemCompanies, itemStatusLabel } from '../utils/item-status';

  interface Props {
    item: CollectionItemView;
    onOpen: (item: CollectionItemView) => void;
    /** Receives the id of the owned vehicle to service */
    onLogMaintenance?: (ownedRollingStockId: string) => void;
    onDelete: (item: CollectionItemView) => void;
  }

  const { item, onOpen, onLogMaintenance, onDelete }: Props = $props();

  const model = $derived(item.railwayModel);
  const vehicle = $derived(item.rollingStocks[0]);
  const price = $derived(collectionItemToCardData(item).price);
  const canService = $derived(vehicle !== undefined && isOwnedItem(item));

  const details = $derived(
    [
      { label: m.collection_filter_status(), value: itemStatusLabel(item) },
      { label: m.depot_category(), value: categoryLabel(model.category) },
      { label: m.depot_road_number(), value: vehicle?.roadNumber },
      { label: m.collection_table_company(), value: itemCompanies(item) },
      { label: m.depot_era(), value: model.epoch },
      { label: m.depot_scale(), value: model.scale },
      { label: m.depot_livery(), value: vehicle?.livery },
      { label: m.model_detail_control(), value: controlLabel(vehicle?.control) },
      {
        label: m.collection_item_price(),
        value: price ? regionalManager.formatCurrencyWith(price.amount, price.currency) : null
      },
      { label: m.collection_item_added_date(), value: regionalManager.formatDate(item.addedDate) }
    ].filter((detail) => Boolean(detail.value))
  );
</script>

<aside
  aria-label={m.collection_panel_aria()}
  class="flex max-h-[calc(100dvh-6rem)] flex-col gap-4 overflow-y-auto rounded-lg bg-card p-4"
>
  <ModelThumbnail
    modelId={model.railwayModelId}
    class="aspect-video h-auto w-full shrink-0 rounded-md"
  />
  <div>
    <p class="text-lg leading-snug font-semibold wrap-anywhere text-foreground">
      {model.description}
    </p>
    <p class="text-sm text-muted-foreground">
      {model.manufacturer}
      <span class="font-mono">{model.productCode}</span>
    </p>
  </div>
  <div class="flex flex-wrap gap-2">
    <Button class="flex-1" onclick={() => onOpen(item)}>{m.collection_panel_open()}</Button>
    {#if canService && onLogMaintenance}
      <Button variant="outline" class="flex-1" onclick={() => onLogMaintenance(vehicle.id)}>
        <Wrench aria-hidden="true" />
        {m.collection_panel_log_service()}
      </Button>
    {/if}
  </div>
  <dl class="divide-y divide-border border-y border-border text-sm">
    {#each details as detail (detail.label)}
      <div class="flex justify-between gap-4 py-2">
        <dt class="text-muted-foreground">{detail.label}</dt>
        <dd class="text-right text-foreground">{detail.value}</dd>
      </div>
    {/each}
  </dl>
  <!-- A sold model stays in the collection as a record of the sale -->
  {#if item.removedDate == null}
    <DeleteModelButton {item} {onDelete} class="shrink-0 self-start" />
  {/if}
</aside>
