<script lang="ts">
  import { getLocale } from '#lib/paraglide/runtime.js';
  import * as m from '#lib/paraglide/messages.js';
  import Heart from '@lucide/svelte/icons/heart';
  import { getWishlistContext } from '#lib/features/wishlists/WishlistState.svelte.ts';
  import { settingsState } from '#lib/features/settings/SettingsState.svelte.ts';
  import { commands } from '#lib/bindings.ts';
  import type { Manufacturer, WishlistPriority } from '#lib/bindings.ts';
  import { SCALES, POWER_METHODS } from '#lib/features/wishlists/constants.ts';
  import {
    DrawerShell,
    DrawerHeader,
    DrawerFooter,
    DrawerLoadError,
    QuickAddShell,
    ModelInfoSection,
    WishlistPickerSection,
    WishlistPreferencesSection
  } from '#lib/components/drawer/index.ts';
  import { onMount } from 'svelte';
  import { toaster } from '#lib/toaster.ts';
  import { focusFirstError } from '#lib/utils/first-error.ts';
  import { superForm } from 'sveltekit-superforms';
  import { zod4 as zod } from 'sveltekit-superforms/adapters';
  import { wishlistFormSchema } from '#lib/schemas/wishlist-form.ts';
  import QuickAddEntityForm from '#lib/features/quick-add/QuickAddEntityForm.svelte';

  const wishlistService = getWishlistContext();

  interface Props {
    open: boolean;
    preselectedWishlistId?: string | null;
    onClose: () => void;
    onSaved: () => void;
  }

  let { open, preselectedWishlistId = null, onClose, onSaved }: Props = $props();

  const wishlists = $derived(wishlistService.wishlists);
  const defaultWishlist = $derived(wishlistService.defaultWishlist);

  function makeInitial() {
    return {
      wishlistId: defaultWishlist?.id ?? '',
      newListName: '',
      manufacturerId: null as string | null,
      productCode: '',
      description: '',
      category: null as string | null,
      scale: settingsState.settings?.favouriteScale || SCALES[0],
      powerMethod: settingsState.settings?.powerMethod || POWER_METHODS[0],
      epoch: null as string | null,
      priority: 'NORMAL' as WishlistPriority,
      desiredPrice: null as number | null
    };
  }

  let manufacturers = $state<Manufacturer[]>([]);
  let isLoadingData = $state(false);
  let loadFailed = $state(false);
  let isSubmitting = $state(false);
  let asyncError = $state<string | null>(null);
  let quickAddOpen = $state(false);
  let formElement: HTMLFormElement | undefined = $state();
  let quickAddDirty = $state(false);

  const { form, errors, tainted, reset, isTainted, validateForm } = superForm(
    // eslint-disable-next-line @typescript-eslint/no-explicit-any
    makeInitial() as any,
    {
      SPA: true,
      dataType: 'json',
      // eslint-disable-next-line @typescript-eslint/no-explicit-any
      validators: zod(wishlistFormSchema as any)
    }
  );

  const currency = $derived(settingsState.settings.currency ?? 'EUR');
  const lockWishlist = $derived(!!preselectedWishlistId);
  const hasChanges = $derived(isTainted($tainted));

  const mappedErrors = $derived({
    manufacturerId: $errors.manufacturerId?.[0] as string | undefined,
    productCode: $errors.productCode?.[0] as string | undefined,
    description: $errors.description?.[0] as string | undefined,
    category: $errors.category?.[0] as string | undefined,
    scale: $errors.scale?.[0] as string | undefined,
    powerMethod: $errors.powerMethod?.[0] as string | undefined,
    epoch: $errors.epoch?.[0] as string | undefined,
    desiredPrice: $errors.desiredPrice?.[0] as string | undefined
  });

  $effect.pre(() => {
    if (open) {
      asyncError = null;
      // eslint-disable-next-line @typescript-eslint/no-explicit-any
      reset({ data: makeInitial() as any });
    }
  });

  $effect(() => {
    if (defaultWishlist && ($form.wishlistId as string) === '' && !$form.newListName) {
      // eslint-disable-next-line @typescript-eslint/no-explicit-any
      reset({ data: makeInitial() as any });
    }
  });

  $effect(() => {
    if (open && preselectedWishlistId) {
      $form.wishlistId = preselectedWishlistId;
    }
  });

  onMount(() => void loadManufacturers());

  async function loadManufacturers() {
    isLoadingData = true;
    loadFailed = false;
    try {
      manufacturers = await commands.getManufacturers();
    } catch (err) {
      console.error('[AddWishlistItemDrawer] Failed to load the manufacturers:', err);
      loadFailed = true;
    } finally {
      isLoadingData = false;
    }
  }

  function resetAndClose() {
    onClose();
    asyncError = null;
  }

  async function handleSubmit() {
    // eslint-disable-next-line @typescript-eslint/no-explicit-any
    const result = await validateForm({ update: true } as any);
    if (!result.valid) {
      void focusFirstError(formElement);
      return;
    }

    isSubmitting = true;
    asyncError = null;
    try {
      let targetId = $form.wishlistId as string;

      if (($form.newListName as string).trim()) {
        const created = await wishlistService.createWishlist(
          ($form.newListName as string).trim(),
          false,
          true
        );
        if (!created) {
          asyncError = m.wishlist_modal_create_failed();
          return;
        }
        targetId = created.id;
      }

      if (!targetId) {
        asyncError = m.wishlist_modal_select_list_error();
        return;
      }

      const priceAmount = $form.desiredPrice !== null ? ($form.desiredPrice as number) : null;

      const success = await wishlistService.addRailwayModelToWishlist({
        railwayModel: {
          manufacturerId: $form.manufacturerId as string,
          productCode: ($form.productCode as string).trim(),
          description: { [getLocale()]: ($form.description as string).trim() },
          category: $form.category as string,
          scale: $form.scale as string,
          epoch: $form.epoch as string,
          powerMethod: $form.powerMethod as string,
          rollingStocks: []
        },
        wishlistId: targetId,
        priority: $form.priority as WishlistPriority,
        status: null,
        desiredPriceAmount: priceAmount,
        desiredPriceCurrency: priceAmount !== null ? currency : null,
        notes: null,
        addedDate: null
      });

      if (!success) {
        asyncError = m.wishlist_modal_add_failed();
        return;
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
    manufacturers = [...manufacturers, entity];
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

  {#if loadFailed}
    <DrawerLoadError onRetry={() => void loadManufacturers()} />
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
          {manufacturers}
          errors={mappedErrors}
          isLoading={isLoadingData}
          disabled={isSubmitting}
          onQuickAddManufacturer={() => {
            if (!quickAddOpen) quickAddOpen = true;
          }}
        />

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
      disabled={loadFailed}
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
    existingNames={manufacturers.map((entry) => entry.name)}
    onSuccess={(entity) => handleQuickAddSuccess(entity as Manufacturer)}
    onCancel={closeQuickAdd}
    onDirtyChange={(dirty) => (quickAddDirty = dirty)}
  />

  {#snippet footer()}
    <div class="text-xs text-muted-foreground">{m.quick_add_footer_hint()}</div>
  {/snippet}
</QuickAddShell>
