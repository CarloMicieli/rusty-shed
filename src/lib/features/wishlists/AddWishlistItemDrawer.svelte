<script lang="ts">
  import * as m from '#lib/paraglide/messages.js';
  import Heart from '@lucide/svelte/icons/heart';
  import { settingsState } from '#lib/state/settings.svelte.ts';
  import type { CatalogueModelView_Serialize, Manufacturer } from '#lib/bindings.ts';
  import { catalogueArgs, type CatalogueModel } from '#lib/utils/catalogue-extras.ts';
  import { CatalogueModelLookup } from '#lib/features/collecting/index.ts';
  import {
    DrawerShell,
    DrawerHeader,
    DrawerFooter,
    DrawerLoadError,
    QuickAddShell,
    ModelInfoSection,
    WishlistPickerSection
  } from '#lib/components/drawer/index.ts';
  import { onMount, untrack } from 'svelte';
  import { toaster } from '#lib/toaster.ts';
  import { focusFirstError } from '#lib/utils/first-error.ts';
  import { superForm } from 'sveltekit-superforms';
  import { zod4 as zod } from 'sveltekit-superforms/adapters';
  import { existingModelMessage } from '#lib/features/catalog/index.ts';
  import { wishlistFormSchema, type WishlistFormValues } from '#lib/schemas/wishlist-form.ts';
  import { getErrorMessage } from '#lib/shared/domain/index.ts';
  import { QuickAddEntityForm } from '#lib/features/quick-add/index.ts';

  import WishlistPreferencesSection from './components/WishlistPreferencesSection.svelte';
  import { POWER_METHODS, SCALES } from './constants';
  import { createManufacturerOptions } from './FormOptions.svelte';
  import { getWishlistContext } from './WishlistState.svelte';

  const wishlistState = getWishlistContext();
  const manufacturers = createManufacturerOptions();

  interface Props {
    open: boolean;
    preselectedWishlistId?: string | null;
    onClose: () => void;
    onSaved: () => void;
  }

  let { open, preselectedWishlistId = null, onClose, onSaved }: Props = $props();

  const wishlists = $derived(wishlistState.wishlists);
  const defaultWishlist = $derived(wishlistState.defaultWishlist);

  function makeInitial(): WishlistFormValues {
    return {
      wishlistId: defaultWishlist?.id ?? '',
      newListName: '',
      manufacturerId: null,
      productCode: '',
      description: '',
      category: null,
      scale: SCALES.find((scale) => scale === settingsState.settings.favouriteScale) ?? SCALES[0],
      powerMethod: settingsState.settings?.powerMethod || POWER_METHODS[0],
      epoch: null,
      priority: 'NORMAL',
      desiredPrice: null
    };
  }

  let isSubmitting = $state(false);
  /** Not in the form: Superforms refuses the `prototype` of its vehicles as a key */
  let catalogue = $state.raw<CatalogueModel | null>(null);
  let asyncError = $state<string | null>(null);
  let quickAddOpen = $state(false);
  let formElement: HTMLFormElement | undefined = $state();
  let quickAddDirty = $state(false);

  const { form, errors, tainted, reset, isTainted, validateForm } = superForm(makeInitial(), {
    SPA: true,
    dataType: 'json',
    validators: zod(wishlistFormSchema)
  });

  const currency = $derived(settingsState.settings.currency ?? 'EUR');
  const lockWishlist = $derived(!!preselectedWishlistId);
  const hasChanges = $derived(isTainted($tainted));

  const mappedErrors = $derived({
    manufacturerId: $errors.manufacturerId?.[0],
    productCode: $errors.productCode?.[0],
    description: $errors.description?.[0],
    category: $errors.category?.[0],
    scale: $errors.scale?.[0],
    powerMethod: $errors.powerMethod?.[0],
    epoch: $errors.epoch?.[0],
    desiredPrice: $errors.desiredPrice?.[0]
  });

  $effect.pre(() => {
    if (open) {
      asyncError = null;
      catalogue = null;
      // Only opening starts afresh: creating a list reads the wishlists again while saving
      reset({ data: untrack(makeInitial) });
    }
  });

  $effect(() => {
    if (defaultWishlist && $form.wishlistId === '' && !$form.newListName) {
      reset({ data: makeInitial() });
    }
  });

  $effect(() => {
    if (open && preselectedWishlistId) {
      $form.wishlistId = preselectedWishlistId;
    }
  });

  onMount(() => void manufacturers.load());

  const hasDetails = $derived.by(() => {
    const { description, category, epoch, scale, powerMethod } = $form;
    const initial = makeInitial();
    return (
      !!description.trim() ||
      !!category ||
      !!epoch ||
      scale !== initial.scale ||
      powerMethod !== initial.powerMethod
    );
  });

  function handleCatalogueFound(model: CatalogueModelView_Serialize, found: CatalogueModel) {
    const { description, category, scale, powerMethod, epoch } = model;
    $form = { ...$form, description, category, scale, powerMethod, epoch };
    catalogue = found;
  }

  function resetAndClose() {
    onClose();
    asyncError = null;
  }

  async function handleSubmit() {
    const { valid } = await validateForm({ update: true });
    const { manufacturerId, category, epoch } = $form;
    if (!valid || !manufacturerId || !category || !epoch) {
      void focusFirstError(formElement);
      return;
    }

    isSubmitting = true;
    asyncError = null;
    try {
      const newListName = $form.newListName.trim();
      if (newListName) {
        const created = await wishlistState.createWishlist(newListName);
        if (!created.ok) {
          asyncError = `${m.wishlist_modal_create_failed()}: ${getErrorMessage(created.error)}`;
          return;
        }
        // The list exists now: saving again after a failure below must not create another
        $form.wishlistId = created.data.id;
        $form.newListName = '';
      }

      if (!$form.wishlistId) {
        asyncError = m.wishlist_modal_select_list_error();
        return;
      }

      const productCode = $form.productCode.trim();
      const added = await wishlistState.addRailwayModelToWishlist({
        railwayModel: {
          manufacturerId,
          productCode,
          category,
          scale: $form.scale,
          epoch,
          powerMethod: $form.powerMethod,
          ...catalogueArgs({ ...$form, catalogue })
        },
        wishlistId: $form.wishlistId,
        priority: $form.priority,
        status: null,
        desiredPriceAmount: $form.desiredPrice,
        desiredPriceCurrency: $form.desiredPrice !== null ? currency : null,
        notes: null,
        addedDate: null
      });
      if (!added.ok) {
        asyncError = `${m.wishlist_modal_add_failed()}: ${getErrorMessage(added.error)}`;
        return;
      }

      if (added.data.modelAlreadyExisted) {
        toaster.info(existingModelMessage(productCode, added.data), { duration: 8000 });
      } else {
        toaster.success(m.collection_toast_success(), { duration: 2000 });
      }
      onSaved();
      resetAndClose();
    } finally {
      isSubmitting = false;
    }
  }

  function closeQuickAdd() {
    if (quickAddDirty && !window.confirm(m.quick_add_dirty_discard_confirm())) {
      return;
    }
    quickAddOpen = false;
    quickAddDirty = false;
  }

  function handleQuickAddSuccess(entity: Manufacturer) {
    manufacturers.add(entity);
    $form.manufacturerId = entity.id;
    quickAddOpen = false;
    quickAddDirty = false;
    toaster.success(m.quick_add_manufacturer_success({ name: entity.name }));
  }
