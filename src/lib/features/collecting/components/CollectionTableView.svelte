<script lang="ts">
  import { goto } from '$app/navigation';
  import { resolve } from '$app/paths';
  import type { CollectionItemView } from '#lib/bindings.ts';
  import * as m from '#lib/paraglide/messages.js';
  import ModelThumbnail from '#lib/components/ModelThumbnail.svelte';
  import SortHeader from '#lib/components/SortHeader.svelte';
  import { regionalManager } from '#lib/state/regional.svelte.ts';
  import { categoryLabel } from '#lib/utils/enum-options.ts';
  import {
    collectionSortLabel,
    type CollectionSort,
    type CollectionSortKey
  } from '../utils/collection-sort';
  import { itemCompanies, itemStatusLabel } from '../utils/item-status';

  interface Props {
    items: CollectionItemView[];
    sort: CollectionSort | null;
    onSort: (key: CollectionSortKey) => void;
  }

  const { items, sort, onSort }: Props = $props();

  const cellClass = 'border-b border-border px-3 py-2 align-middle';
  const itemHref = (item: CollectionItemView) =>
    resolve(`collection/${item.id.split(':').pop() ?? ''}`);

  /** The whole row opens the model; its link already does by itself */
  function openRow(event: MouseEvent, item: CollectionItemView) {
    if (event.target instanceof Element && event.target.closest('a')) return;
    void goto(itemHref(item));
  }
</script>

{#snippet header(key: CollectionSortKey, className = '')}
  <SortHeader {key} label={collectionSortLabel(key)} {sort} {onSort} class={className} />
{/snippet}

<!-- Columns follow the space the table gets, not the window, as the sidebar varies -->
<div class="@container w-full">
  <table class="w-full border-separate border-spacing-0 text-sm">
    <thead>
      <tr>
        <th
          scope="col"
          class="w-22 border-b border-border px-3 text-left text-xs font-medium text-muted-foreground"
        >
          {m.collection_table_photo()}
        </th>
        {@render header('model')}
        {@render header('category', 'hidden @3xl:table-cell')}
        {@render header('company', 'hidden @2xl:table-cell')}
        {@render header('epoch', 'hidden @xl:table-cell')}
        {@render header('scale', 'hidden @xl:table-cell')}
        {@render header('addedDate', 'hidden @4xl:table-cell')}
        {@render header('status')}
      </tr>
    </thead>
    <tbody>
      {#each items as item (item.id)}
        {const model = $derived(item.railwayModel)}
        <tr class="cursor-pointer hover:bg-muted/50" onclick={(event) => openRow(event, item)}>
          <td class={cellClass}><ModelThumbnail modelId={model.railwayModelId} /></td>
          <!-- Long words may break, or they would push the table past a phone screen -->
          <th scope="row" class="{cellClass} text-left font-normal wrap-anywhere">
            <a
              href={itemHref(item)}
              class="line-clamp-1 rounded-sm font-medium text-foreground outline-none focus-visible:ring-2 focus-visible:ring-ring"
            >
              {model.description}
            </a>
            <span class="block text-xs text-muted-foreground">
              {model.manufacturer}
              <span class="font-mono">{model.productCode}</span>
            </span>
          </th>
          <td class="{cellClass} hidden @3xl:table-cell">{categoryLabel(model.category)}</td>
          <td class="{cellClass} hidden @2xl:table-cell">{itemCompanies(item) || '—'}</td>
          <td class="{cellClass} hidden @xl:table-cell">{model.epoch}</td>
          <td class="{cellClass} hidden @xl:table-cell">{model.scale}</td>
          <td class="{cellClass} hidden whitespace-nowrap @4xl:table-cell">
            {regionalManager.formatDate(item.addedDate)}
          </td>
          <td class="{cellClass} whitespace-nowrap">{itemStatusLabel(item)}</td>
        </tr>
      {/each}
    </tbody>
  </table>
</div>
