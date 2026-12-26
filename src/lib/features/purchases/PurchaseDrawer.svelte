<script lang="ts">
  import { purchaseErrorMessage } from '#lib/services/purchase-errors.ts';
  import { preferredCurrency } from '#lib/utils/preferred-currency.ts';
  import { onMount } from 'svelte';
  import { SvelteSet } from 'svelte/reactivity';
  import Plus from '@lucide/svelte/icons/plus';
  import ShoppingBag from '@lucide/svelte/icons/shopping-bag';
  import { commands } from '#lib/bindings.ts';
  import type { Manufacturer, PowerMethod, Scale, Seller } from '#lib/bindings.ts';
  import { Button } from '#lib/components/index.ts';
  import {
    DrawerFooter,
    DrawerHeader,
    DrawerShell,
    QuickAddShell
  } from '#lib/components/drawer/index.ts';
  import { createDrawerForm } from '#lib/components/drawer/createDrawerForm.svelte.ts';
  import { CreateInventoryDialog, PurchaseLoadingState } from '#lib/features/accessories/index.ts';
  import {
    getPublicationsContext,
    PublicationFormDrawer
  } from '#lib/features/publications/index.ts';
  import QuickAddEntityForm from '#lib/features/quick-add/QuickAddEntityForm.svelte';
  import {
    getSceneryInventoryContext,
    SceneryProductDrawer
  } from '#lib/features/scenery-inventory/index.ts';
  import { regionalManager } from '#lib/features/settings/RegionalManager.svelte.ts';
  import { settingsState } from '#lib/features/settings/SettingsState.svelte.ts';
  import { getSparePartsContext, SpareProductDrawer } from '#lib/features/spare-parts/index.ts';
  import {
    CreateProductDialog,
    getTrackInventoryContext
  } from '#lib/features/track-inventory/index.ts';
  import * as m from '#lib/paraglide/messages.js';
  import {
    itemAmount,
    newPurchaseForm,
    newPurchaseItem,
    purchaseErrors,
    toRecordPurchaseArgs,
    type PurchaseErrors,
    type PurchaseItemForm
  } from '#lib/schemas/purchase-form.ts';
  import { getErrorMessage, normalizeError } from '#lib/services/index.ts';
  import { localeState } from '#lib/stores/locale.svelte.ts';
  import { toaster } from '#lib/toaster.ts';
  import PurchaseItemCard from './components/PurchaseItemCard.svelte';
  import PurchaseSharedFields from './components/PurchaseSharedFields.svelte';
  import { PurchaseOptions } from './PurchaseOptions.svelte';

  interface Props {
    onClose: () => void;
    onSaved: () => void;
  }

  const { onClose, onSaved }: Props = $props();

  type Creating = 'MANUFACTURER' | 'PRODUCT' | 'INVENTORY';

  const publications = getPublicationsContext();
  const options = new PurchaseOptions(
    {
      publications,
      tracks: getTrackInventoryContext(),
      scenery: getSceneryInventoryContext(),
      spareParts: getSparePartsContext()
    },
    localeState.activeLocale
  );
  /** Buying it is what makes it owned */
  const newPublication = { status: 'NONE' } as const;

  const form = createDrawerForm<ReturnType<typeof newPurchaseForm>, PurchaseErrors>({
    initial: () =>
      newPurchaseForm({
        currency: preferredCurrency(),
        scale: (settingsState.settings.favouriteScale as Scale) || '',
        powerMethod: (settingsState.settings.powerMethod as PowerMethod) || ''
      }),
    validate: purchaseErrors
  });
  const expanded = new SvelteSet([form.values.items[0].uid]);

  let isLoading = $state(true);
  let loadFailed = $state(false);
  let isSaving = $state(false);
  let error = $state<string | null>(null);
  /** What is being created on top of this drawer */
  let creating = $state<Creating | null>(null);
  /** The item it is for, still known once the other drawer has closed */
  let createdFor = $state('');
  let sellerOpen = $state(false);
  let quickAddDirty = $state(false);

  const currency = $derived(form.values.currency);
  const total = $derived(form.values.items.reduce((sum, item) => sum + itemAmount(item), 0));
  const takenPublications = $derived(
    form.values.items.filter(({ kind }) => kind === 'PUBLICATION').map(({ productId }) => productId)
  );
  const target = $derived(form.values.items.find(({ uid }) => uid === createdFor));
  const quickAddTarget = $derived.by(() => {
    if (sellerOpen) return 'seller';
    return creating === 'MANUFACTURER' ? 'manufacturer' : null;
  });

  onMount(async () => {
    try {
      await options.load();
    } catch (err) {
      console.error('[Purchases] Failed to load the form:', err);
      loadFailed = true;
      error = m.scenery_error_load_form();
    } finally {
      isLoading = false;
    }
  });

  function create(what: Creating, uid: string) {
    creating = what;
    createdFor = uid;
  }

  function insert(item: PurchaseItemForm, index: number) {
    form.values.items.splice(index, 0, item);
    // The others shrink to a summary, which makes the list easy to check
    expanded.clear();
    expanded.add(item.uid);
  }

  function duplicate(index: number) {
    const source = $state.snapshot(form.values.items[index]);
    const isPublication = source.kind === 'PUBLICATION';
    insert(
      {
        ...source,
        uid: crypto.randomUUID(),
        productCode: '',
        productId: isPublication ? '' : source.productId
      },
      index + 1
    );
  }

  function remove(index: number) {
    const [removed] = form.values.items.splice(index, 1);
    expanded.delete(removed.uid);
  }

  function toggle(uid: string) {
    if (!expanded.delete(uid)) expanded.add(uid);
  }

  /** Chooses the product that was just created */
  async function handleProductCreated(id: string) {
    const item = target;
    if (!item) return;
    try {
      if (item.kind === 'TRACK' || item.kind === 'SCENERY' || item.kind === 'SPARE_PART') {
        await options.reloadProducts(item.kind);
      }
      item.productId = id;
    } catch (err) {
      console.error('[Purchases] Failed to load the products:', err);
      error = m.scenery_error_load_form();
    }
  }

  async function handleCreateInventory(name: string, description: string) {
    const item = target;
    if (item?.kind !== 'TRACK' && item?.kind !== 'SCENERY') return;
    item.inventoryId = await options.createInventory(item.kind, name, description);
  }

  function closeQuickAdd() {
    if (quickAddDirty && !window.confirm(m.quick_add_dirty_discard_confirm())) return;
    sellerOpen = false;
    creating = null;
    quickAddDirty = false;
  }

  function handleQuickAdded({ id, name }: Manufacturer | Seller) {
    if (sellerOpen) {
      options.sellers = [...options.sellers, { id, name }];
      form.values.sellerId = id;
      toaster.success({ title: m.quick_add_seller_success({ name }) });
    } else if (target) {
      options.manufacturers = [...options.manufacturers, { id, name }];
      target.manufacturerId = id;
      toaster.success({ title: m.quick_add_manufacturer_success({ name }) });
    }
    quickAddDirty = false;
    closeQuickAdd();
  }

  async function handleSubmit(event?: SubmitEvent) {
    event?.preventDefault();
    if (isSaving || isLoading || loadFailed) return;
    form.touch();
    error = null;
    if (!form.isValid) {
      for (const path of Object.keys(form.errors)) {
        const [field, index] = path.split('.');
        if (field === 'items' && index) expanded.add(form.values.items[Number(index)].uid);
      }
      return;
    }
    isSaving = true;
    try {
      await commands.recordPurchase(toRecordPurchaseArgs(form.values, localeState.activeLocale));
      toaster.success({ title: m.purchase_saved() });
      onSaved();
      onClose();
    } catch (err) {
      console.error('[Purchases] Failed to save:', err);
      // What was entered stays, so that it can be corrected and saved again
      error = purchaseErrorMessage(
        err,
        m.purchase_error_save({ reason: getErrorMessage(normalizeError(err)) })
      );
    } finally {
      isSaving = false;
    }
  }
