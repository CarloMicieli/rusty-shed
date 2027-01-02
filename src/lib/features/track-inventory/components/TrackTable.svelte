<script lang="ts">
  import Info from '@lucide/svelte/icons/info';
  import Pencil from '@lucide/svelte/icons/pencil';
  import TrainTrack from '@lucide/svelte/icons/train-track';
  import Trash2 from '@lucide/svelte/icons/trash-2';
  import type { TrackInventoryItemView } from '#lib/bindings.ts';
  import ActionMenu from '#lib/components/ActionMenu.svelte';
  import ModelThumbnail from '#lib/components/ModelThumbnail.svelte';
  import { ProductMaker } from '#lib/features/accessories/index.ts';
  import * as m from '#lib/paraglide/messages.js';
  import { loadTrackImage } from '#lib/state/images.ts';
  import { shortage, trackTitle, trackTypeLabel } from '../utils/track-items';
  import type { TrackGroup } from '../utils/track-items';

  interface Props {
    groups: TrackGroup[];
    onShow: (item: TrackInventoryItemView) => void;
    onEdit: (item: TrackInventoryItemView) => void;
    onRemove: (item: TrackInventoryItemView) => void;
  }

  const { groups, onShow, onEdit, onRemove }: Props = $props();

  const headClass =
    'border-b border-border px-3 py-2 text-left text-xs font-medium text-muted-foreground';
  const cellClass = 'border-b border-border px-3 py-2 align-middle';
</script>

{#snippet quantities(item: TrackInventoryItemView, title: string)}
  <button
    type="button"
    class="min-h-11 min-w-11 cursor-pointer rounded-sm text-right outline-none focus-visible:ring-2 focus-visible:ring-ring md:min-h-9 @2xl:text-left"
    aria-label={`${m.track_edit_quantities()}: ${title}`}
    onclick={() => onEdit(item)}
  >
    <span
      class="font-mono font-semibold text-foreground tabular-nums underline decoration-border underline-offset-4 @2xl:text-lg"
    >
      {item.quantity}{#if item.required > 0}<span class="font-normal text-muted-foreground">
          /{item.required}
        </span>{/if}
    </span>
    {#if shortage(item) > 0}
      <span class="@2xl:hidden" aria-hidden="true">·</span>
      <span class="text-xs font-medium text-[color:var(--primary-text,var(--primary))] @2xl:block">
        {m.track_inventory_item_shortage({ count: shortage(item) })}
      </span>
    {/if}
  </button>
{/snippet}

<!-- Columns follow the space the table gets, not the window, as the sidebar varies -->
<div class="@container w-full">
  <table class="w-full border-separate border-spacing-0 text-sm">
    <thead>
      <tr>
        <th scope="col" class={headClass}>{m.track_piece()}</th>
        <th scope="col" class="{headClass} hidden @2xl:table-cell">{m.track_product_type()}</th>
        <th scope="col" class="{headClass} hidden w-32 @2xl:table-cell">
          {m.track_have_and_need()}
        </th>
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
            colspan="4"
            class="border-b border-border px-3 pt-6 pb-2 text-left text-xl font-semibold"
          >
            {group.id === 'missing' ? m.track_group_missing() : m.track_group_in_stock()}
            <span class="text-base font-normal text-muted-foreground tabular-nums">
              {group.items.length}
            </span>
          </th>
        </tr>
        {#each group.items as item (item.track_id)}
          {const product = $derived(item.track_product)}
          {const title = $derived(trackTitle(product))}
          <tr class="hover:bg-muted/50">
            <!-- Takes the space that is left, and cuts what does not fit instead of widening the table -->
            <th
              scope="row"
              class="{cellClass} w-full max-w-0 text-left font-normal wrap-anywhere @2xl:w-auto @2xl:max-w-none"
            >
              <div class="flex items-center gap-3">
                <ModelThumbnail
                  modelId={item.track_id}
                  load={loadTrackImage}
                  icon={TrainTrack}
                  class="w-11 shrink-0 @md:w-16"
                />
                <div class="min-w-0 flex-1">
                  <button
                    type="button"
                    class="min-h-11 min-w-11 cursor-pointer rounded-sm text-left outline-none focus-visible:ring-2 focus-visible:ring-ring md:min-h-9"
                    onclick={() => onShow(item)}
                  >
                    <span class="line-clamp-2 text-base font-medium text-foreground">
                      {title}
                    </span>
                  </button>
                  {#if product.description}
                    <ProductMaker
                      manufacturerId={product.manufacturer_id}
                      manufacturerName={product.manufacturer_name}
                      productCode={product.product_code}
                    />
                  {/if}
                  <div class="flex items-center justify-between gap-2 @2xl:hidden">
                    <span class="line-clamp-1 text-muted-foreground">
                      {trackTypeLabel(product.track_type)}
                    </span>
                    <!-- The margins keep the line low around a button that is big enough to touch -->
                    <span class="-my-3 shrink-0">{@render quantities(item, title)}</span>
                  </div>
                </div>
              </div>
            </th>
            <td class="{cellClass} hidden @2xl:table-cell">{trackTypeLabel(product.track_type)}</td>
            <td class="{cellClass} hidden @2xl:table-cell">{@render quantities(item, title)}</td>
            <td class="{cellClass} pl-0 text-right @2xl:pl-3">
              <ActionMenu
                label={`${m.track_inventory_actions()}: ${title}`}
                actions={[
                  { label: m.scenery_show_details(), icon: Info, onSelect: () => onShow(item) },
                  {
                    label: m.track_edit_quantities(),
                    icon: Pencil,
                    onSelect: () => onEdit(item)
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
