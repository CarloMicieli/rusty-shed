<script lang="ts">
  import { onMount } from 'svelte';
  import Cpu from '@lucide/svelte/icons/cpu';
  import Microchip from '@lucide/svelte/icons/microchip';
  import ShoppingCart from '@lucide/svelte/icons/shopping-cart';
  import type { DecoderPurchaseView } from '#lib/bindings.ts';
  import { Button, HeaderAction, PageHeader, Skeleton } from '#lib/components/index.ts';
  import EmptyState from '#lib/components/EmptyState.svelte';
  import FilterBar from '#lib/components/filters/FilterBar.svelte';
  import * as AlertDialog from '#lib/components/ui/alert-dialog/index.ts';
  import { Tabs, TabsContent, TabsList, TabsTrigger } from '#lib/components/ui/tabs/index.ts';
  import PurchasesByYear from '#lib/features/accessories/components/PurchasesByYear.svelte';
  import type { PurchaseRow } from '#lib/features/accessories/utils/purchases.ts';
  import DecoderDrawer from '#lib/features/dcc-management/components/DecoderDrawer.svelte';
  import DecoderInventoryTable from '#lib/features/dcc-management/components/DecoderInventoryTable.svelte';
  import DecoderPurchaseDrawer from '#lib/features/dcc-management/components/DecoderPurchaseDrawer.svelte';
  import DigitalRosterTable from '#lib/features/dcc-management/components/DigitalRosterTable.svelte';
  import { DccManagementState } from '#lib/features/dcc-management/DccManagementState.svelte.ts';
  import {
    decoderLabel,
    findAddressOwner,
    type DigitalVehicle
  } from '#lib/features/dcc-management/utils/digital-vehicles.ts';
  import { getGlobalDrawers } from '#lib/state/global-drawers.svelte.ts';
  import * as m from '#lib/paraglide/messages.js';
  import { getErrorMessage } from '#lib/shared/domain/index.ts';
  import { toaster } from '#lib/toaster.ts';

  const roster = new DccManagementState();
  const drawers = getGlobalDrawers();

  /** The open drawer; without a vehicle, the user chooses one in it */
  let drawer = $state.raw<{ vehicle: DigitalVehicle | null } | null>(null);
  /** What to remove from a vehicle, once confirmed */
  let removal = $state.raw<{ vehicle: DigitalVehicle; what: 'address' | 'decoder' } | null>(null);
  let tab = $state('vehicles');
  /** The open purchase form; without a purchase, it records a new one */
  let purchaseDrawer = $state.raw<{ purchase: DecoderPurchaseView | null } | null>(null);
  let purchaseToDelete = $state.raw<DecoderPurchaseView | null>(null);

  const tabs = $derived([
    { value: 'vehicles', label: m.dcc_management_tab_vehicles() },
    { value: 'decoders', label: m.dcc_management_tab_decoders() }
  ]);
  const purchaseRows = $derived(
    roster.purchases.map((purchase): PurchaseRow => ({
      id: purchase.id,
      title: purchaseTitle(purchase),
      quantity: purchase.quantity,
      date: purchase.purchaseDate,
      sellerId: purchase.sellerId,
      sellerName: purchase.sellerName,
      price: purchase.total,
      unitPrice: purchase.unitPrice
    }))
  );

  const duplicates = $derived(
    new Set(
      roster.vehicles
        .filter((vehicle) => findAddressOwner(roster.vehicles, vehicle.address, vehicle.id))
        .map((vehicle) => vehicle.id)
    )
  );

  onMount(() => {
    void roster.load();
    return drawers.onSaved('purchase', () => void roster.load());
  });

  function purchaseTitle({ decoder }: DecoderPurchaseView): string {
    return decoderLabel(decoder.manufacturer, decoder.product_code, decoder.decoder_type);
  }

  const findPurchase = (id: string) => roster.purchases.find((purchase) => purchase.id === id);

  function editPurchase(id: string) {
    const purchase = findPurchase(id);
    if (purchase) purchaseDrawer = { purchase };
  }

  function recordPurchase() {
    drawer = null;
    purchaseDrawer = { purchase: null };
  }

  async function handleDeletePurchase() {
    const purchase = purchaseToDelete;
    purchaseToDelete = null;
    if (!purchase) return;
    // The backend refuses it too, but only here can the reason be told in the user's language
    if (purchase.quantity > roster.availableUnits(purchase.decoder.id)) {
      toaster.error({ title: m.decoder_purchase_in_use() });
      return;
    }
    const result = await roster.deletePurchase(purchase.id);
    if (!result.ok) toaster.error({ title: m.track_purchase_delete_failed() });
  }

  async function handleRemove() {
    const confirmed = removal;
    removal = null;
    if (!confirmed) return;
    const { vehicle, what } = confirmed;
    const result = await (what === 'decoder'
      ? roster.removeDecoder(vehicle)
      : roster.clearAddress(vehicle));
    if (result.ok) {
      const title =
        what === 'decoder'
          ? m.dcc_management_success_removed()
          : m.dcc_management_success_address_removed();
      toaster.success({ title, duration: 3000 });
    } else {
      const title =
        what === 'decoder'
          ? m.dcc_management_error_remove()
          : m.dcc_management_error_remove_address();
      toaster.error({ title });
    }
  }
