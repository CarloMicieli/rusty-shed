<script lang="ts">
  import Plus from '@lucide/svelte/icons/plus';
  import TrainTrack from '@lucide/svelte/icons/train-track';
  import { Button } from '#lib/components/index.ts';
  import type { TrackInventoryItemView, TrackProductView } from '#lib/bindings.ts';
  import { DrawerFooter, DrawerHeader, DrawerShell } from '#lib/components/drawer/index.ts';
  import {
    ProductImage,
    ProductMaker,
    PurchaseHistory,
    type PurchaseRow
  } from '#lib/features/accessories/index.ts';
  import * as m from '#lib/paraglide/messages.js';
  import { trackTitle } from '../utils/track-items';
  import TrackQuantities, { type SaveQuantities } from './TrackQuantities.svelte';
  import TrackSpecTiles from './TrackSpecTiles.svelte';

  interface Props {
    /** The product to show; the drawer is closed without one */
    product: TrackProductView | null;
    /** Its quantities; missing when it is only known from its purchases */
    item?: TrackInventoryItemView;
    /** The purchases of this product only */
    purchases: PurchaseRow[];
    onClose: () => void;
    onEditProduct: () => void;
    /** Saves the quantities of the item, of which only one may have changed */
    onSaveQuantities: SaveQuantities;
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
    onSaveQuantities,
    onAddPurchase,
    onEditPurchase,
    onDeletePurchase
  }: Props = $props();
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
      <ProductMaker
        manufacturerId={product.manufacturer_id}
        manufacturerName={product.manufacturer_name}
        productCode={product.product_code}
      />
      <TrackSpecTiles {product} />
      {#key product.track_id}
        <TrackQuantities {item} onSave={onSaveQuantities} />
      {/key}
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
      submitLabel={m.track_product_edit()}
      onCancel={requestClose}
      onSubmit={onEditProduct}
    />
  {/snippet}
</DrawerShell>
