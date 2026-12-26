<script lang="ts">
  import { fromAction } from 'svelte/attachments';
  import { untrack } from 'svelte';
  import { preferredCurrency } from '#lib/utils/preferred-currency.ts';
  import { todayIsoDate } from '#lib/utils/local-date.ts';
  import * as m from '#lib/paraglide/messages.js';
  import TrainFront from '@lucide/svelte/icons/train-front';
  import { superForm } from 'sveltekit-superforms';
  import { zod4 as zod } from 'sveltekit-superforms/adapters';
  import { addCollectionSchema } from '#lib/schemas/collection-form.ts';
  import {
    DrawerShell,
    DrawerHeader,
    DrawerFooter,
    DrawerLoadError,
    QuickAddShell
  } from '#lib/components/drawer/index.ts';
  import { settingsState } from '#lib/features/settings/SettingsState.svelte.ts';
  import { collectionState } from '#lib/features/collection/CollectionState.svelte.ts';
  import type {
    AddModelFormState,
    RollingStockFormEntry,
    PurchaseFormState
  } from '#lib/features/collection/types/AddModelFormTypes.ts';
  import {
    catalogueExtrasFor,
    descriptionTexts,
    emptyRollingStock,
    toFormFields,
    toRollingStockInput
  } from '#lib/features/collection/utils/catalogueMapper.ts';
  import type {
    CatalogueModelView_Serialize,
    Manufacturer,
    SellerView,
    AddRailwayModelToCollectionArgs
  } from '#lib/bindings.ts';
  import { commands, type Seller } from '#lib/bindings.ts';
  import { toaster } from '#lib/toaster.ts';
  import { prototypeLibrary } from '#lib/features/prototypes/index.ts';
  import ModelSearchSection from './ModelSearchSection.svelte';
  import QuickAddEntityForm from '#lib/features/quick-add/QuickAddEntityForm.svelte';

  interface Props {
    /** Controls drawer visibility */
    open: boolean;
    /** Callback when drawer requests close */
    onClose: () => void;
    /** Callback when model is successfully added */
    onSuccess: () => void;
  }

  let { open, onClose, onSuccess }: Props = $props();

  const collectionService = collectionState;

  // Reference data (loaded from backend to ensure IDs match database)
  let manufacturers = $state<Manufacturer[]>([]);
  let sellers = $state<SellerView[]>([]);

  // UI state
  let isSubmitting = $state(false);
  let isLoadingData = $state(false);
  let loadFailed = $state(false);
  let showPurchaseSection = $state(false);
  let isRollingStockExpanded = $state(false);
  let formEl: HTMLFormElement | undefined = $state();
  let quickAddTarget = $state<'manufacturer' | 'seller' | null>(null);
  let quickAddDirty = $state(false);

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

  const { form, errors, tainted, enhance, reset, isTainted } = superForm(
    // eslint-disable-next-line @typescript-eslint/no-explicit-any
    createDefaultFormState() as any,
    {
      SPA: true,
      dataType: 'json',
      // eslint-disable-next-line @typescript-eslint/no-explicit-any
      validators: zod(addCollectionSchema as any),
      onUpdate: async ({ form: fd, cancel }) => {
        if (fd.valid) {
          isSubmitting = true;
          try {
            const args = toAddRailwayModelArgs($form as AddModelFormState);
            const success = await collectionService.addRailwayModel(args);
            if (success) {
              // eslint-disable-next-line @typescript-eslint/no-explicit-any
              reset({ data: createDefaultFormState() as any });
              onSuccess();
            } else {
              // Keep what was entered, so that it can be submitted again
              cancel();
            }
          } catch (err) {
            console.error('Error submitting railway model:', err);
            cancel();
          } finally {
            isSubmitting = false;
          }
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
    // eslint-disable-next-line @typescript-eslint/no-explicit-any
    reset({ data: createDefaultFormState() as any });
    showPurchaseSection = false;
    isRollingStockExpanded = false;
    void loadOptions();
  }

  /** Loads what can be chosen from the backend, so that the ids match the database */
  async function loadOptions() {
    isLoadingData = true;
    loadFailed = false;
    try {
      const [mfgResult, sellerResult] = await Promise.all([
        commands.getManufacturers(),
        commands.getSellers(),
        prototypeLibrary.load()
      ]);

      manufacturers = mfgResult;
      sellers = sellerResult;
    } catch (e) {
      console.error('Error loading reference data:', e);
      loadFailed = true;
    } finally {
      isLoadingData = false;
    }
  }

  function handleAddRollingStock() {
    $form.rollingStocks = [
      ...($form.rollingStocks as RollingStockFormEntry[]),
      emptyRollingStock()
    ];
  }

  function handleRemoveRollingStock(uid: string) {
    const stocks = $form.rollingStocks as RollingStockFormEntry[];
    $form.rollingStocks = stocks.filter((rs) => rs.uid !== uid);
  }

  function handleCatalogueModelFound(model: CatalogueModelView_Serialize): boolean {
    const current = $form as AddModelFormState;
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
  // eslint-disable-next-line @typescript-eslint/no-explicit-any
  const rsErrors = $derived($errors.rollingStocks as any);
  const mappedErrors = $derived({
    manufacturerId: $errors.manufacturerId?.[0] as string | undefined,
    productCode: $errors.productCode?.[0] as string | undefined,
    description: $errors.description?.[0] as string | undefined,
    category: $errors.category?.[0] as string | undefined,
    scale: $errors.scale?.[0] as string | undefined,
    powerMethod: $errors.powerMethod?.[0] as string | undefined,
    epoch: $errors.epoch?.[0] as string | undefined,
    rollingStocks: rsErrors?._errors?.[0] as string | undefined,
    rollingStockErrors: ($form.rollingStocks as RollingStockFormEntry[]).map((_, i) => ({
      prototypeId: rsErrors?.[i]?.prototypeId?.[0] as string | undefined,
      category: rsErrors?.[i]?.category?.[0] as string | undefined,
      type: rsErrors?.[i]?.type?.[0] as string | undefined
    }))
  });

  function handleSubmit() {
    formEl?.requestSubmit();
  }

  function closeQuickAdd() {
    if (quickAddDirty && !window.confirm(m.quick_add_dirty_discard_confirm())) {
      return;
    }
    quickAddTarget = null;
    quickAddDirty = false;
  }

  function handleQuickAddSuccess(entity: Manufacturer | Seller) {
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
        usageCount: 0
      };
      sellers = [...sellers, nextSeller];
      $form.purchase.sellerId = created.id;
      toaster.success(m.quick_add_seller_success({ name: created.name }));
    } else {
      const created = entity as Manufacturer;
      manufacturers = [...manufacturers, created];
      $form.manufacturerId = created.id;
      toaster.success(m.quick_add_manufacturer_success({ name: created.name }));
    }

    quickAddTarget = null;
    quickAddDirty = false;
  }
</script>

<DrawerShell
  {open}
  {onClose}
  size="xl"
  {hasChanges}
  dimmed={quickAddTarget !== null}
  labelledby="drawer-title"
>
  {#snippet header({ requestClose })}
    <DrawerHeader
      id="drawer-title"
      title={m.add_model_title()}
      subtitle={m.add_model_subtitle()}
      icon={TrainFront}
      onClose={requestClose}
    />
  {/snippet}

  {#if loadFailed}
    <DrawerLoadError onRetry={() => void loadOptions()} />
  {:else}
    <form bind:this={formEl} {@attach fromAction(enhance)} class="space-y-6">
      <!-- Hidden submit button to enable Enter-to-submit keyboard navigability -->
      <button type="submit" class="hidden" aria-hidden="true" tabindex="-1"></button>
      <ModelSearchSection
        bind:form={$form as AddModelFormState}
        {manufacturers}
        {sellers}
        bind:showPurchaseSection
        bind:isRollingStockExpanded
        validationErrors={mappedErrors}
        isLoading={isLoadingData}
        onCatalogueModelFound={handleCatalogueModelFound}
        onAddRollingStock={handleAddRollingStock}
        onRemoveRollingStock={handleRemoveRollingStock}
        onTogglePurchaseSection={() => (showPurchaseSection = !showPurchaseSection)}
        onQuickAddManufacturer={() => {
          if (!quickAddTarget) quickAddTarget = 'manufacturer';
        }}
        onQuickAddSeller={() => {
          if (!quickAddTarget) quickAddTarget = 'seller';
        }}
      />
    </form>
  {/if}

  {#snippet footer({ requestClose })}
    <DrawerFooter
      cancelLabel={m.add_model_cancel()}
      submitLabel={isSubmitting ? m.add_model_submitting() : m.add_model_submit()}
      onCancel={requestClose}
      onSubmit={handleSubmit}
      submitting={isSubmitting}
      isLoading={isLoadingData}
      disabled={loadFailed}
    />
  {/snippet}
</DrawerShell>

<QuickAddShell
  open={quickAddTarget !== null}
  title={quickAddTarget === 'seller'
    ? m.quick_add_drawer_title_seller()
    : m.quick_add_drawer_title_manufacturer()}
  onDismiss={closeQuickAdd}
>
  <QuickAddEntityForm
    target={quickAddTarget === 'seller' ? 'seller' : 'manufacturer'}
    existingNames={(quickAddTarget === 'seller' ? sellers : manufacturers).map(
      (entry) => entry.name
    )}
    onSuccess={handleQuickAddSuccess}
    onCancel={closeQuickAdd}
    onDirtyChange={(dirty) => (quickAddDirty = dirty)}
  />

  {#snippet footer()}
    <div class="text-xs text-muted-foreground">{m.quick_add_footer_hint()}</div>
  {/snippet}
</QuickAddShell>