</script>

<DrawerShell
  {open}
  onClose={resetAndClose}
  size="xl"
  {hasChanges}
  dimmed={quickAddOpen}
  labelledby="wishlist-item-drawer-title"
  error={asyncError}
  discardTitle={m.wishlist_add_item_drawer_discard_title()}
  discardDescription={m.wishlist_add_item_drawer_discard_description()}
  discardConfirm={m.wishlist_add_item_drawer_discard_confirm()}
  discardCancel={m.wishlist_add_item_drawer_discard_cancel()}
>
  {#snippet header({ requestClose })}
    <DrawerHeader
      id="wishlist-item-drawer-title"
      title={m.wishlist_modal_title()}
      subtitle={m.wishlist_add_item_drawer_subtitle()}
      icon={Heart}
      onClose={requestClose}
    />
  {/snippet}

  {#if manufacturers.hasFailed}
    <DrawerLoadError onRetry={() => void manufacturers.load()} />
  {:else}
    <form bind:this={formElement} class="contents" onsubmit={(e) => e.preventDefault()}>
      <div class="space-y-6">
        <!-- Section 1: Choose or Create Wishlist -->
        <WishlistPickerSection
          bind:wishlistId={$form.wishlistId}
          bind:newListName={$form.newListName}
          {wishlists}
          disabled={isSubmitting}
          disableWishlistSelection={lockWishlist}
        />

        <!-- Section 2: Model Details -->
        <ModelInfoSection
          bind:manufacturerId={$form.manufacturerId}
          bind:productCode={$form.productCode}
          bind:description={$form.description}
          bind:category={$form.category}
          bind:scale={$form.scale}
          bind:powerMethod={$form.powerMethod}
          bind:epoch={$form.epoch}
          manufacturers={manufacturers.items}
          errors={mappedErrors}
          isLoading={manufacturers.isLoading}
          disabled={isSubmitting}
          onQuickAddManufacturer={() => {
            if (!quickAddOpen) quickAddOpen = true;
          }}
        >
          {#snippet lookup()}
            <CatalogueModelLookup
              manufacturerId={$form.manufacturerId}
              productCode={$form.productCode}
              {catalogue}
              {hasDetails}
              disabled={isSubmitting}
              onFound={handleCatalogueFound}
            />
          {/snippet}
        </ModelInfoSection>

        <!-- Section 3: Wishlist Preferences -->
        <WishlistPreferencesSection
          bind:priority={$form.priority}
          bind:desiredPrice={$form.desiredPrice}
          {currency}
          errors={mappedErrors}
          disabled={isSubmitting}
        />
      </div>
    </form>
  {/if}

  {#snippet footer({ requestClose })}
    <DrawerFooter
      cancelLabel={m.wishlist_modal_cancel()}
      submitLabel={isSubmitting ? m.wishlist_modal_saving() : m.wishlist_modal_save()}
      onCancel={requestClose}
      onSubmit={handleSubmit}
      submitting={isSubmitting}
      disabled={manufacturers.hasFailed}
    />
  {/snippet}
</DrawerShell>

<QuickAddShell
  open={quickAddOpen}
  title={m.quick_add_drawer_title_manufacturer()}
  onDismiss={closeQuickAdd}
>
  <QuickAddEntityForm
    target="manufacturer"
    existingNames={manufacturers.items.map((entry) => entry.name)}
    onSuccess={(entity) => handleQuickAddSuccess(entity as Manufacturer)}
    onCancel={closeQuickAdd}
    onDirtyChange={(dirty) => (quickAddDirty = dirty)}
  />

  {#snippet footer()}
    <div class="text-xs text-muted-foreground">{m.quick_add_footer_hint()}</div>
  {/snippet}
</QuickAddShell>
