<script lang="ts">
  import Package from '@lucide/svelte/icons/package';
  import Plus from '@lucide/svelte/icons/plus';
  import type { SceneryProductView } from '#lib/bindings.ts';
  import { Button } from '#lib/components/index.ts';
  import { DrawerFooter, DrawerHeader, DrawerShell } from '#lib/components/drawer/index.ts';
  import {
    ProductImage,
    ProductMaker,
    PurchaseHistory,
    type PurchaseRow
  } from '#lib/features/accessories/index.ts';
  import * as m from '#lib/paraglide/messages.js';
  import { sceneryCategoryLabel } from '../utils/scenery-categories';
  import { sceneryDimensions, sceneryScaleLabel, sceneryTitle } from '../utils/scenery-items';

  interface Props {
    /** The product to show; the drawer is closed without one */
    product: SceneryProductView | null;
    quantity: number;
    /** The purchases of this product only */
    purchases: PurchaseRow[];
    onClose: () => void;
    onEditProduct: () => void;
    onAddPurchase: () => void;
    onEditPurchase: (id: string) => void;
    onDeletePurchase: (id: string) => void;
  }

  const {
    product,
    quantity,
    purchases,
    onClose,
    onEditProduct,
    onAddPurchase,
    onEditPurchase,
    onDeletePurchase
  }: Props = $props();

  const facts = $derived(
    product
      ? [
          [m.scenery_category(), product.category && sceneryCategoryLabel(product.category)],
          [m.scenery_scale(), sceneryScaleLabel(product.scale)],
          [m.scenery_stock(), String(quantity)],
          [m.scenery_dimensions(), sceneryDimensions(product)],
          [m.scenery_delivery_date(), product.deliveryDate]
        ].filter((fact): fact is [string, string] => Boolean(fact[1]))
      : []
  );
</script>

<DrawerShell open={product !== null} {onClose} labelledby="scenery-details-title">
  {#snippet header({ requestClose })}
    <DrawerHeader
      id="scenery-details-title"
      title={product ? sceneryTitle(product) : ''}
      icon={Package}
      onClose={requestClose}
    />
  {/snippet}

  {#if product}
    <div class="space-y-6">
      {#key product.id}
        <ProductImage image={{ kind: 'accessory', id: product.id }} title={sceneryTitle(product)} />
      {/key}
      <ProductMaker
        manufacturerId={product.manufacturerId}
        manufacturerName={product.manufacturerName}
        productCode={product.productCode}
      />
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
      submitLabel={m.scenery_product_edit()}
      onCancel={requestClose}
      onSubmit={onEditProduct}
    />
  {/snippet}
</DrawerShell>
