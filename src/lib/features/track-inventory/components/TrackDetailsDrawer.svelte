<script lang="ts">
  import Plus from '@lucide/svelte/icons/plus';
  import TrainTrack from '@lucide/svelte/icons/train-track';
  import { Button } from '#lib/components/index.ts';
  import type { TrackInventoryItemView, TrackProductView } from '#lib/bindings.ts';
  import { DrawerFooter, DrawerHeader, DrawerShell } from '#lib/components/drawer/index.ts';
  import {
    ProductImage,
    PurchaseHistory,
    type PurchaseRow
  } from '#lib/features/accessories/index.ts';
  import * as m from '#lib/paraglide/messages.js';
  import { trackCodeLabel, trackLength, trackTitle, trackTypeLabel } from '../utils/track-items';

  interface Props {
    /** The product to show; the drawer is closed without one */
    product: TrackProductView | null;
    /** Its quantities; missing when it is only known from its purchases */
    item?: TrackInventoryItemView;
    /** The purchases of this product only */
    purchases: PurchaseRow[];
    onClose: () => void;
    onEditProduct: () => void;
    onEditQuantities: () => void;
    onAddPurchase: () => void;
    onEditPurchase: (id: string) => void;
    onDeletePurchase: (id: string) => void;
  }

  const {
    product,
    item,
    purchases,
    onClose,
    onEditProduct,
    onEditQuantities,
    onAddPurchase,
    onEditPurchase,
    onDeletePurchase
  }: Props = $props();

  const facts = $derived(
    product
      ? [
          [m.track_product_manufacturer(), product.manufacturer_name],
          [m.track_product_code(), product.product_code],
          [m.track_product_type(), trackTypeLabel(product.track_type)],
          [m.track_product_track_code(), trackCodeLabel(product.track_code)],
          [m.track_have(), String(item?.quantity ?? 0)],
          [m.track_need(), String(item?.required ?? 0)],
          [m.track_product_length(), trackLength(product.length)],
          [m.track_product_radius(), trackLength(product.radius)],
          [m.track_product_roadbed(), product.with_roadbed ? m.boolean_yes() : m.boolean_no()]
        ].filter((fact): fact is [string, string] => Boolean(fact[1]))
      : []
  );
</script>

<DrawerShell open={product !== null} {onClose} labelledby="track-details-title">
  {#snippet header({ requestClose })}
    <DrawerHeader
      id="track-details-title"
      title={product ? trackTitle(product) : ''}
      icon={TrainTrack}
      onClose={requestClose}
    />
  {/snippet}

  {#if product}
    <div class="space-y-6">
      {#key product.track_id}
        <ProductImage image={{ kind: 'track', id: product.track_id }} title={trackTitle(product)} />
      {/key}
      <dl class="grid gap-4 sm:grid-cols-2">
        {#each facts as [label, value] (label)}
          <div>
            <dt class="text-sm text-muted-foreground">{label}</dt>
            <dd class="wrap-anywhere">{value}</dd>
          </div>
        {/each}
      </dl>
      {#if product.details}
        <p class="max-w-prose wrap-anywhere whitespace-pre-line">{product.details}</p>
      {/if}
      <PurchaseHistory {purchases} onEdit={onEditPurchase} onDelete={onDeletePurchase} />
      <Button variant="outline" class="h-11 md:h-9" onclick={onAddPurchase}>
        <Plus size={16} aria-hidden="true" />
        {m.track_inventory_detail_add_purchase()}
      </Button>
    </div>
  {/if}

  {#snippet footer({ requestClose })}
    <DrawerFooter
      cancelLabel={m.common_close()}
      submitLabel={m.track_edit_quantities()}
      onCancel={requestClose}
      onSubmit={onEditQuantities}
      disabled={!item}
    >
      {#snippet leading()}
        <Button type="button" variant="outline" onclick={onEditProduct}>
          {m.track_product_edit()}
        </Button>
      {/snippet}
    </DrawerFooter>
  {/snippet}
</DrawerShell>
