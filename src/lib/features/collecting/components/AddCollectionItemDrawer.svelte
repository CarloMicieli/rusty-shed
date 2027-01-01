<script lang="ts">
  import { fromAction } from 'svelte/attachments';
  import { untrack, tick } from 'svelte';
  import { preferredCurrency } from '#lib/utils/preferred-currency.ts';
  import { todayIsoDate } from '#lib/utils/local-date.ts';
  import * as m from '#lib/paraglide/messages.js';
  import TrainFront from '@lucide/svelte/icons/train-front';
  import { defaults, superForm } from 'sveltekit-superforms';
  import { zod4 as zod } from 'sveltekit-superforms/adapters';
  import { addCollectionSchema } from '../schemas/collection-form';
  import {
    DrawerShell,
    DrawerHeader,
    DrawerFooter,
    DrawerForm
  } from '#lib/components/drawer/index.ts';
  import { settingsState } from '#lib/state/settings.svelte.ts';
  import { getCollectionContext } from '#lib/features/collecting/CollectionState.svelte.ts';
  import type {
    AddModelFormState,
    RollingStockFormEntry,
    PurchaseFormState
  } from '#lib/features/collecting/types/AddModelFormTypes.ts';
  import {
    catalogueExtrasFor,
    descriptionTexts,
    type CatalogueModel
  } from '#lib/utils/catalogue-extras.ts';
  import type { StoredModelDetails } from '../utils/storedModel';
  import {
    emptyRollingStock,
    toFormFields,
    toRollingStockInput
  } from '#lib/features/collecting/utils/catalogueMapper.ts';
  import type {
    CatalogueModelView_Serialize,
    Manufacturer,
    SellerView,
    AddRailwayModelToCollectionArgs
  } from '#lib/bindings.ts';
  import type { Seller } from '#lib/bindings.ts';
  import { existingModelMessage } from '#lib/features/catalog/index.ts';
  import { getErrorMessage } from '#lib/shared/domain/index.ts';
  import { toaster } from '#lib/toaster.ts';
  import { getPrototypeLibrary } from '#lib/features/prototypes/index.ts';
  import { NewModelFormOptions } from './CollectionFormStates.svelte';
  import ModelSearchSection from './ModelSearchSection.svelte';
  import {
    createManufacturerNamed,
    QuickAddDrawer,
    type QuickAddEntity
  } from '#lib/features/quick-add/index.ts';

  const collectionState = getCollectionContext();
  const prototypeLibrary = getPrototypeLibrary();

  interface Props {
    /** Controls drawer visibility */
    open: boolean;
    /** Callback when drawer requests close */
    onClose: () => void;
    /** Callback when model is successfully added */
    onSuccess: () => void;
  }

  let { open, onClose, onSuccess }: Props = $props();

  // Reference data (loaded from backend to ensure IDs match database)
  const options = new NewModelFormOptions();

  // UI state
  let isSubmitting = $state(false);
  /** What a stored model took the place of */
  let beforeStored: Partial<AddModelFormState> | null = null;
  let saveError = $state<string | null>(null);
  let isLoadingData = $state(false);
  let showPurchaseSection = $state(false);
  let isRollingStockExpanded = $state(false);
  let quickAddTarget = $state<'manufacturer' | 'seller' | null>(null);

  function createDefaultPurchaseState(): PurchaseFormState {
    return {
      sellerId: null,
      priceAmount: null,
      priceCurrency: preferredCurrency(),
      purchaseCondition: null,
      modelCondition: null,
      boxCondition: null,
      notes: '',
      purchaseDate: todayIsoDate(),
      purchaseType: 'STANDARD',
      depositAmount: null,
      depositCurrency: null,
      preorderTotalAmount: null,
      preorderTotalCurrency: null,
      expectedDate: null
    };
  }

  /** What the user collects, as chosen in the settings */
  function favourites(): Pick<AddModelFormState, 'scale' | 'powerMethod'> {
    const { favouriteScale, powerMethod } = settingsState.settings;
    return { scale: favouriteScale || null, powerMethod: powerMethod || null };
  }

  function createDefaultFormState(): AddModelFormState {
    return {
      manufacturerId: null,
      productCode: '',
      description: '',
      category: null,
      ...favourites(),
      epoch: null,
      rollingStocks: [],
      catalogue: null,
      purchase: createDefaultPurchaseState()
    };
  }

  const validators = zod(addCollectionSchema);
  const { form, errors, tainted, enhance, reset, isTainted } = superForm(
    defaults(createDefaultFormState(), validators),
    {
      SPA: true,
      dataType: 'json',
      validators,
      onUpdate: async ({ form: fd, cancel }) => {
        if (fd.valid) {
          const args = toAddRailwayModelArgs($form);
          isSubmitting = true;
          saveError = null;
          const result = await collectionState.addRailwayModel(args);
          isSubmitting = false;
          if (!result.ok) {
            saveError = getErrorMessage(result.error);
            // Keep what was entered, so that it can be submitted again
            cancel();
            return;
          }
          const { modelAlreadyExisted, filledDetails } = result.data;
          // The form has already told that the model is stored
          const wasShown = !!catalogueExtrasFor($form)?.stored && filledDetails.length === 0;
          if (modelAlreadyExisted && !wasShown) {
            toaster.info(existingModelMessage(args.railwayModel.productCode, result.data), {
              duration: 8000
            });
          } else {
            toaster.success(m.add_model_success(), { duration: 3000 });
          }
          reset({ data: createDefaultFormState() });
          onSuccess();
        } else if (fd.errors.purchase) {
          // The wrong field may be in the closed section
          showPurchaseSection = true;
        }
      }
    }
  );

  const hasChanges = $derived(isTainted($tainted));

  // Watch for drawer open/close
  $effect(() => {
    if (open) {
      // Settings that change later must not clear the form
      untrack(handleOpen);
    }
  });

  function handleOpen() {
    reset({ data: createDefaultFormState() });
    saveError = null;
    beforeStored = null;
    showPurchaseSection = false;
    isRollingStockExpanded = false;
    void loadOptions();
  }

  /** Loads what can be chosen from the backend, so that the ids match the database */
  async function loadOptions() {
    isLoadingData = true;
    await Promise.all([options.load(), prototypeLibrary.load()]);
    isLoadingData = false;
  }

  function handleAddRollingStock() {
    $form.rollingStocks = [...$form.rollingStocks, emptyRollingStock()];
  }

  function handleRemoveRollingStock(uid: string) {
    const stocks = $form.rollingStocks as RollingStockFormEntry[];
    $form.rollingStocks = stocks.filter((rs) => rs.uid !== uid);
  }

  /** The vehicles of a set are often the same but for the road number, which is asked next */
  async function handleDuplicateRollingStock(uid: string) {
    const stocks = $state.snapshot($form.rollingStocks) as RollingStockFormEntry[];
    const index = stocks.findIndex((stock) => stock.uid === uid);
    if (index < 0) return;
    const copy = { ...stocks[index], uid: crypto.randomUUID(), roadNumber: '' };
    $form.rollingStocks = stocks.toSpliced(index + 1, 0, copy);
    await tick();
    document.getElementById(`road-number-${copy.uid}`)?.focus();
  }

  function handleCatalogueModelFound(model: CatalogueModelView_Serialize): boolean {
    const current = $form;
    const initial = favourites();
    const hasDetails =
      !!current.description.trim() ||
      !!current.category ||
      (!!current.scale && current.scale !== initial.scale) ||
      (!!current.powerMethod && current.powerMethod !== initial.powerMethod) ||
      !!current.epoch ||
      current.rollingStocks.length > 0;
    if (hasDetails && !window.confirm(m.catalogue_lookup_replace_confirm())) {
      return false;
    }

    $form = { ...current, ...toFormFields(model) };
    isRollingStockExpanded = true;
    return true;
  }

  function handleStoredModelFound(details: StoredModelDetails, catalogue: CatalogueModel) {
    const { description, category, scale, powerMethod, epoch, rollingStocks } = $form;
    beforeStored = {
      description,
      category,
      scale,
      powerMethod,
      epoch,
      rollingStocks,
      catalogue: $form.catalogue
    };
    // The vehicles entered so far are only of use to a model without any
    const kept = catalogue.stored?.vehicleCount ? [] : rollingStocks;
    $form = { ...$form, ...details, rollingStocks: kept, catalogue };
  }

  function handleStoredModelForgotten() {
    $form = { ...$form, ...beforeStored };
    beforeStored = null;
  }

  function toAddRailwayModelArgs(formState: AddModelFormState): AddRailwayModelToCollectionArgs {
    const today = todayIsoDate();
    const isPreorder = formState.purchase.purchaseType === 'PREORDER';

    // priceAmount is stored as integer cents in the form state
    const priceInCents = formState.purchase.priceAmount ?? 0;
    const catalogue = catalogueExtrasFor(formState);

    return {
      railwayModel: {
        manufacturerId: formState.manufacturerId!,
        productCode: formState.productCode,
        description: descriptionTexts(formState),
        category: formState.category!,
        scale: formState.scale!,
        epoch: formState.epoch!,
        powerMethod: formState.powerMethod!,
        rollingStocks: formState.rollingStocks.map(toRollingStockInput),
        details: catalogue?.details,
        deliveryDate: catalogue?.deliveryDate ?? null,
        availabilityStatus: catalogue?.availabilityStatus ?? null
      },
      priceAmount: priceInCents as number,
      priceCurrency: formState.purchase.priceCurrency,
      sellerId: formState.purchase.sellerId,
      addedDate: today,
      purchaseDate: formState.purchase.purchaseDate || today,
      purchaseCondition: formState.purchase.purchaseCondition,
      modelCondition: formState.purchase.modelCondition,
      boxCondition: formState.purchase.boxCondition,
      notes: formState.purchase.notes || null,
      purchaseType: formState.purchase.purchaseType,
      depositAmount: isPreorder ? (formState.purchase.depositAmount ?? null) : null,
      depositCurrency: isPreorder
        ? (formState.purchase.depositCurrency ?? formState.purchase.priceCurrency)
        : null,
      // Zero means unknown: without it, the price that a pre-order hides would be the total
      preorderTotalAmount: isPreorder ? (formState.purchase.preorderTotalAmount ?? 0) : null,
      preorderTotalCurrency: isPreorder
        ? (formState.purchase.preorderTotalCurrency ?? formState.purchase.priceCurrency)
        : null,
      expectedDate: isPreorder ? (formState.purchase.expectedDate ?? null) : null
    };
  }

  // Flatten Superforms array errors to string | undefined for child components
  const rsErrors = $derived($errors.rollingStocks);
  const mappedErrors = $derived({
    manufacturerId: $errors.manufacturerId?.[0],
    productCode: $errors.productCode?.[0],
    description: $errors.description?.[0],
    category: $errors.category?.[0],
    scale: $errors.scale?.[0],
    powerMethod: $errors.powerMethod?.[0],
    epoch: $errors.epoch?.[0],
    rollingStocks: rsErrors?._errors?.[0],
    rollingStockErrors: $form.rollingStocks.map((_, i) => ({
      prototypeId: rsErrors?.[i]?.prototypeId?.[0],
      category: rsErrors?.[i]?.category?.[0],
      type: rsErrors?.[i]?.type?.[0]
    }))
  });

  function handleQuickAddSuccess(entity: QuickAddEntity) {
    if (quickAddTarget === 'seller') {
      const created = entity as Seller;
      const nextSeller: SellerView = {
        id: created.id,
        name: created.name,
        sellerType: created.sellerType,
        email: created.email,
        phone: created.phone,
        websiteUrl: created.websiteUrl,
        address: created.address,
        isSystemSeeded: false,
        isFavourite: false,
        usageCount: 0
      };
      options.addSeller(nextSeller);
      $form.purchase.sellerId = created.id;
      toaster.success(m.quick_add_seller_success({ name: created.name }));
    } else {
      const created = entity as Manufacturer;
      options.addManufacturer(created);
      $form.manufacturerId = created.id;
      toaster.success(m.quick_add_manufacturer_success({ name: created.name }));
    }

    quickAddTarget = null;
  }
