<script lang="ts">
  import * as m from '#lib/paraglide/messages.js';
  import Heart from '@lucide/svelte/icons/heart';
  import { settingsState } from '#lib/state/settings.svelte.ts';
  import type { CatalogueModelView_Serialize, Manufacturer } from '#lib/bindings.ts';
  import {
    catalogueArgs,
    catalogueExtrasFor,
    type CatalogueModel
  } from '#lib/utils/catalogue-extras.ts';
  import {
    CatalogueModelLookup,
    StoredModelNotice,
    type StoredModelDetails
  } from '#lib/features/collecting/index.ts';
  import {
    DrawerShell,
    DrawerHeader,
    DrawerFooter,
    DrawerForm,
    ModelInfoSection,
    WishlistPickerSection
  } from '#lib/components/drawer/index.ts';
  import { onMount, untrack } from 'svelte';
  import { toaster } from '#lib/toaster.ts';
  import { superForm } from 'sveltekit-superforms';
  import { zod4 as zod } from 'sveltekit-superforms/adapters';
  import { existingModelMessage } from '#lib/features/catalog/index.ts';
  import { wishlistFormSchema, type WishlistFormValues } from '#lib/schemas/wishlist-form.ts';
  import { getErrorMessage } from '#lib/shared/domain/index.ts';
  import { createManufacturerNamed, QuickAddDrawer } from '#lib/features/quick-add/index.ts';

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
  const preferredWishlist = $derived(wishlistState.preferredWishlist);

  function makeInitial(): WishlistFormValues {
    return {
      wishlistId: preselectedWishlistId ?? preferredWishlist?.id ?? '',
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
  /** What a stored model took the place of */
  let beforeStored: Partial<WishlistFormValues> | null = null;
  /** Not in the form: Superforms refuses the `prototype` of its vehicles as a key */
  let catalogue = $state.raw<CatalogueModel | null>(null);
  let asyncError = $state<string | null>(null);
  let quickAddOpen = $state(false);

  const { form, errors, tainted, reset, isTainted, validateForm } = superForm(makeInitial(), {
    SPA: true,
    dataType: 'json',
    validators: zod(wishlistFormSchema)
  });

  const currency = $derived(settingsState.settings.currency ?? 'EUR');
  const lockWishlist = $derived(!!preselectedWishlistId);
  const hasChanges = $derived(isTainted($tainted));

  const mappedErrors = $derived({
    wishlistId: $errors.wishlistId?.[0],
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
      beforeStored = null;
      // Only opening starts afresh: creating a list reads the wishlists again while saving
      reset({ data: untrack(makeInitial) });
    }
  });

  $effect(() => {
    // The lists may arrive after the form is open; what was typed meanwhile stays
    const wishlistId = preferredWishlist?.id;
    if (wishlistId && $form.wishlistId === '' && !$form.newListName) {
      form.update((values) => ({ ...values, wishlistId }), { taint: false });
    }
  });

  onMount(() => void manufacturers.load());

  const stored = $derived(catalogueExtrasFor({ ...$form, catalogue })?.stored);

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

  function handleStoredFound(details: StoredModelDetails, found: CatalogueModel) {
    const { description, category, scale, powerMethod, epoch } = $form;
    beforeStored = { description, category, scale, powerMethod, epoch };
    $form = { ...$form, ...details };
    catalogue = found;
  }

  function handleStoredForgotten() {
    $form = { ...$form, ...beforeStored };
    beforeStored = null;
    catalogue = null;
  }

  function resetAndClose() {
    onClose();
    asyncError = null;
  }

  async function handleSubmit() {
    const { valid } = await validateForm({ update: true });
    const { manufacturerId, category, epoch } = $form;
    if (!valid || !manufacturerId || !category || !epoch) return;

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

      // The form has already told that the model is stored
      const wasShown = !!stored && added.data.filledDetails.length === 0;
      if (added.data.modelAlreadyExisted && !wasShown) {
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

  function handleQuickAddSuccess(entity: Manufacturer) {
    manufacturers.add(entity);
    $form.manufacturerId = entity.id;
    quickAddOpen = false;
    toaster.success(m.quick_add_manufacturer_success({ name: entity.name }));
  }
</script>

<DrawerShell
  {open}
  onClose={resetAndClose}
  {hasChanges}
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

  <DrawerForm
    class="contents"
    onSubmit={handleSubmit}
    hasFailed={manufacturers.hasFailed}
    onRetry={() => void manufacturers.load()}
  >
    <div class="space-y-6">
      <!-- Section 1: Choose or create wishlist -->
      <WishlistPickerSection
        bind:wishlistId={$form.wishlistId}
        bind:newListName={$form.newListName}
        {wishlists}
        errors={mappedErrors}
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
        {stored}
        onCreateManufacturer={createManufacturerNamed}
        onQuickAddManufacturer={() => {
          if (!quickAddOpen) quickAddOpen = true;
        }}
      >
        {#snippet lookup()}
          <StoredModelNotice
            manufacturerId={$form.manufacturerId}
            productCode={$form.productCode}
            {catalogue}
            onFound={handleStoredFound}
            onForgotten={handleStoredForgotten}
          >
            <CatalogueModelLookup
              manufacturerId={$form.manufacturerId}
              productCode={$form.productCode}
              {catalogue}
              {hasDetails}
              disabled={isSubmitting}
              onFound={handleCatalogueFound}
            />
          </StoredModelNotice>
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
  </DrawerForm>

  {#snippet footer({ requestClose })}
    <DrawerFooter
      cancelLabel={m.wishlist_modal_cancel()}
      submitLabel={isSubmitting ? m.wishlist_modal_saving() : m.wishlist_modal_save()}
      onCancel={requestClose}
      submitting={isSubmitting}
      disabled={manufacturers.hasFailed}
    />
  {/snippet}
</DrawerShell>

{#if quickAddOpen}
  <QuickAddDrawer
    target="manufacturer"
    existingNames={manufacturers.items.map((entry) => entry.name)}
    onSuccess={(entity) => handleQuickAddSuccess(entity as Manufacturer)}
    onClose={() => (quickAddOpen = false)}
  />
{/if}
