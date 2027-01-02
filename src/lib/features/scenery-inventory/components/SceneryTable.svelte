<script lang="ts">
  import Info from '@lucide/svelte/icons/info';
  import Pencil from '@lucide/svelte/icons/pencil';
  import Package from '@lucide/svelte/icons/package';
  import Trash2 from '@lucide/svelte/icons/trash-2';
  import Trees from '@lucide/svelte/icons/trees';
  import type { SceneryInventoryItemView } from '#lib/bindings.ts';
  import ActionMenu from '#lib/components/ActionMenu.svelte';
  import ModelThumbnail from '#lib/components/ModelThumbnail.svelte';
  import { ProductMaker } from '#lib/features/accessories/index.ts';
  import * as m from '#lib/paraglide/messages.js';
  import { loadSceneryImage } from '#lib/state/images.ts';
  import { sceneryCategoryLabel, type SceneryGroup } from '../utils/scenery-categories';
  import { sceneryScaleLabel, sceneryTitle } from '../utils/scenery-items';

  interface Props {
    groups: SceneryGroup[];
    onShow: (item: SceneryInventoryItemView) => void;
    onEditProduct: (item: SceneryInventoryItemView) => void;
    onEditQuantity: (item: SceneryInventoryItemView) => void;
    onRemove: (item: SceneryInventoryItemView) => void;
  }

  const { groups, onShow, onEditProduct, onEditQuantity, onRemove }: Props = $props();

  const headClass =
    'border-b border-border px-3 py-2 text-left text-xs font-medium text-muted-foreground';
  const cellClass = 'border-b border-border px-3 py-2 align-middle';
  const linkClass =
    'min-h-11 min-w-11 cursor-pointer rounded-sm outline-none focus-visible:ring-2 focus-visible:ring-ring md:min-h-9';
</script>

{#snippet quantity(item: SceneryInventoryItemView, title: string)}
  <button
    type="button"
    class="{linkClass} text-right font-mono text-foreground tabular-nums @2xl:text-left @2xl:text-lg"
    aria-label={`${m.scenery_quantity_edit()}: ${title}, ${item.quantity}`}
    onclick={() => onEditQuantity(item)}
  >
    <span class="text-muted-foreground @2xl:hidden">×</span>
    <span class="font-semibold underline decoration-border underline-offset-4">
      {item.quantity}
    </span>
  </button>
{/snippet}

<!-- Columns follow the space the table gets, not the window, as the sidebar varies -->
<div class="@container w-full">
  <table class="w-full border-separate border-spacing-0 text-sm">
    <thead>
      <tr>
        <th scope="col" class={headClass}>{m.scenery_product()}</th>
        <th scope="col" class="{headClass} hidden @2xl:table-cell">{m.scenery_category()}</th>
        <th scope="col" class="{headClass} hidden @2xl:table-cell">{m.scenery_scale()}</th>
        <th scope="col" class="{headClass} hidden w-24 @2xl:table-cell">{m.scenery_stock()}</th>
        <th scope="col" class="{headClass} w-14 @2xl:w-16">
          <span class="sr-only">{m.track_inventory_actions()}</span>
        </th>
      </tr>
    </thead>
    {#each groups as group (group.id)}
      <tbody>
        <tr>
          <th
            scope="rowgroup"
            colspan="5"
            class="border-b border-border px-3 pt-6 pb-2 text-left text-xl font-semibold"
          >
            {group.label}
            <span class="text-base font-normal text-muted-foreground tabular-nums">
              {group.items.length}
            </span>
          </th>
        </tr>
        {#each group.items as item (item.product.id)}
          {const product = $derived(item.product)}
          {const title = $derived(sceneryTitle(product))}
          {const category = $derived(product.category && sceneryCategoryLabel(product.category))}
          <tr class="hover:bg-muted/50">
            <!-- Takes the space that is left, and cuts what does not fit instead of widening the table -->
            <th
              scope="row"
              class="{cellClass} w-full max-w-0 text-left font-normal wrap-anywhere @2xl:w-auto @2xl:max-w-none"
            >
              <div class="flex items-center gap-3">
                <ModelThumbnail
                  modelId={product.id}
                  load={loadSceneryImage}
                  icon={Trees}
                  class="w-11 shrink-0 @md:w-16"
                />
                <div class="min-w-0 flex-1">
                  <button type="button" class="{linkClass} text-left" onclick={() => onShow(item)}>
                    <span class="line-clamp-2 text-base font-medium text-foreground">{title}</span>
                  </button>
                  <ProductMaker
                    manufacturerId={product.manufacturerId}
                    manufacturerName={product.manufacturerName}
                    productCode={product.productCode}
                  />
                  <div class="flex items-center justify-between gap-2 @2xl:hidden">
                    <span class="line-clamp-1 text-muted-foreground">
                      {[category, sceneryScaleLabel(product.scale, true)]
                        .filter(Boolean)
                        .join(' · ')}
                    </span>
                    <!-- The margins keep the line low around a button that is big enough to touch -->
                    <span class="-my-3 shrink-0">{@render quantity(item, title)}</span>
                  </div>
                </div>
              </div>
            </th>
            <td class="{cellClass} hidden @2xl:table-cell">{category ?? '—'}</td>
            <td class="{cellClass} hidden @2xl:table-cell">{sceneryScaleLabel(product.scale)}</td>
            <td class="{cellClass} hidden @2xl:table-cell">{@render quantity(item, title)}</td>
            <td class="{cellClass} pl-0 text-right @2xl:pl-3">
              <ActionMenu
                label={`${m.track_inventory_actions()}: ${title}`}
                actions={[
                  { label: m.scenery_show_details(), icon: Info, onSelect: () => onShow(item) },
                  {
                    label: m.scenery_product_edit(),
                    icon: Pencil,
                    onSelect: () => onEditProduct(item)
                  },
                  {
                    label: m.scenery_quantity_edit(),
                    icon: Package,
                    onSelect: () => onEditQuantity(item)
                  },
                  {
                    label: m.track_remove_item(),
                    icon: Trash2,
                    destructive: true,
                    onSelect: () => onRemove(item)
                  }
                ]}
              />
            </td>
          </tr>
        {/each}
      </tbody>
    {/each}
  </table>
</div>
