<script lang="ts">
  import { preferredCurrency } from '#lib/utils/preferred-currency.ts';
  import { onMount } from 'svelte';
  import { getLocalTimeZone, today } from '@internationalized/date';
  import ShoppingCart from '@lucide/svelte/icons/shopping-cart';
  import type { Currency, DecoderPurchaseView, SellerView } from '#lib/bindings.ts';
  import { DatePickerInput } from '#lib/components/index.ts';
  import {
    DrawerFooter,
    DrawerHeader,
    DrawerShell,
    FormInput,
    FormCurrency,
    FormPrice,
    FormSelect,
    QuickAddShell
  } from '#lib/components/drawer/index.ts';
  import { createDrawerForm } from '#lib/components/drawer/createDrawerForm.svelte.ts';
  import {
    QuickAddEntityForm,
    SellerSelect,
    type QuickAddEntity
  } from '#lib/features/quick-add/index.ts';
  import { regionalManager } from '#lib/state/regional.svelte.ts';
  import * as m from '#lib/paraglide/messages.js';
  import {
    decoderPurchaseSchema,
    type DecoderPurchaseFormData
  } from '#lib/schemas/decoder-purchase-form.ts';
  import { getErrorMessage, type NormalizedError } from '#lib/shared/domain/index.ts';
  import { toaster } from '#lib/toaster.ts';
  import type { DccManagementState } from '../DccManagementState.svelte';
  import type { NamedDecoder } from '../services/DccService';
  import { decoderLabel, interfaceLabel } from '../utils/digital-vehicles';
  import DecoderFormDrawer from './DecoderFormDrawer.svelte';

  interface Props {
    roster: DccManagementState;
    /** The purchase to correct, or null to record a new one */
    purchase: DecoderPurchaseView | null;
    /** The decoder that a new purchase starts with */
    decoderId?: string;
    onClose: () => void;
    onSaved?: () => void;
  }

  const { roster, purchase, decoderId: startingDecoder = '', onClose, onSaved }: Props = $props();

  type FormValues = Omit<DecoderPurchaseFormData, 'quantity' | 'unitPrice'> & {
    quantity: number | null;
    unitPrice: number | null;
    currency: Currency;
  };

  interface Option {
    value: string;
    label: string;
  }

  let decoders = $state.raw<Option[]>([]);
  let sellers = $state.raw<Pick<SellerView, 'id' | 'name' | 'isFavourite'>[]>([]);
  let decoderOpen = $state(false);
  let sellerOpen = $state(false);
  let sellerDirty = $state(false);
  let isLoading = $state(true);
  let loadFailed = $state(false);
  let isSubmitting = $state(false);
  let error = $state<string | null>(null);

  const form = createDrawerForm({
    initial: (): FormValues => ({
      decoderId: purchase?.decoder.id ?? startingDecoder,
      quantity: purchase?.quantity ?? 1,
      unitPrice: purchase?.unitPrice.amount ?? null,
      currency: purchase?.unitPrice.currency ?? preferredCurrency(),
      sellerId: purchase?.sellerId ?? '',
      purchaseDate: purchase?.purchaseDate ?? today(getLocalTimeZone()).toString()
    }),
    validate: (values) => {
      const issues = decoderPurchaseSchema.safeParse(values).error?.issues ?? [];
      const messageFor = (field: keyof FormValues) =>
        issues.find((issue) => issue.path[0] === field)?.message;
      return {
        decoderId: messageFor('decoderId'),
        quantity: messageFor('quantity') ?? unitsInUse(values),
        unitPrice: messageFor('unitPrice'),
        purchaseDate: messageFor('purchaseDate')
      };
    }
  });

  const currency = $derived(form.values.currency);
  const total = $derived((form.values.unitPrice ?? 0) * (form.values.quantity ?? 0));

  /** A purchase can't lose the units that are already in the vehicles */
  function unitsInUse({ decoderId, quantity }: FormValues): string | undefined {
    if (!purchase) return undefined;
    const kept = decoderId === purchase.decoder.id ? (quantity ?? 0) : 0;
    const lost = purchase.quantity - kept;
    return lost > 0 && lost > roster.availableUnits(purchase.decoder.id)
      ? m.decoder_purchase_in_use()
      : undefined;
  }

  onMount(async () => {
    const [allDecoders, allSellers] = await Promise.all([
      roster.loadDecoders(),
      roster.loadSellers()
    ]);
    isLoading = false;
    if (!allDecoders.ok) return showLoadFailure(allDecoders.error);
    if (!allSellers.ok) return showLoadFailure(allSellers.error);
    decoders = allDecoders.data.map(toOption);
    sellers = allSellers.data;
  });

  function toOption(decoder: NamedDecoder): Option {
    const { id, manufacturer, productCode, decoderType, decoderInterface } = decoder;
    const label = [
      decoderLabel(manufacturer, productCode, decoderType),
      interfaceLabel(decoderInterface)
    ];
    return { value: id, label: label.filter(Boolean).join(' · ') };
  }

  async function handleDecoderCreated(id: string) {
    decoderOpen = false;
    const result = await roster.loadDecoders();
    if (!result.ok) {
      error = getErrorMessage(result.error);
      return;
    }
    decoders = result.data.map(toOption);
    form.values.decoderId = id;
  }

  function showLoadFailure(failure: NormalizedError) {
    loadFailed = true;
    error = getErrorMessage(failure);
  }

  function closeSeller() {
    if (sellerDirty && !window.confirm(m.quick_add_dirty_discard_confirm())) return;
    sellerOpen = false;
    sellerDirty = false;
  }

  function handleSellerSaved({ id, name }: QuickAddEntity) {
    sellers = [...sellers, { id, name, isFavourite: false }];
    form.values.sellerId = id;
    sellerOpen = false;
    sellerDirty = false;
  }

  async function handleSubmit() {
    if (isSubmitting || isLoading || loadFailed) return;
    form.touch();
    const { decoderId, quantity, unitPrice, sellerId, purchaseDate } = form.values;
    if (!form.isValid || quantity === null || unitPrice === null) return;

    isSubmitting = true;
    error = null;
    const result = await roster.savePurchase(purchase?.id ?? null, {
      decoderId,
      quantity,
      unitPrice: { amount: unitPrice, currency },
      sellerId: sellerId || null,
      purchaseDate
    });
    isSubmitting = false;
    if (!result.ok) {
      error = getErrorMessage(result.error);
      return;
    }
    toaster.success({ title: m.decoder_purchase_saved(), duration: 3000 });
    onSaved?.();
    onClose();
  }
