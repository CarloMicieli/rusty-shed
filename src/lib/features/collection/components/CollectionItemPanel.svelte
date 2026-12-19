<script lang="ts">
  import Wrench from '@lucide/svelte/icons/wrench';
  import type { CollectionItemView, Control } from '$lib/bindings';
  import * as m from '$lib/paraglide/messages.js';
  import { Button } from '$lib/components/ui/button';
  import { categoryLabel } from '$lib/utils/enum-options';
  import { regionalManager } from '$lib/features/settings/RegionalManager.svelte';
  import ModelThumbnail from '$lib/components/ModelThumbnail.svelte';
  import { collectionItemToCardData, isSoldItem } from '../utils/cardDataMapper';
  import { itemCompanies, itemStatusLabel } from '../utils/item-status';

  interface Props {
    item: CollectionItemView;
    onOpen: (item: CollectionItemView) => void;
    /** Receives the id of the owned vehicle to service */
    onLogMaintenance?: (ownedRollingStockId: string) => void;
  }

  const { item, onOpen, onLogMaintenance }: Props = $props();

  const model = $derived(item.railwayModel);
  const vehicle = $derived(item.rollingStocks[0]);
  const price = $derived(collectionItemToCardData(item).price);
  const canService = $derived(
    vehicle !== undefined &&
      item.purchaseInfo?.kind !== 'preOrdered' &&
      !isSoldItem(item.purchaseInfo, item.removedDate)
  );

  function controlLabel(control: Control | null | undefined): string | null {
    switch (control) {
      case 'DCC_READY':
        return m.model_detail_control_dcc_ready();
      case 'DCC_FITTED':
        return m.model_detail_control_dcc_fitted();
      case 'DCC_SOUND':
        return m.model_detail_control_dcc_sound();
      case 'NO_DCC':
        return m.model_detail_control_analogue();
      default:
        return null;
    }
  }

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
    <p class="text-lg leading-snug font-semibold text-foreground">{model.description}</p>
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
</aside>
