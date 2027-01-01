<script lang="ts">
  import Info from '@lucide/svelte/icons/info';
  import Pencil from '@lucide/svelte/icons/pencil';
  import Package from '@lucide/svelte/icons/package';
  import Trash2 from '@lucide/svelte/icons/trash-2';
  import Trees from '@lucide/svelte/icons/trees';
  import type { SceneryInventoryItemView } from '#lib/bindings.ts';
  import ActionMenu from '#lib/components/ActionMenu.svelte';
  import ModelThumbnail from '#lib/components/ModelThumbnail.svelte';
  import * as m from '#lib/paraglide/messages.js';
  import { loadSceneryImage } from '#lib/state/images.ts';
  import { sceneryCategoryLabel } from '../utils/scenery-categories';
  import { sceneryScaleLabel, sceneryTitle } from '../utils/scenery-items';

  interface Props {
    items: SceneryInventoryItemView[];
    onShow: (item: SceneryInventoryItemView) => void;
    onEditProduct: (item: SceneryInventoryItemView) => void;
    onEditQuantity: (item: SceneryInventoryItemView) => void;
    onRemove: (item: SceneryInventoryItemView) => void;
  }

  const { items, onShow, onEditProduct, onEditQuantity, onRemove }: Props = $props();

  const headClass =
    'border-b border-border px-3 py-2 text-left text-xs font-medium text-muted-foreground';
  const cellClass = 'border-b border-border px-3 py-2 align-middle';
  const linkClass =
    'min-h-11 cursor-pointer rounded-sm text-left outline-none focus-visible:ring-2 focus-visible:ring-ring md:min-h-9';
</script>

<!-- Columns follow the space the table gets, not the window, as the sidebar varies -->
<div class="@container w-full">
  <table class="w-full border-separate border-spacing-0 text-sm">
    <thead>
      <tr>
        <th scope="col" class={headClass}>{m.scenery_product()}</th>
        <th scope="col" class="{headClass} hidden @2xl:table-cell">{m.scenery_category()}</th>
        <th scope="col" class="{headClass} hidden @2xl:table-cell">{m.scenery_scale()}</th>
        <th scope="col" class="{headClass} w-24">{m.scenery_stock()}</th>
        <th scope="col" class="{headClass} w-16">
          <span class="sr-only">{m.track_inventory_actions()}</span>
        </th>
      </tr>
    </thead>
    <tbody>
      {#each items as item (item.product.id)}
        {const product = $derived(item.product)}
        {const title = $derived(sceneryTitle(product))}
        {const category = $derived(product.category && sceneryCategoryLabel(product.category))}
        <tr class="hover:bg-muted/50">
          <!-- Long words may break, or they would push the table past a phone screen -->
          <th scope="row" class="{cellClass} text-left font-normal wrap-anywhere">
            <div class="flex items-center gap-3">
              <ModelThumbnail
                modelId={product.id}
                load={loadSceneryImage}
                icon={Trees}
                class="w-11 shrink-0 @md:w-16"
              />
              <div class="min-w-0">
                <button type="button" class={linkClass} onclick={() => onShow(item)}>
                  <span class="line-clamp-2 text-base font-medium text-foreground">{title}</span>
                </button>
                <span class="line-clamp-1 text-muted-foreground">
                  {product.manufacturerName}
                  <span class="font-mono">{product.productCode}</span>
                </span>
                <span class="line-clamp-1 text-muted-foreground @2xl:hidden">
                  {[category, sceneryScaleLabel(product.scale)].filter(Boolean).join(' · ')}
                </span>
              </div>
            </div>
          </th>
          <td class="{cellClass} hidden @2xl:table-cell">{category ?? '—'}</td>
          <td class="{cellClass} hidden @2xl:table-cell">{sceneryScaleLabel(product.scale)}</td>
          <td class={cellClass}>
            <button
              type="button"
              class="{linkClass} font-mono text-lg font-semibold text-foreground tabular-nums underline decoration-border underline-offset-4"
              aria-label={`${m.scenery_quantity_edit()}: ${title}, ${item.quantity}`}
              onclick={() => onEditQuantity(item)}
            >
              {item.quantity}
            </button>
          </td>
          <td class="{cellClass} text-right">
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
  </table>
</div>