</script>

<DrawerShell {open} {onClose} {hasChanges} labelledby="drawer-title" error={saveError}>
  {#snippet header({ requestClose })}
    <DrawerHeader
      id="drawer-title"
      title={m.add_model_title()}
      subtitle={m.add_model_subtitle()}
      icon={TrainFront}
      onClose={requestClose}
    />
  {/snippet}

  <DrawerForm
    {@attach fromAction(enhance)}
    class="space-y-6"
    hasFailed={options.hasFailed}
    onRetry={() => void loadOptions()}
  >
    <ModelSearchSection
      bind:form={$form}
      manufacturers={options.manufacturers}
      sellers={options.sellers}
      bind:showPurchaseSection
      bind:isRollingStockExpanded
      validationErrors={mappedErrors}
      isLoading={isLoadingData}
      onCatalogueModelFound={handleCatalogueModelFound}
      onStoredModelFound={handleStoredModelFound}
      onStoredModelForgotten={handleStoredModelForgotten}
      onAddRollingStock={handleAddRollingStock}
      onRemoveRollingStock={handleRemoveRollingStock}
      onDuplicateRollingStock={(uid) => void handleDuplicateRollingStock(uid)}
      onTogglePurchaseSection={() => (showPurchaseSection = !showPurchaseSection)}
      onCreateManufacturer={createManufacturerNamed}
      onQuickAddManufacturer={() => {
        if (!quickAddTarget) quickAddTarget = 'manufacturer';
      }}
      onQuickAddSeller={() => {
        if (!quickAddTarget) quickAddTarget = 'seller';
      }}
    />
  </DrawerForm>

  {#snippet footer({ requestClose })}
    <DrawerFooter
      cancelLabel={m.add_model_cancel()}
      submitLabel={isSubmitting ? m.add_model_submitting() : m.add_model_submit()}
      onCancel={requestClose}
      submitting={isSubmitting}
      isLoading={isLoadingData}
      disabled={options.hasFailed}
    />
  {/snippet}
</DrawerShell>

{#if quickAddTarget}
  <QuickAddDrawer
    target={quickAddTarget}
    existingNames={(quickAddTarget === 'seller' ? options.sellers : options.manufacturers).map(
      (entry) => entry.name
    )}
    onSuccess={handleQuickAddSuccess}
    onClose={() => (quickAddTarget = null)}
  />
{/if}
