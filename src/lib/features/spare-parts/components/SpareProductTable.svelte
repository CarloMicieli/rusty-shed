<script lang="ts">
  import Info from '@lucide/svelte/icons/info';
  import Pencil from '@lucide/svelte/icons/pencil';
  import ShoppingCart from '@lucide/svelte/icons/shopping-cart';
  import Trash2 from '@lucide/svelte/icons/trash-2';
  import type { SpareProductView } from '#lib/bindings.ts';
  import ActionMenu from '#lib/components/ActionMenu.svelte';
  import * as m from '#lib/paraglide/messages.js';
  import { sparePartTypeLabel, spareProductMaker } from '../utils/spare-parts';

  interface Props {
    products: SpareProductView[];
    onShow: (product: SpareProductView) => void;
    onAddPurchase: (product: SpareProductView) => void;
    onEdit: (product: SpareProductView) => void;
    onDelete: (product: SpareProductView) => void;
  }

  const { products, onShow, onAddPurchase, onEdit, onDelete }: Props = $props();

  const headClass =
    'border-b border-border px-3 py-2 text-left text-xs font-medium text-muted-foreground';
  const cellClass = 'border-b border-border px-3 py-2 align-middle';
</script>

<!-- Columns follow the space the table gets, not the window, as the sidebar varies -->
<div class="@container w-full">
  <table class="w-full border-separate border-spacing-0 text-sm">
    <thead>
      <tr>
        <th scope="col" class={headClass}>{m.scenery_product()}</th>
        <th scope="col" class="{headClass} hidden @2xl:table-cell">{m.spare_parts_type()}</th>
        <th scope="col" class="{headClass} hidden @2xl:table-cell">
          {m.spare_parts_package_size()}
        </th>
        <th scope="col" class="{headClass} w-24">{m.scenery_stock()}</th>
        <th scope="col" class="{headClass} w-16">
          <span class="sr-only">{m.track_inventory_actions()}</span>
        </th>
      </tr>
    </thead>
    <tbody>
      {#each products as product (product.id)}
        <tr class="hover:bg-muted/50">
          <!-- Long words may break, or they would push the table past a phone screen -->
          <th scope="row" class="{cellClass} text-left font-normal wrap-anywhere">
            <button
              type="button"
              class="min-h-11 cursor-pointer rounded-sm text-left outline-none focus-visible:ring-2 focus-visible:ring-ring md:min-h-9"
              onclick={() => onShow(product)}
            >
              <span class="line-clamp-2 text-base font-medium text-foreground">{product.name}</span>
            </button>
            <span class="line-clamp-1 text-muted-foreground">{spareProductMaker(product)}</span>
          </th>
          <td class="{cellClass} hidden @2xl:table-cell">{sparePartTypeLabel(product.partType)}</td>
          <td class="{cellClass} hidden tabular-nums @2xl:table-cell">{product.packageSize}</td>
          <td class="{cellClass} font-mono text-lg font-semibold text-foreground tabular-nums">
            {product.stock}
          </td>
          <td class="{cellClass} text-right">
            <ActionMenu
              label={`${m.track_inventory_actions()}: ${product.name}`}
              actions={[
                { label: m.scenery_show_details(), icon: Info, onSelect: () => onShow(product) },
                {
                  label: m.track_inventory_detail_add_purchase(),
                  icon: ShoppingCart,
                  onSelect: () => onAddPurchase(product)
                },
                { label: m.scenery_product_edit(), icon: Pencil, onSelect: () => onEdit(product) },
                {
                  label: m.spare_parts_product_delete(),
                  icon: Trash2,
                  destructive: true,
                  onSelect: () => onDelete(product)
                }
              ]}
            />
          </td>
        </tr>
      {/each}
    </tbody>
  </table>
</div>