</script>

<DrawerShell
  open
  onClose={() => !isSaving && onClose()}
  size="xl"
  hasChanges={form.isDirty}
  dimmed={quickAddTarget !== null}
  labelledby="purchase-drawer-title"
  {error}
>
  {#snippet header({ requestClose })}
    <DrawerHeader
      id="purchase-drawer-title"
      title={m.purchase_add()}
      subtitle={m.purchase_drawer_subtitle()}
      icon={ShoppingBag}
      onClose={requestClose}
      disabled={isSaving}
    />
  {/snippet}

  {#snippet stickyBand()}
    <!-- The fields change the values in place, so there is nothing to put back -->
    <PurchaseSharedFields
      bind:values={() => form.values, () => {}}
      errors={form.errors}
      sellers={options.sellers}
      disabled={isSaving || isLoading || loadFailed}
      onAddSeller={() => (sellerOpen = true)}
    />
  {/snippet}

  {#if isLoading}
    <PurchaseLoadingState />
  {:else if !loadFailed}
    <form class="space-y-3" novalidate onsubmit={handleSubmit}>
      <!-- Lets Enter submit the form, as the footer is outside of it -->
      <button type="submit" class="hidden" aria-hidden="true" tabindex="-1"></button>
      <ol class="space-y-3">
        {#each form.values.items as item, index (item.uid)}
          <PurchaseItemCard
            bind:item={form.values.items[index]}
            {index}
            {options}
            {takenPublications}
            errors={form.errors}
            {currency}
            expanded={expanded.has(item.uid)}
            canRemove={form.values.items.length > 1}
            disabled={isSaving}
            onToggle={() => toggle(item.uid)}
            onDuplicate={() => duplicate(index)}
            onRemove={() => remove(index)}
            onAddManufacturer={() => create('MANUFACTURER', item.uid)}
            onAddProduct={() => create('PRODUCT', item.uid)}
            onAddInventory={() => create('INVENTORY', item.uid)}
          />
        {/each}
      </ol>
      <Button
        type="button"
        variant="outline"
        class="h-11 w-full border-dashed"
        disabled={isSaving}
        onclick={() => insert(newPurchaseItem(), form.values.items.length)}
      >
        <Plus size={16} aria-hidden="true" />
        {m.purchase_add_item()}
      </Button>
    </form>
  {/if}

  {#snippet footer({ requestClose })}
    <DrawerFooter
      cancelLabel={m.common_cancel()}
      submitLabel={isSaving ? m.purchase_saving() : m.purchase_save()}
      onCancel={requestClose}
      onSubmit={() => void handleSubmit()}
      submitting={isSaving}
      disabled={isLoading || loadFailed}
    >
      {#snippet leading()}
        <p class="text-sm text-muted-foreground" aria-live="polite">
          {m.purchase_total()}
          <span class="text-lg font-semibold text-foreground tabular-nums">
            {regionalManager.formatCurrencyWith(total, currency)}
          </span>
        </p>
      {/snippet}
    </DrawerFooter>
  {/snippet}
</DrawerShell>

<PublicationFormDrawer
  bind:open={
    () => creating === 'PRODUCT' && target?.kind === 'PUBLICATION',
    (open) => !open && (creating = null)
  }
  initial={newPublication}
  onSaved={(id) => void handleProductCreated(id)}
/>
<SceneryProductDrawer
  bind:open={
    () => creating === 'PRODUCT' && target?.kind === 'SCENERY', (open) => !open && (creating = null)
  }
  onSaved={(id) => void handleProductCreated(id)}
/>
<SpareProductDrawer
  bind:open={
    () => creating === 'PRODUCT' && target?.kind === 'SPARE_PART',
    (open) => !open && (creating = null)
  }
  onSaved={(id) => void handleProductCreated(id)}
/>
<CreateProductDialog
  bind:open={
    () => creating === 'PRODUCT' && target?.kind === 'TRACK', (open) => !open && (creating = null)
  }
  manufacturers={options.manufacturers}
  onProductCreated={(id) => void handleProductCreated(id)}
/>
<CreateInventoryDialog
  bind:open={() => creating === 'INVENTORY', (open) => !open && (creating = null)}
  title={target?.kind === 'SCENERY'
    ? m.scenery_create_dialog_title()
    : m.track_inventory_create_dialog_title()}
  descriptionPlaceholder={target?.kind === 'SCENERY'
    ? m.scenery_inventory_description_placeholder()
    : m.create_inventory_desc_placeholder()}
  onCreate={handleCreateInventory}
/>

<QuickAddShell
  open={quickAddTarget !== null}
  title={quickAddTarget === 'seller'
    ? m.quick_add_drawer_title_seller()
    : m.quick_add_drawer_title_manufacturer()}
  onDismiss={closeQuickAdd}
>
  {#if quickAddTarget}
    <QuickAddEntityForm
      target={quickAddTarget}
      existingNames={(quickAddTarget === 'seller' ? options.sellers : options.manufacturers).map(
        ({ name }) => name
      )}
      onSuccess={handleQuickAdded}
      onCancel={closeQuickAdd}
      onDirtyChange={(dirty) => (quickAddDirty = dirty)}
    />
  {/if}

  {#snippet footer()}
    <div class="text-xs text-muted-foreground">{m.quick_add_footer_hint()}</div>
  {/snippet}
</QuickAddShell>
