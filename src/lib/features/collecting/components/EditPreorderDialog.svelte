<script lang="ts">
  /** Corrects a preorder that has not arrived yet. Mount it to open it. */
  import type { Currency, PreOrderInfo } from '#lib/bindings.ts';
  import { Button, CurrencyInput, DatePickerInput } from '#lib/components/index.ts';
  import { FormCurrency } from '#lib/components/drawer/index.ts';
  import * as Dialog from '#lib/components/ui/dialog/index.ts';
  import FormDialog from '#lib/components/FormDialog.svelte';
  import { trackChanges } from '#lib/components/drawer/createDrawerForm.svelte.ts';
  import * as m from '#lib/paraglide/messages.js';
  import { purchaseFailureMessage } from '#lib/services/purchase-errors.ts';
  import { regionalManager } from '#lib/state/regional.svelte.ts';
  import { toaster } from '#lib/toaster.ts';
  import { getCollectionContext } from '../CollectionState.svelte';
  import { isDepositAboveTotal } from '../schemas/collection-form';

  interface Props {
    itemId: string;
    preorder: PreOrderInfo;
    onClose: () => void;
    onSaved?: () => Promise<void>;
  }

  const { itemId, preorder, onClose, onSaved }: Props = $props();

  const collectionState = getCollectionContext();

  /** Where the form starts from; what is saved meanwhile doesn't replace what was typed */
  function initialValues() {
    return {
      // Zero means that the amount is not known
      deposit: Number(preorder.deposit.amount) || null,
      total: Number(preorder.totalPrice.amount) || null,
      currency: preorder.totalPrice.currency as Currency,
      expectedDate: preorder.expectedDate ?? null
    };
  }

  const values = $state(initialValues());
  const changes = trackChanges(() => values);
  let isSaving = $state(false);
  let errorMessage = $state<string | null>(null);

  const isDepositTooHigh = $derived(
    isDepositAboveTotal({
      purchaseType: 'PREORDER',
      priceCurrency: values.currency,
      depositAmount: values.deposit,
      depositCurrency: null,
      preorderTotalAmount: values.total,
      preorderTotalCurrency: null
    })
  );
  const symbol = $derived(regionalManager.getCurrencySymbol(values.currency));

  async function save(event: SubmitEvent) {
    event.preventDefault();
    // The fields already tell what is wrong
    if (isSaving || isDepositTooHigh) return;
    if (Number.isNaN(values.deposit) || Number.isNaN(values.total)) return;

    isSaving = true;
    errorMessage = null;
    const result = await collectionState.updateItem(itemId, {
      kind: 'preorder',
      data: {
        deposit_amount: values.deposit ?? 0,
        total_amount: values.total ?? 0,
        currency: values.currency,
        expected_date: values.expectedDate
      }
    });
    if (result.ok) await onSaved?.();
    isSaving = false;

    if (!result.ok) {
      errorMessage = purchaseFailureMessage(result.error, m.collection_item_error());
      return;
    }
    toaster.success(m.collection_item_preorder_saved(), { duration: 3000 });
    onClose();
  }

  const labelClass = 'mb-1 block text-sm text-muted-foreground';
</script>

<FormDialog hasChanges={changes.hasChanges} isBusy={isSaving} {onClose}>
  {#snippet children({ requestClose })}
    <form class="space-y-4" onsubmit={save}>
      <div class="space-y-1">
        <Dialog.Title class="text-lg font-semibold">
          {m.collection_item_preorder_edit()}
        </Dialog.Title>
        <Dialog.Description class="text-sm text-muted-foreground">
          {m.collection_item_preorder_edit_description()}
        </Dialog.Description>
      </div>

      <div class="grid gap-4 sm:grid-cols-2">
        <div>
          <label for="preorder-total" class={labelClass}>
            {m.collection_item_preorder_total()}
          </label>
          <CurrencyInput
            id="preorder-total"
            bind:value={values.total}
            {symbol}
            disabled={isSaving}
            class="w-full"
            label={m.collection_item_preorder_total()}
          />
        </div>
        <div>
          <label for="preorder-deposit" class={labelClass}>
            {m.collection_item_preorder_deposit()}
          </label>
          <CurrencyInput
            id="preorder-deposit"
            bind:value={values.deposit}
            {symbol}
            disabled={isSaving}
            class="w-full"
            label={m.collection_item_preorder_deposit()}
          />
          {#if isDepositTooHigh}
            <p class="mt-1 text-xs text-destructive" role="alert">
              {m.add_model_deposit_above_total()}
            </p>
          {/if}
        </div>
      </div>

      <FormCurrency
        id="preorder-currency"
        bind:value={values.currency}
        disabled={isSaving}
        isPreorder
      />

      <div>
        <label for="preorder-expected" class={labelClass}>
          {m.collection_item_preorder_expected_date()}
        </label>
        <DatePickerInput
          id="preorder-expected"
          bind:value={values.expectedDate}
          disabled={isSaving}
          placeholder="—"
          class="w-full"
        />
        {#if values.expectedDate}
          <Button
            variant="ghost"
            size="sm"
            class="mt-1"
            disabled={isSaving}
            onclick={() => (values.expectedDate = null)}
          >
            {m.collection_item_preorder_remove_date()}
          </Button>
        {/if}
      </div>

      {#if errorMessage}
        <p class="text-xs text-destructive" role="alert">{errorMessage}</p>
      {/if}

      <div class="flex justify-end gap-2">
        <Button variant="ghost" onclick={requestClose} disabled={isSaving}>
          {m.common_cancel()}
        </Button>
        <Button type="submit" variant="rusty" disabled={isSaving}>
          {m.common_save()}
        </Button>
      </div>
    </form>
  {/snippet}
</FormDialog>
