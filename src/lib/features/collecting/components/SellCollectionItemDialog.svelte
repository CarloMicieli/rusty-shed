<script lang="ts">
  import { untrack } from 'svelte';
  import { getLocalTimeZone, today } from '@internationalized/date';
  import FormDialog from '#lib/components/FormDialog.svelte';
  import { trackChanges } from '#lib/components/drawer/createDrawerForm.svelte.ts';
  import * as Dialog from '#lib/components/ui/dialog/index.ts';
  import { Button, CurrencyInput, DatePickerInput } from '#lib/components/index.ts';
  import FormationUseWarning from '#lib/components/FormationUseWarning.svelte';
  import SearchableSelect from '#lib/components/SearchableSelect.svelte';
  import type { SellerView, SoldInfo } from '#lib/bindings.ts';
  import { getCollectionContext } from '../CollectionState.svelte';
  import * as m from '#lib/paraglide/messages.js';
  import { regionalManager } from '#lib/state/regional.svelte.ts';
  import { todayIsoDate } from '#lib/utils/local-date.ts';
  import { sellerOptions } from '#lib/utils/favourite-options.ts';

  const collectionState = getCollectionContext();

  interface Props {
    open: boolean;
    itemId: string;
    /** Its vehicles, to say which train formations use them */
    vehicleIds?: string[];
    defaultCurrency?: string;
    /** When the item was bought: it can't be sold before that day */
    purchaseDate?: string | null;
    /** The sale to correct, when the item is already sold */
    sale?: SoldInfo | null;
    /** Who the item can be sold to */
    buyers?: SellerView[];
    onClose: () => void;
    onSold?: () => Promise<void>;
  }

  let {
    open,
    itemId,
    vehicleIds = [],
    defaultCurrency = 'EUR',
    purchaseDate = null,
    sale = null,
    buyers = [],
    onClose,
    onSold
  }: Props = $props();

  let saleDate = $state<string | null>(todayIsoDate());
  let amountCents = $state<number | null>(null);
  let currency = $state('EUR');
  let buyerId = $state('');
  const changes = trackChanges(() => ({ saleDate, amountCents, currency, buyerId }));
  let isSubmitting = $state(false);
  let errorMessage = $state<string | null>(null);

  const dateError = $derived(
    saleDate && purchaseDate && saleDate < purchaseDate
      ? m.collection_item_sell_error_before_purchase({
          date: regionalManager.formatDate(purchaseDate)
        })
      : null
  );

  $effect(() => {
    // On opening and not on closing: whatever closed the dialog, the price field can still write
    // its text back when it loses the focus
    if (sellingItemId !== null) untrack(resetForm);
  });

  /** The item being sold, null while the dialog is closed */
  const sellingItemId = $derived(open ? itemId : null);

  function resetForm() {
    saleDate = sale?.saleDate ?? todayIsoDate();
    amountCents = sale ? Number(sale.salePrice.amount) : null;
    currency = sale?.salePrice.currency ?? defaultCurrency;
    buyerId = sale?.buyer ?? '';
    errorMessage = null;
    isSubmitting = false;
    changes.reset();
  }

  async function submitSale() {
    if (isSubmitting) return;

    if (!saleDate) {
      errorMessage = m.collection_item_sell_error_date_required();
      return;
    }

    // The message is already next to the date
    if (dateError) return;

    if (amountCents === null) {
      errorMessage = m.collection_item_sell_error_amount_required();
      return;
    }

    if (amountCents < 0) {
      errorMessage = m.collection_item_sell_error_amount_negative();
      return;
    }

    errorMessage = null;
    // The field tells that the text can't be read
    if (Number.isNaN(amountCents)) return;

    isSubmitting = true;

    const entered = { saleDate, amount: amountCents, currency, buyerId: buyerId || null };
    const result = sale
      ? await collectionState.updateItem(itemId, { kind: 'sale', data: { sale: entered } })
      : await collectionState.sellItem({ itemId, ...entered });
    if (result.ok) await onSold?.();
    isSubmitting = false;

    if (result.ok) onClose();
    else errorMessage = m.collection_item_sell_error_generic();
  }
</script>

<FormDialog {open} hasChanges={changes.hasChanges} isBusy={isSubmitting} {onClose}>
  {#snippet children({ requestClose })}
    <div class="space-y-4 p-6">
      <div class="space-y-1">
        <Dialog.Title class="text-lg font-semibold">
          {sale ? m.collection_item_sale_edit() : m.collection_item_sell_dialog_title()}
        </Dialog.Title>
        <Dialog.Description class="text-sm text-muted-foreground">
          {sale
            ? m.collection_item_sale_edit_description()
            : m.collection_item_sell_dialog_description()}
        </Dialog.Description>
        {#if !sale}
          <FormationUseWarning {vehicleIds} />
        {/if}
      </div>

      <div class="space-y-3">
        <div class="space-y-1">
          <p class="text-xs font-medium tracking-wide text-muted-foreground uppercase">
            {m.collection_item_sale_date()}
          </p>
          <DatePickerInput
            bind:value={saleDate}
            maxValue={today(getLocalTimeZone())}
            placeholder="—"
          />
          {#if dateError}
            <p class="text-xs text-destructive" role="alert">{dateError}</p>
          {/if}
        </div>

        <div class="space-y-1">
          <p class="text-xs font-medium tracking-wide text-muted-foreground uppercase">
            {m.collection_item_sale_price()}
          </p>
          <CurrencyInput
            bind:value={amountCents}
            symbol={regionalManager.getCurrencySymbol(currency)}
            disabled={isSubmitting}
            class="w-full"
            label={m.collection_item_sale_price()}
          />
        </div>

        <div class="space-y-1">
          <p class="text-xs font-medium tracking-wide text-muted-foreground uppercase">
            {m.collection_item_sale_buyer_id()}
          </p>
          <SearchableSelect
            bind:value={buyerId}
            options={sellerOptions(buyers)}
            emptyOption={{ value: '', label: m.collection_item_not_recorded() }}
            disabled={isSubmitting}
            placeholder={m.collection_item_sale_buyer_placeholder()}
          />
        </div>
      </div>

      {#if errorMessage}
        <p class="text-xs text-destructive" role="alert">{errorMessage}</p>
      {/if}

      <div class="flex justify-end gap-2">
        <Button variant="ghost" onclick={requestClose} disabled={isSubmitting}>
          {m.collection_item_sell_dialog_cancel()}
        </Button>
        <Button variant="rusty" onclick={submitSale} disabled={isSubmitting}>
          {sale ? m.common_save() : m.collection_item_sell_dialog_submit()}
        </Button>
      </div>
    </div>
  {/snippet}
</FormDialog>
