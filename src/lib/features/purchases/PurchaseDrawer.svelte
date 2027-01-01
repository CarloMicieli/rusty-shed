<script lang="ts">
  import { purchaseFailureMessage } from '#lib/services/purchase-errors.ts';
  import type { CreateManufacturer } from '#lib/utils/favourite-options.ts';
  import { preferredCurrency } from '#lib/utils/preferred-currency.ts';
  import { onMount } from 'svelte';
  import { SvelteMap, SvelteSet } from 'svelte/reactivity';
  import Plus from '@lucide/svelte/icons/plus';
  import ShoppingBag from '@lucide/svelte/icons/shopping-bag';
  import type { PowerMethod, Scale } from '#lib/bindings.ts';
  import type { CatalogueModel } from '#lib/utils/catalogue-extras.ts';
  import type { StoredModelDetails } from '#lib/features/collecting/index.ts';
  import { Button } from '#lib/components/index.ts';
  import {
    DrawerFooter,
    DrawerForm,
    DrawerHeader,
    DrawerShell
  } from '#lib/components/drawer/index.ts';
  import { createDrawerForm } from '#lib/components/drawer/createDrawerForm.svelte.ts';
  import { CreateInventoryDialog } from '#lib/features/accessories/index.ts';
  import {
    getPublicationsContext,
    PublicationFormDrawer
  } from '#lib/features/publications/index.ts';
  import { DecoderFormDrawer } from '#lib/features/dcc-management/index.ts';
  import {
    createManufacturerNamed,
    QuickAddDrawer,
    type QuickAddEntity
  } from '#lib/features/quick-add/index.ts';
  import { SceneryProductDrawer } from '#lib/features/scenery-inventory/index.ts';
  import { regionalManager } from '#lib/state/regional.svelte.ts';
  import { settingsState } from '#lib/state/settings.svelte.ts';
  import { SpareProductDrawer } from '#lib/features/spare-parts/index.ts';
  import { TrackProductDrawer } from '#lib/features/track-inventory/index.ts';
  import * as m from '#lib/paraglide/messages.js';
  import {
    itemAmount,
    newPurchaseForm,
    newPurchaseItem,
    purchaseErrors,
    toRecordPurchaseArgs,
    type PurchaseErrors,
    type PurchaseItemForm,
    type PurchaseKind
  } from '#lib/schemas/purchase-form.ts';
  import { getErrorMessage, type SafeResult } from '#lib/shared/domain/index.ts';
  import { toaster } from '#lib/toaster.ts';
  import PurchaseItemCard from './components/PurchaseItemCard.svelte';
  import PurchaseSharedFields from './components/PurchaseSharedFields.svelte';
  import { PurchaseState } from './PurchaseState.svelte';

  interface Props {
    onClose: () => void;
    onSaved: () => void;
  }

  const { onClose, onSaved }: Props = $props();

  type Creating = 'MANUFACTURER' | 'PRODUCT' | 'INVENTORY';

  const publications = getPublicationsContext();
  const options = new PurchaseState(publications);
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

  onMount(() => void load());

  async function load() {
    isLoading = true;
    const [result] = await Promise.all([options.load(), publications.load()]);
    loadFailed = !result.ok || publications.error !== null;
    isLoading = false;
  }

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
        // The copy is going to be another model, which starts from the same details
        catalogue: source.catalogue?.stored ? null : source.catalogue,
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

  const isOnlyModel = (item: PurchaseItemForm) =>
    !form.values.items.some(({ uid, kind }) => uid !== item.uid && kind === 'RAILWAY_MODEL');

  /** Fills in a model. The scale is shared, so other models keep theirs. */
  function handleCatalogueFound(
    item: PurchaseItemForm,
    model: StoredModelDetails,
    catalogue: CatalogueModel
  ) {
    const { scale, powerMethod, description, category, epoch } = model;
    const { values } = form;
    if (isOnlyModel(item)) Object.assign(values, { scale, powerMethod });
    const isShared = values.scale === scale && values.powerMethod === powerMethod;
    Object.assign(item, {
      description,
      category,
      epoch,
      catalogue,
      own: isShared ? null : { scale, powerMethod }
    });
  }

  /** What a stored model took the place of, for each item */
  const beforeStored = new SvelteMap<
    string,
    Partial<PurchaseItemForm> & { shared: Pick<typeof form.values, 'scale' | 'powerMethod'> }
  >();

  function handleStoredFound(
    item: PurchaseItemForm,
    details: StoredModelDetails,
    catalogue: CatalogueModel
  ) {
    const { description, category, epoch, own } = item;
    const { scale, powerMethod } = form.values;
    beforeStored.set(item.uid, {
      description,
      category,
      epoch,
      own,
      catalogue: $state.snapshot(item.catalogue),
      shared: { scale, powerMethod }
    });
    handleCatalogueFound(item, details, catalogue);
  }

  function handleStoredForgotten(item: PurchaseItemForm) {
    const before = beforeStored.get(item.uid);
    beforeStored.delete(item.uid);
    if (!before) {
      item.catalogue = null;
      return;
    }
    const { shared, ...values } = before;
    Object.assign(item, values);
    if (isOnlyModel(item)) Object.assign(form.values, shared);
  }

  /** Chooses the product that was just created */
  async function handleProductCreated(id: string) {
    const item = target;
    if (!item) return;
    const result = await reloadProducts(item.kind);
    if (!result.ok) {
      error = m.scenery_error_load_form();
      return;
    }
    item.productId = id;
  }

  function reloadProducts(kind: PurchaseKind): Promise<SafeResult<unknown>> {
    switch (kind) {
      case 'DECODER':
        return options.loadDecoders();
      case 'TRACK':
      case 'SCENERY':
      case 'SPARE_PART':
        return options.loadProducts(kind);
      default:
        // The publications are shared, so a new one is already there
        return Promise.resolve({ ok: true, data: null });
    }
  }

  async function handleCreateInventory(name: string, description: string) {
    const item = target;
    if (item?.kind !== 'TRACK' && item?.kind !== 'SCENERY') return;
    const result = await options.createInventory(item.kind, name, description);
    if (result.ok) item.inventoryId = result.data;
    return result;
  }

  /** The other items of the purchase can have it, too */
  const createManufacturer: CreateManufacturer = async (name) => {
    const result = await createManufacturerNamed(name);
    if (result.ok) options.addManufacturer(result.created);
    return result;
  };

  function closeQuickAdd() {
    sellerOpen = false;
    creating = null;
  }

  function handleQuickAdded({ id, name }: QuickAddEntity) {
    if (sellerOpen) {
      options.addSeller({ id, name });
      form.values.sellerId = id;
      toaster.success({ title: m.quick_add_seller_success({ name }) });
    } else if (target) {
      options.addManufacturer({ id, name });
      target.manufacturerId = id;
      toaster.success({ title: m.quick_add_manufacturer_success({ name }) });
    }
    closeQuickAdd();
  }

  async function handleSubmit() {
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
    const result = await options.record(toRecordPurchaseArgs(form.values));
    isSaving = false;
    if (!result.ok) {
      // What was entered stays, so that it can be corrected and saved again
      error = purchaseFailureMessage(
        result.error,
        m.purchase_error_save({ reason: getErrorMessage(result.error) })
      );
      return;
    }
    toaster.success({ title: m.purchase_saved() });
    onSaved();
    onClose();
  }