</script>

<svelte:head>
  <title>{m.dcc_management_title()}</title>
</svelte:head>

<div class="mb-10 flex flex-col">
  <div class="-mx-8 -mt-8 border-b border-border bg-card/50 px-6 py-4 max-lg:hidden">
    <PageHeader
      title={m.dcc_management_title()}
      subtitle={m.app_nav_group_workshop()}
      description={m.dcc_management_subtitle()}
    >
      {#snippet actions()}
        {#if tab === 'decoders'}
          {#if roster.hasLoaded && roster.purchases.length > 0}
            <HeaderAction
              label={m.decoder_purchase_record()}
              icon={ShoppingCart}
              onclick={recordPurchase}
            />
          {/if}
        {:else if !roster.isEmpty && roster.candidates.length > 0}
          <HeaderAction
            label={m.dcc_management_install_decoder()}
            icon={Cpu}
            onclick={() => (drawer = { vehicle: null })}
          />
        {/if}
      {/snippet}
    </PageHeader>
  </div>

  <div class="space-y-4 lg:pt-6">
    {#if roster.error}
      <div
        class="space-y-4 rounded-lg border border-destructive/30 bg-destructive/10 p-8 text-center"
        role="alert"
      >
        <p class="font-semibold text-destructive">{m.dcc_management_error_load()}</p>
        <p class="text-sm text-muted-foreground">{getErrorMessage(roster.error)}</p>
        <Button variant="outline" disabled={roster.isLoading} onclick={() => void roster.load()}>
          {m.maintenance_error_retry()}
        </Button>
      </div>
    {:else if !roster.hasLoaded}
      <div class="space-y-3" role="status" aria-label={m.dcc_management_loading()}>
        {#each { length: 6 }, i (i)}
          <Skeleton class="h-16 w-full" />
        {/each}
      </div>
    {:else}
      <Tabs bind:value={tab} class="gap-4">
        <TabsList
          aria-label={m.dcc_management_title()}
          class="h-auto w-full justify-start gap-2 overflow-x-auto bg-transparent p-0.5"
        >
          {#each tabs as { value, label } (value)}
            <TabsTrigger
              {value}
              class="h-11 flex-none cursor-pointer border-border px-3 text-muted-foreground hover:text-foreground data-[state=active]:border-primary data-[state=active]:bg-primary/15 data-[state=active]:text-foreground data-[state=active]:shadow-none md:h-9"
            >
              {label}
            </TabsTrigger>
          {/each}
        </TabsList>
        <TabsContent value="vehicles" class="space-y-4">
          {#if roster.isEmpty}
            <EmptyState
              icon={Microchip}
              title={m.dcc_management_empty()}
              description={m.dcc_management_empty_message()}
              ctaLabel={roster.candidates.length > 0
                ? m.dcc_management_install_decoder()
                : undefined}
              onCta={() => (drawer = { vehicle: null })}
            />
          {:else}
            <FilterBar
              bind:query={roster.query}
              searchLabel={m.dcc_management_filter_placeholder()}
              groups={roster.filters.groups}
              hasActiveFilters={roster.hasActiveFilters}
              resultCount={roster.resultCount}
              onClear={() => roster.clearFilters()}
              categories={roster.categories.group}
              countLabel={m.depot_result_count({ count: roster.resultCount })}
            />
            {#if roster.summary}
              <div class="space-y-1.5 md:ml-auto md:w-64">
                <p class="text-sm text-muted-foreground">
                  {m.dcc_management_summary({
                    digital: roster.summary.digital_count,
                    total: roster.summary.total_non_dummy
                  })}
                </p>
                <div class="h-1.5 overflow-hidden rounded-full bg-muted" aria-hidden="true">
                  <div
                    class="h-full rounded-full bg-primary"
                    style:width="{roster.summary.percentage}%"
                  ></div>
                </div>
              </div>
            {/if}

            {#if roster.groups.length > 0}
              <DigitalRosterTable
                groups={roster.groups}
                sort={roster.sort}
                onSort={(key) => roster.toggleSort(key)}
                {duplicates}
                onSetUp={(vehicle) => (drawer = { vehicle })}
                onRemove={(vehicle, what) => (removal = { vehicle, what })}
              />
            {:else}
              <div
                class="flex flex-col items-center gap-3 rounded-xl border border-dashed border-border bg-card p-8 text-center"
              >
                <p class="text-lg font-semibold">{m.depot_no_results()}</p>
                <Button variant="outline" onclick={() => roster.clearFilters()}>
                  {m.collection_clear_filters()}
                </Button>
              </div>
            {/if}
          {/if}
        </TabsContent>
        <TabsContent value="decoders" class="space-y-8">
          {#if roster.purchases.length === 0}
            <EmptyState
              icon={Microchip}
              title={m.decoder_stock_empty()}
              description={m.decoder_stock_empty_message()}
              ctaLabel={m.decoder_purchase_record()}
              onCta={recordPurchase}
            />
          {:else}
            <DecoderInventoryTable inventory={roster.inventory} />
            <PurchasesByYear
              purchases={purchaseRows}
              onEdit={editPurchase}
              onDelete={(id) => (purchaseToDelete = findPurchase(id) ?? null)}
            />
          {/if}
        </TabsContent>
      </Tabs>
    {/if}
  </div>
</div>

{#if drawer}
  <DecoderDrawer
    {roster}
    vehicle={drawer.vehicle}
    onClose={() => (drawer = null)}
    onRecordPurchase={recordPurchase}
  />
{/if}

{#if purchaseDrawer}
  <DecoderPurchaseDrawer
    {roster}
    purchase={purchaseDrawer.purchase}
    onClose={() => (purchaseDrawer = null)}
  />
{/if}

{#if purchaseToDelete}
  <AlertDialog.Root open onOpenChange={(open) => !open && (purchaseToDelete = null)}>
    <AlertDialog.Content>
      <AlertDialog.Header>
        <AlertDialog.Title>{m.track_purchase_delete_confirm_title()}</AlertDialog.Title>
        <AlertDialog.Description>
          {m.decoder_purchase_delete_message({
            quantity: purchaseToDelete.quantity,
            item: purchaseTitle(purchaseToDelete)
          })}
        </AlertDialog.Description>
      </AlertDialog.Header>
      <AlertDialog.Footer>
        <AlertDialog.Cancel>{m.common_cancel()}</AlertDialog.Cancel>
        <AlertDialog.Action onclick={() => void handleDeletePurchase()}>
          {m.track_purchase_delete()}
        </AlertDialog.Action>
      </AlertDialog.Footer>
    </AlertDialog.Content>
  </AlertDialog.Root>
{/if}

{#if removal}
  {const { vehicle, what } = $derived(removal)}
  {const texts = $derived({ vehicle: vehicle.title, address: String(vehicle.address) })}
  <AlertDialog.Root open onOpenChange={(open) => !open && (removal = null)}>
    <AlertDialog.Content>
      <AlertDialog.Header>
        <AlertDialog.Title>
          {what === 'decoder'
            ? m.dcc_management_remove_title()
            : m.dcc_management_remove_address_title()}
        </AlertDialog.Title>
        <AlertDialog.Description>
          {#if what === 'address'}
            {m.dcc_management_remove_address_description(texts)}
          {:else}
            {vehicle.address === null
              ? m.dcc_management_remove_description_no_address({ vehicle: vehicle.title })
              : m.dcc_management_remove_description(texts)}
            {#if vehicle.fromStock}{m.dcc_management_removed_to_stock()}{/if}
          {/if}
        </AlertDialog.Description>
      </AlertDialog.Header>
      <AlertDialog.Footer>
        <AlertDialog.Cancel>{m.common_cancel()}</AlertDialog.Cancel>
        <AlertDialog.Action onclick={() => void handleRemove()}>
          {what === 'decoder'
            ? m.dcc_management_remove_decoder()
            : m.dcc_management_remove_address()}
        </AlertDialog.Action>
      </AlertDialog.Footer>
    </AlertDialog.Content>
  </AlertDialog.Root>
{/if}