</script>

<DrawerShell
  open
  onClose={() => !isSubmitting && onClose()}
  size="md"
  hasChanges={form.isDirty}
  labelledby="decoder-purchase-title"
  {error}
>
  {#snippet header({ requestClose })}
    <DrawerHeader
      id="decoder-purchase-title"
      title={purchase ? m.decoder_purchase_edit() : m.decoder_purchase_record()}
      subtitle={m.dcc_management_title()}
      icon={ShoppingCart}
      onClose={requestClose}
    />
  {/snippet}

  <form
    class="space-y-6"
    novalidate
    onsubmit={(event) => {
      event.preventDefault();
      void handleSubmit();
    }}
  >
    <!-- Lets Enter submit the form; the visible button is in the footer -->
    <button type="submit" class="hidden" aria-hidden="true" tabindex="-1"></button>

    <FormSelect
      id="decoder-purchase-decoder"
      label={m.dcc_management_decoder_label()}
      options={decoders}
      bind:value={form.values.decoderId}
      placeholder={isLoading ? m.app_loading() : m.form_new_model_select_placeholder()}
      error={form.errors.decoderId}
      disabled={isLoading || isSubmitting}
      isSearchable
      required
      onQuickAdd={() => (decoderOpen = true)}
      quickAddLabel={m.decoder_create()}
    />
    <div class="grid grid-cols-2 gap-4">
      <FormInput
        id="decoder-purchase-quantity"
        type="number"
        min="1"
        label={m.track_purchase_field_quantity()}
        value={form.values.quantity}
        oninput={(event) => {
          const number = event.currentTarget.valueAsNumber;
          form.values.quantity = Number.isNaN(number) ? null : number;
        }}
        error={form.errors.quantity}
        disabled={isSubmitting}
        required
      />
      <div>
        <FormPrice
          id="decoder-purchase-price"
          label={m.track_purchase_field_market_price()}
          bind:value={form.values.unitPrice}
          symbol={regionalManager.getCurrencySymbol(currency)}
          placeholder={m.placeholder_amount()}
          error={form.errors.unitPrice}
          disabled={isSubmitting}
          required
        />
        {#if (form.values.quantity ?? 0) > 1 && form.values.unitPrice}
          <p class="mt-1 text-xs text-muted-foreground">
            {m.track_purchase_total()}: {regionalManager.formatCurrencyWith(total, currency)}
          </p>
        {/if}
      </div>
    </div>
    <FormCurrency
      id="decoder-purchase-currency"
      bind:value={form.values.currency}
      disabled={isSubmitting}
    />
    <SellerSelect
      id="decoder-purchase-seller"
      {sellers}
      bind:value={form.values.sellerId}
      disabled={isLoading || isSubmitting}
      onQuickAdd={() => (sellerOpen = true)}
    />
    <div class="space-y-1">
      <label
        for="decoder-purchase-date"
        class="text-[10px] font-bold text-muted-foreground uppercase"
      >
        {m.track_purchase_field_transaction_date()} *
      </label>
      <DatePickerInput
        id="decoder-purchase-date"
        bind:value={form.values.purchaseDate}
        maxValue={today(getLocalTimeZone())}
        disabled={isSubmitting}
      />
      {#if form.errors.purchaseDate}
        <p class="text-xs text-destructive">{form.errors.purchaseDate}</p>
      {/if}
    </div>
  </form>

  {#snippet footer({ requestClose })}
    <DrawerFooter
      cancelLabel={m.action_cancel()}
      submitLabel={m.dcc_management_save()}
      onCancel={requestClose}
      onSubmit={() => void handleSubmit()}
      submitting={isSubmitting}
      disabled={loadFailed}
      {isLoading}
    />
  {/snippet}
</DrawerShell>

{#if decoderOpen}
  <DecoderFormDrawer
    onClose={() => (decoderOpen = false)}
    onSaved={(id) => void handleDecoderCreated(id)}
  />
{/if}

<QuickAddShell open={sellerOpen} title={m.quick_add_drawer_title_seller()} onDismiss={closeSeller}>
  {#if sellerOpen}
    <QuickAddEntityForm
      target="seller"
      existingNames={sellers.map(({ name }) => name)}
      onSuccess={handleSellerSaved}
      onCancel={closeSeller}
      onDirtyChange={(dirty) => (sellerDirty = dirty)}
    />
  {/if}

  {#snippet footer()}
    <div class="text-xs text-muted-foreground">{m.quick_add_footer_hint()}</div>
  {/snippet}
</QuickAddShell>
