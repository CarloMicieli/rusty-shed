<script lang="ts">
  import { resolve } from '$app/paths';
  import type { CollectionItemView } from '#lib/bindings.ts';
  import ModelThumbnail from '#lib/components/ModelThumbnail.svelte';
  import { regionalManager } from '#lib/state/regional.svelte.ts';
  import { arrivalDate } from '../utils/home-items';

  interface Props {
    items: CollectionItemView[];
  }

  const { items }: Props = $props();
</script>

<!-- Phones swipe through one row that runs to the screen edge; wider screens show them all -->
<ul
  class="-mx-4 flex snap-x scroll-px-4 gap-4 overflow-x-auto px-4 pb-2 md:mx-0 md:grid md:grid-cols-4 md:overflow-visible md:px-0 md:pb-0 lg:max-xl:grid-cols-2"
>
  {#each items as item (item.id)}
    {const model = $derived(item.railwayModel)}
    {const roadNumber = $derived(item.rollingStocks[0]?.roadNumber)}
    <li class="w-56 shrink-0 snap-start md:w-auto">
      <a
        href={resolve(`collection/${item.id.split(':').pop()}`)}
        class="group block rounded-lg outline-none focus-visible:ring-2 focus-visible:ring-ring"
      >
        <ModelThumbnail
          modelId={model.railwayModelId}
          class="mb-3 aspect-[4/3] h-auto w-full rounded-lg"
        />
        <span class="line-clamp-2 font-medium text-foreground group-hover:underline">
          {model.description}
        </span>
        {#if roadNumber}
          <span class="block font-mono text-sm text-foreground">{roadNumber}</span>
        {/if}
        <span class="block text-sm text-muted-foreground">
          {model.manufacturer}
          <span class="font-mono">{model.productCode}</span>
        </span>
        <span class="block text-sm text-muted-foreground">
          {regionalManager.formatDate(arrivalDate(item))}
        </span>
      </a>
    </li>
  {/each}
</ul>