</script>

<DrawerShell
  open
  onClose={() => !isSaving && onClose()}
  hasChanges={form.isDirty}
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

  <DrawerForm
    class="space-y-3"
    onSubmit={handleSubmit}
    {isLoading}
    hasFailed={loadFailed}
    onRetry={() => void load()}
  >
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
          onCreateManufacturer={createManufacturer}
          onAddManufacturer={() => create('MANUFACTURER', item.uid)}
          onAddProduct={() => create('PRODUCT', item.uid)}
          onAddInventory={() => create('INVENTORY', item.uid)}
          onCatalogueFound={(model, catalogue) => handleCatalogueFound(item, model, catalogue)}
          onStoredFound={(details, catalogue) => handleStoredFound(item, details, catalogue)}
          onStoredForgotten={() => handleStoredForgotten(item)}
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
  </DrawerForm>

  {#snippet footer({ requestClose })}
    <DrawerFooter
      cancelLabel={m.common_cancel()}
      submitLabel={isSaving ? m.purchase_saving() : m.purchase_save()}
      onCancel={requestClose}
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
<TrackProductDrawer
  bind:open={
    () => creating === 'PRODUCT' && target?.kind === 'TRACK', (open) => !open && (creating = null)
  }
  manufacturers={options.manufacturers}
  onSaved={(id) => void handleProductCreated(id)}
/>
{#if creating === 'PRODUCT' && target?.kind === 'DECODER'}
  <DecoderFormDrawer
    onClose={() => (creating = null)}
    onSaved={(id) => {
      creating = null;
      void handleProductCreated(id);
    }}
  />
{/if}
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

{#if quickAddTarget}
  <QuickAddDrawer
    target={quickAddTarget}
    existingNames={(quickAddTarget === 'seller' ? options.sellers : options.manufacturers).map(
      ({ name }) => name
    )}
    onSuccess={handleQuickAdded}
    onClose={closeQuickAdd}
  />
{/if}
