<script lang="ts">
  import { preferredCurrency } from '#lib/utils/preferred-currency.ts';
  import { purchaseFailureMessage } from '#lib/services/purchase-errors.ts';
  import { onMount, untrack } from 'svelte';
  import { getLocalTimeZone, today } from '@internationalized/date';
  import type { PublicationPurchase, PublicationView } from '#lib/bindings.ts';
  import { Button, DatePickerInput } from '#lib/components/index.ts';
  import { FormCurrency, FormPrice, FormSelect } from '#lib/components/drawer/index.ts';
  import * as Dialog from '#lib/components/ui/dialog/index.ts';
  import { regionalManager } from '#lib/state/regional.svelte.ts';
  import * as m from '#lib/paraglide/messages.js';
  import { publicationPurchaseSchema } from '../schemas/publication-forms';
  import type { SafeResult } from '#lib/shared/domain/index.ts';
  import { getPublicationsContext } from '../PublicationsState.svelte';
  import { publicationTitle } from '../utils/publications';
  import { sellerOptions } from '#lib/utils/favourite-options.ts';
  import type { SelectOption } from '#lib/types/select-option.ts';

  interface Props {
    item: PublicationView;
    onSave: (purchase: PublicationPurchase) => Promise<SafeResult<unknown>>;
    onClose: () => void;
  }

  const { item, onSave, onClose }: Props = $props();

  const id = $props.id();
  const publications = getPublicationsContext();
  const current = untrack(() => item.purchase);
  let currency = $state(current?.price.currency ?? preferredCurrency());

  let price = $state(current?.price.amount ?? null);
  let sellerId = $state(current?.sellerId ?? '');
  let purchaseDate = $state(
    current?.purchaseDate ??
      untrack(() => item.ownership?.acquiredAt) ??
      today(getLocalTimeZone()).toString()
  );
  let sellers = $state.raw<SelectOption[]>(
    current?.sellerId ? [{ value: current.sellerId, label: current.sellerName ?? '' }] : []
  );
  let isSubmitted = $state(false);
  let isSaving = $state(false);
  let error = $state<string | null>(null);

  const result = $derived(publicationPurchaseSchema().safeParse({ price, purchaseDate }));
  const errorFor = (field: string) =>
    isSubmitted ? result.error?.issues.find(({ path }) => path[0] === field)?.message : undefined;

  onMount(async () => {
    const result = await publications.loadSellers();
    if (result.ok) sellers = sellerOptions(result.data);
    else error = m.scenery_error_load_form();
  });

  async function handleSubmit(event: SubmitEvent) {
    event.preventDefault();
    if (isSaving) return;
    isSubmitted = true;
    if (!result.success || price === null) return;
    isSaving = true;
    error = null;
    const saved = await onSave({
      price: { amount: price, currency },
      sellerId: sellerId || null,
      purchaseDate
    });
    isSaving = false;
    if (saved.ok) onClose();
    else error = purchaseFailureMessage(saved.error, m.scenery_error_save_purchase());
  }
</script>

<Dialog.Root open onOpenChange={(open) => !open && onClose()}>
  <Dialog.Content class="sm:max-w-md">
    <Dialog.Header>
      <Dialog.Title>
        {current ? m.publications_purchase_edit() : m.publications_purchase_add()}
      </Dialog.Title>
      <Dialog.Description>{publicationTitle(item.publication)}</Dialog.Description>
    </Dialog.Header>
    <form class="space-y-6" novalidate onsubmit={handleSubmit}>
      <FormPrice
        id={`${id}-price`}
        label={m.publications_purchase_price()}
        bind:value={price}
        symbol={regionalManager.getCurrencySymbol(currency)}
        placeholder={m.placeholder_amount()}
        error={errorFor('price')}
        disabled={isSaving}
        required
      />
      <FormCurrency id={`${id}-currency`} bind:value={currency} disabled={isSaving} />
      <FormSelect
        id={`${id}-seller`}
        label={m.track_purchase_field_seller()}
        options={sellers}
        bind:value={sellerId}
        emptyOption={{ value: '', label: m.track_purchase_field_no_seller() }}
        disabled={isSaving}
        isSearchable
      />
      <div class="space-y-1">
        <label for={`${id}-date`} class="text-[10px] font-bold text-muted-foreground uppercase">
          {m.track_purchase_field_transaction_date()} *
        </label>
        <DatePickerInput
          id={`${id}-date`}
          bind:value={purchaseDate}
          maxValue={today(getLocalTimeZone())}
          disabled={isSaving}
        />
        {#if errorFor('purchaseDate')}
          <p class="text-xs text-destructive">{errorFor('purchaseDate')}</p>
        {/if}
      </div>
      {#if error}<p class="text-sm text-destructive" role="alert">{error}</p>{/if}
      <div class="flex justify-end gap-3">
        <Button type="button" variant="ghost" class="h-11 md:h-9" onclick={onClose}>
          {m.common_cancel()}
        </Button>
        <Button type="submit" class="h-11 md:h-9" disabled={isSaving}>{m.common_save()}</Button>
      </div>
    </form>
  </Dialog.Content>
</Dialog.Root>
