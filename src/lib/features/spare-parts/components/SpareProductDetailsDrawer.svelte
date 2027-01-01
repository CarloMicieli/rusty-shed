<script lang="ts">
  import Bolt from '@lucide/svelte/icons/bolt';
  import Plus from '@lucide/svelte/icons/plus';
  import { resolve } from '$app/paths';
  import type { SpareProductHistoryView } from '#lib/bindings.ts';
  import { Button } from '#lib/components/index.ts';
  import { DrawerFooter, DrawerHeader, DrawerShell } from '#lib/components/drawer/index.ts';
  import { PurchaseHistory } from '#lib/features/accessories/index.ts';
  import { regionalManager } from '#lib/state/regional.svelte.ts';
  import * as m from '#lib/paraglide/messages.js';
  import { sparePartTypeLabel } from '../utils/spare-parts';

  interface Props {
    /** The product to show; the drawer is closed without one */
    history: SpareProductHistoryView | null;
    onClose: () => void;
    onEditProduct: () => void;
    onAddPurchase: () => void;
    onEditPurchase: (id: string) => void;
    onDeletePurchase: (id: string) => void;
  }

  const {
    history,
    onClose,
    onEditProduct,
    onAddPurchase,
    onEditPurchase,
    onDeletePurchase
  }: Props = $props();

  const headingId = $props.id();
  const product = $derived(history?.product ?? null);
  const facts = $derived(
    product
      ? [
          [m.scenery_manufacturer(), product.manufacturerName],
          ...(product.productCode ? [[m.scenery_product_code(), product.productCode]] : []),
          [m.spare_parts_type(), sparePartTypeLabel(product.partType)],
          [m.spare_parts_package_size(), String(product.packageSize)],
          [m.scenery_stock(), String(product.stock)]
        ]
      : []
  );
</script>

<DrawerShell open={history !== null} {onClose} labelledby="spare-details-title">
  {#snippet header({ requestClose })}
    <DrawerHeader
      id="spare-details-title"
      title={product?.name ?? ''}
      icon={Bolt}
      onClose={requestClose}
    />
  {/snippet}

  {#if history && product}
    <div class="space-y-6">
      <dl class="grid gap-4 sm:grid-cols-2">
        {#each facts as [label, value] (label)}
          <div>
            <dt class="text-sm text-muted-foreground">{label}</dt>
            <dd class="wrap-anywhere">{value}</dd>
          </div>
        {/each}
      </dl>
      {#if product.description}
        <p class="max-w-prose wrap-anywhere whitespace-pre-line">{product.description}</p>
      {/if}
      <PurchaseHistory
        purchases={history.purchases.map((purchase) => ({
          id: purchase.id,
          title: product.name,
          quantity: purchase.quantity,
          date: purchase.purchaseDate,
          sellerName: purchase.sellerName,
          price: purchase.totalPrice
        }))}
        onEdit={onEditPurchase}
        onDelete={onDeletePurchase}
      />
      <Button variant="outline" class="h-11 md:h-9" onclick={onAddPurchase}>
        <Plus size={16} aria-hidden="true" />
        {m.track_inventory_detail_add_purchase()}
      </Button>

      <section aria-labelledby={headingId}>
        <h2 id={headingId} class="mb-2 text-xl font-semibold">{m.spare_parts_movements()}</h2>
        {#if history.movements.length === 0}
          <p class="text-muted-foreground">{m.spare_parts_movements_empty()}</p>
        {:else}
          <ul class="divide-y divide-border border-y border-border text-sm">
            {#each history.movements as movement (movement.id)}
              <li class="flex items-center gap-4 py-3">
                <div class="min-w-0 flex-1">
                  {#if movement.maintenanceCardId}
                    <a
                      class="text-base font-medium text-foreground underline decoration-border underline-offset-4 outline-none focus-visible:ring-2 focus-visible:ring-ring"
                      href={resolve(
                        `maintenance/${encodeURIComponent(movement.maintenanceCardId)}`
                      )}
                    >
                      {m.spare_parts_movement_maintenance()}
                    </a>
                  {:else}
                    <p class="text-base font-medium text-foreground">
                      {movement.kind === 'PURCHASE'
                        ? m.spare_parts_movement_purchase()
                        : m.spare_parts_movement_maintenance()}
                    </p>
                  {/if}
                  <time datetime={movement.date} class="block text-muted-foreground">
                    {regionalManager.formatDate(movement.date)}
                  </time>
                </div>
                <span class="font-mono text-base font-medium text-foreground tabular-nums">
                  {movement.quantity > 0 ? '+' : '−'}{Math.abs(movement.quantity)}
                </span>
              </li>
            {/each}
          </ul>
        {/if}
      </section>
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
