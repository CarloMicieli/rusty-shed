<script lang="ts">
  import type { CollectionItemView } from '$lib/bindings';
  import * as m from '$lib/paraglide/messages.js';
  import ModelThumbnail from '$lib/components/ModelThumbnail.svelte';
  import { itemCompanies, itemStatusLabel } from '../utils/item-status';

  interface Props {
    items: CollectionItemView[];
    /** Row shown in the details panel; leave out when clicking a row opens the model */
    selectedId?: string | null;
    onRowClick: (item: CollectionItemView) => void;
    onRowOpen?: (item: CollectionItemView) => void;
  }

  const { items, selectedId, onRowClick, onRowOpen }: Props = $props();

  const headClass =
    'border-b border-border px-3 py-2 text-left text-xs font-medium text-muted-foreground';
  const cellClass = 'border-b border-border px-3 py-2 align-middle';
</script>

<!-- Columns follow the space the table gets, not the window, as the panel and sidebar vary -->
<div class="@container w-full">
  <table class="w-full border-separate border-spacing-0 text-sm">
    <thead>
      <tr>
        <th scope="col" class="{headClass} w-22">{m.collection_table_photo()}</th>
        <th scope="col" class={headClass}>{m.collection_table_model()}</th>
        <th scope="col" class="{headClass} hidden @lg:table-cell">{m.depot_road_number()}</th>
        <th scope="col" class="{headClass} hidden @2xl:table-cell">
          {m.collection_table_company()}
        </th>
        <th scope="col" class="{headClass} hidden @xl:table-cell">{m.depot_era()}</th>
        <th scope="col" class="{headClass} hidden @xl:table-cell">{m.depot_scale()}</th>
        <th scope="col" class={headClass}>{m.collection_filter_status()}</th>
      </tr>
    </thead>
    <tbody>
      {#each items as item (item.id)}
        {@const model = item.railwayModel}
        {@const selected = item.id === selectedId}
        <!-- The button in the row handles the keyboard; its click bubbles up to here -->
        <tr
          class={['cursor-pointer', selected ? 'bg-primary/15' : 'hover:bg-muted/50']}
          onclick={() => onRowClick(item)}
          ondblclick={() => onRowOpen?.(item)}
        >
          <td class={cellClass}><ModelThumbnail modelId={model.railwayModelId} /></td>
          <th scope="row" class="{cellClass} text-left font-normal">
            <button
              type="button"
              class="w-full cursor-pointer rounded-sm text-left"
              aria-pressed={selectedId === undefined ? undefined : selected}
            >
              <span class="line-clamp-2 font-medium text-foreground">{model.description}</span>
              <span class="block text-xs text-muted-foreground">
                {model.manufacturer}
                <span class="font-mono">{model.productCode}</span>
              </span>
            </button>
          </th>
          <td class="{cellClass} hidden font-mono whitespace-nowrap @lg:table-cell">
            {item.rollingStocks[0]?.roadNumber ?? '—'}
          </td>
          <td class="{cellClass} hidden @2xl:table-cell">{itemCompanies(item) || '—'}</td>
          <td class="{cellClass} hidden @xl:table-cell">{model.epoch}</td>
          <td class="{cellClass} hidden @xl:table-cell">{model.scale}</td>
          <td class="{cellClass} whitespace-nowrap">{itemStatusLabel(item)}</td>
        </tr>
      {/each}
    </tbody>
  </table>
</div>
