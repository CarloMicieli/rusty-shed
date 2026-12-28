<script lang="ts">
  import { getLocalTimeZone, today } from '@internationalized/date';
  import Store from '@lucide/svelte/icons/store';
  import { defaults, superForm } from 'sveltekit-superforms';
  import { zod4 as zod } from 'sveltekit-superforms/adapters';
  import type { Currency, Seller, SellerView } from '#lib/bindings.ts';
  import { DatePickerInput } from '#lib/components/index.ts';
  import {
    DrawerFooter,
    DrawerHeader,
    DrawerShell,
    FormPrice,
    FormSelect,
    QuickAddShell
  } from '#lib/components/drawer/index.ts';
  import { QuickAddEntityForm } from '#lib/features/quick-add/index.ts';
  import { regionalManager } from '#lib/state/regional.svelte.ts';
  import * as m from '#lib/paraglide/messages.js';
  import { trackedPriceSchema } from '#lib/schemas/tracked-price-form.ts';
  import type { TrackedPriceForm } from '#lib/schemas/tracked-price-form.ts';
  import { getErrorMessage } from '#lib/shared/domain/index.ts';
  import { focusFirstError } from '#lib/utils/first-error.ts';
  import { getWishlistContext } from '../WishlistState.svelte';

  interface Props {
    open?: boolean;
    wishlistId: string;
    itemId: string;
    modelName: string;
    sellers: SellerView[];
    currency: Currency;
    /** A seller was created, whether or not the price is saved */
    onSellerCreated: (seller: Seller) => void;
    onSaved: () => void;
  }

  let {
    open = $bindable(false),
    wishlistId,
    itemId,
    modelName,
    sellers,
    currency,
    onSellerCreated,
    onSaved
  }: Props = $props();

  const formId = $props.id();
  const wishlistState = getWishlistContext();
  const validators = zod(trackedPriceSchema());
  const latestDate = today(getLocalTimeZone());

  let isSaving = $state(false);
  let error = $state<string | null>(null);
  let formElement = $state<HTMLFormElement>();
  let quickAddOpen = $state(false);
  let quickAddDirty = $state(false);

  const { form, errors, tainted, isTainted, reset, validateForm } = superForm(
    defaults(initialValues(), validators),
    { id: formId, SPA: true, dataType: 'json', validators }
  );

  const sellerOptions = $derived(sellers.map(({ id, name }) => ({ value: id, label: name })));

  function initialValues(): TrackedPriceForm {
    return {
      sellerId: '',
      price: null,
      observedOn: today(getLocalTimeZone()).toString()
    };
  }

  $effect.pre(() => {
    if (!open) return;
    error = null;
    reset({ data: initialValues() });
  });

  function closeQuickAdd() {
    if (quickAddDirty && !window.confirm(m.quick_add_dirty_discard_confirm())) return;
    quickAddOpen = false;
    quickAddDirty = false;
  }

  function handleSellerCreated(seller: Seller) {
    onSellerCreated(seller);
    $form.sellerId = seller.id;
    quickAddOpen = false;
    quickAddDirty = false;
  }

  async function handleSubmit(event?: SubmitEvent) {
    event?.preventDefault();
    if (isSaving) return;
    isSaving = true;
    error = null;
    try {
      const { valid, data } = await validateForm({ update: true });
      if (!valid || data.price === null) {
        void focusFirstError(formElement);
        return;
      }
      const result = await wishlistState.trackPrice({
        wishlistId,
        itemId,
        sellerId: data.sellerId,
        priceAmount: data.price,
        priceCurrency: currency,
        observedOn: data.observedOn
      });
      if (!result.ok) {
        console.error('[Wishlist] Failed to save the price:', result.error);
        error = `${m.wishlist_price_error_save()}: ${getErrorMessage(result.error)}`;
        return;
      }
      open = false;
      onSaved();
    } finally {
      isSaving = false;
    }
  }
</script>

<DrawerShell
  {open}
  onClose={() => !isSaving && (open = false)}
  hasChanges={isTainted($tainted)}
  dimmed={quickAddOpen}
  labelledby="track-price-title"
  {error}
>
  {#snippet header({ requestClose })}
    <DrawerHeader
      id="track-price-title"
      title={m.wishlist_price_track()}
      subtitle={modelName}
      icon={Store}
      onClose={requestClose}
      disabled={isSaving}
    />
  {/snippet}

  <form bind:this={formElement} class="space-y-5" novalidate onsubmit={handleSubmit}>
    <!-- Lets Enter submit the form, as the footer is outside of it -->
    <button type="submit" class="hidden" aria-hidden="true" tabindex="-1"></button>
    <FormSelect
      id="track-price-seller"
      label={m.track_purchase_field_seller()}
      options={sellerOptions}
      bind:value={$form.sellerId}
      placeholder={m.wishlist_price_seller_placeholder()}
      error={$errors.sellerId?.[0]}
      disabled={isSaving}
      onQuickAdd={() => (quickAddOpen = true)}
      quickAddLabel={m.quick_add_drawer_title_seller()}
      isSearchable
      required
    />
    <FormPrice
      id="track-price-amount"
      label={m.wishlist_price_field_price()}
      bind:value={$form.price}
      symbol={regionalManager.getCurrencySymbol(currency)}
      placeholder={m.placeholder_amount()}
      error={$errors.price?.[0]}
      disabled={isSaving}
      required
    />
    <div class="space-y-1">
      <label for="track-price-date" class="text-[10px] font-bold text-muted-foreground uppercase">
        {m.wishlist_price_field_date()} *
      </label>
      <DatePickerInput
        id="track-price-date"
        bind:value={$form.observedOn}
        maxValue={latestDate}
        disabled={isSaving}
        aria-invalid={$errors.observedOn ? 'true' : undefined}
        aria-describedby={$errors.observedOn ? 'track-price-date-error' : undefined}
      />
      {#if $errors.observedOn}
        <p id="track-price-date-error" class="text-xs text-destructive">{$errors.observedOn[0]}</p>
      {/if}
    </div>
  </form>

  {#snippet footer({ requestClose })}
    <DrawerFooter
      cancelLabel={m.common_cancel()}
      submitLabel={m.common_save()}
      onCancel={requestClose}
      onSubmit={() => void handleSubmit()}
      submitting={isSaving}
    />
  {/snippet}
</DrawerShell>

<QuickAddShell
  open={quickAddOpen}
  title={m.quick_add_drawer_title_seller()}
  onDismiss={closeQuickAdd}
>
  <QuickAddEntityForm
    target="seller"
    existingNames={sellers.map((seller) => seller.name)}
    onSuccess={(entity) => handleSellerCreated(entity as Seller)}
    onCancel={closeQuickAdd}
    onDirtyChange={(dirty) => (quickAddDirty = dirty)}
  />

  {#snippet footer()}
    <div class="text-xs text-muted-foreground">{m.quick_add_footer_hint()}</div>
  {/snippet}
</QuickAddShell>
