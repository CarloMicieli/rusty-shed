<script lang="ts">
  import { preferredCurrency } from '#lib/utils/preferred-currency.ts';
  import { getLocalTimeZone, today } from '@internationalized/date';
  import { todayIsoDate } from '#lib/utils/local-date.ts';
  import { purchaseFailureMessage } from '#lib/services/purchase-errors.ts';
  import { currencyOptions } from '#lib/utils/enum-options.ts';
  import { onMount } from 'svelte';
  import InPlaceEdit from '#lib/components/InPlaceEdit.svelte';
  import InPlaceSelectEdit from '#lib/components/InPlaceSelectEdit.svelte';
  import { Badge } from '#lib/components/ui/badge/index.ts';
  import { getErrorMessage, type SafeResult } from '#lib/shared/domain/index.ts';
  import { toaster } from '#lib/toaster.ts';
  import * as m from '#lib/paraglide/messages.js';
  import { Button, CurrencyInput, DatePickerInput } from '#lib/components/index.ts';
  import CollectionItemConditions from './CollectionItemConditions.svelte';
  import EditPreorderDialog from './EditPreorderDialog.svelte';
  import SellCollectionItemDialog from './SellCollectionItemDialog.svelte';
  import UndoSaleButton from './UndoSaleButton.svelte';
  import { regionalManager } from '#lib/state/regional.svelte.ts';
  import type {
    Currency,
    CollectionItemView,
    CollectionItemUpdateArgs,
    SellerView
  } from '#lib/bindings.ts';
  import { getCollectionContext } from '../CollectionState.svelte';
  import { SellerOptions } from './CollectionFormStates.svelte';
  import { createSellerNamed } from '#lib/features/quick-add/index.ts';
  import type { CreateOption } from '#lib/types/select-option.ts';
  import { sellerOptions } from '#lib/utils/favourite-options.ts';

  const collectionState = getCollectionContext();

  interface Props {
    item: CollectionItemView;
    seller: SellerView | null;
    onItemUpdated?: () => Promise<void>;
  }

  let { item, seller, onItemUpdated }: Props = $props();

  let isReceiving = $state(false);

  let isPriceEditing = $state(false);
  let isSavingPrice = $state(false);
  let priceError = $state<string | null>(null);
  let priceDraftCents = $state<number | null>(null);
  let priceCurrencyDraft = $state<Currency>(preferredCurrency());
  let dateError = $state<string | null>(null);
  let dateAttempt = $state(0);
  let showSellDialog = $state(false);
  let showPreorderDialog = $state(false);

  const sellerChoice = new SellerOptions();

  const purchasedInfo = $derived(
    item.purchaseInfo?.kind === 'purchased' ? item.purchaseInfo.data : null
  );
  const soldInfo = $derived(item.purchaseInfo?.kind === 'sold' ? item.purchaseInfo.data : null);
  const preorderedInfo = $derived(
    item.purchaseInfo?.kind === 'preOrdered' ? item.purchaseInfo.data : null
  );
  const isPreordered = $derived(item.purchaseInfo?.kind === 'preOrdered');
  const isSold = $derived(item.removedDate !== null || item.purchaseInfo?.kind === 'sold');
  const acquisitionPrice = $derived.by(() => {
    if (purchasedInfo?.price) return purchasedInfo.price;
    if (soldInfo?.purchasePrice) return soldInfo.purchasePrice;
    return null;
  });
  /** What was paid, in the currency of the user when it is known */
  const purchaseValue = $derived(item.conversion?.value ?? acquisitionPrice);
  const isLeftOut = $derived(
    purchaseValue !== null && purchaseValue.currency !== preferredCurrency()
  );
  const acquisitionDate = $derived.by(() => {
    if (purchasedInfo?.purchaseDate) return purchasedInfo.purchaseDate;
    if (soldInfo?.purchaseDate) return soldInfo.purchaseDate;
    return null;
  });
  /** Sales stored before the order of the dates was checked: the purchase date can be corrected */
  const isSoldBeforePurchase = $derived(
    soldInfo !== null && soldInfo.purchaseDate > soldInfo.saleDate
  );
  const preorderRemainingBalance = $derived.by(() => {
    if (!preorderedInfo) return null;
    return Number(preorderedInfo.totalPrice.amount) - Number(preorderedInfo.deposit.amount);
  });

  const buyerName = $derived(
    sellerChoice.sellers.find(({ id }) => id === soldInfo?.buyer)?.name ?? null
  );

  onMount(() => void sellerChoice.load());

  async function saveUpdate(update: CollectionItemUpdateArgs): Promise<SafeResult<null>> {
    const result = await collectionState.updateItem(item.id, update);
    if (result.ok) await onItemUpdated?.();
    return result;
  }

  /** For the editors in place: throwing keeps them open, with their message */
  async function saveOrThrow(update: CollectionItemUpdateArgs): Promise<void> {
    const result = await saveUpdate(update);
    if (!result.ok) throw new Error(result.error.message);
  }

  async function savePurchaseDate(purchaseDate: string | null): Promise<void> {
    dateError = null;
    if (soldInfo && purchaseDate && purchaseDate > soldInfo.saleDate) {
      // The message below the date tells why, and the picker goes back to the saved day
      dateAttempt += 1;
      return;
    }
    const result = await saveUpdate({
      kind: 'purchaseDate',
      data: { purchase_date: purchaseDate }
    });
    if (result.ok) return;
    dateError = purchaseFailureMessage(result.error, m.collection_item_error());
    // The picker shows the day that was chosen: it goes back to the one that is saved
    dateAttempt += 1;
  }

  async function saveNotes(value: string): Promise<void> {
    const notes = value.trim();
    await saveOrThrow({
      kind: 'notes',
      data: { notes: notes.length > 0 ? notes : null }
    });
  }

  function startEditingPrice() {
    if (isSavingPrice || isSold) return;
    priceError = null;
    const currentPrice = acquisitionPrice;
    priceDraftCents = currentPrice ? Number(currentPrice.amount) : null;
    priceCurrencyDraft = currentPrice?.currency ?? preferredCurrency();
    isPriceEditing = true;
  }

  async function handlePriceKeydown(e: KeyboardEvent) {
    if (e.key === 'Enter') {
      void savePrice();
    } else if (e.key === 'Escape') {
      isPriceEditing = false;
      priceError = null;
    }
  }

  async function savePrice(): Promise<void> {
    if (isSavingPrice || !isPriceEditing || isSold) return;
    // The field tells that the text can't be read
    if (Number.isNaN(priceDraftCents)) return;

    priceError = null;
    if (priceDraftCents !== null && priceDraftCents < 0) {
      priceError = m.collection_item_error();
      return;
    }

    isSavingPrice = true;
    const result = await saveUpdate({
      kind: 'price',
      data:
        priceDraftCents === null
          ? { amount: null, currency: null }
          : { amount: priceDraftCents, currency: priceCurrencyDraft }
    });
    isSavingPrice = false;

    if (!result.ok) {
      priceError = purchaseFailureMessage(result.error, m.collection_item_error());
      return;
    }
    isPriceEditing = false;
    priceDraftCents = null;
  }

  const sellerChoices = $derived([
    { value: '', label: m.collection_item_not_recorded() },
    ...sellerOptions(sellerChoice.sellers)
  ]);

  const createSeller: CreateOption = async (name) => {
    const result = await createSellerNamed(name);
    if (!result.ok) return result;
    void sellerChoice.load();
    return { ok: true, value: result.created.id };
  };

  async function handleReceivePreorder() {
    if (isReceiving) return;
    isReceiving = true;
    const result = await collectionState.receivePreorder({
      itemId: item.id,
      receivedDate: todayIsoDate()
    });
    if (result.ok) {
      toaster.success(m.collection_item_receive_action(), { duration: 3000 });
      await onItemUpdated?.();
    } else {
      toaster.error(getErrorMessage(result.error), { duration: 5000 });
    }
    isReceiving = false;
  }
</script>

{#snippet row(label: string, value: string, strong = false)}
  <div class="flex justify-between gap-4 py-2">
    <dt class="text-muted-foreground">{label}</dt>
    <dd class={['text-right', strong && 'font-semibold']}>{value}</dd>
  </div>
{/snippet}

<section class="rounded-lg border border-border bg-card p-4 pb-1">
  <div class="flex items-center justify-between gap-3">
    <h2 class="text-base font-semibold text-foreground">
      {m.collection_item_section_acquisition()}
    </h2>
    <Badge variant="outline">
      {#if isSold}
        {m.collection_item_status_sold()}
      {:else if isPreordered}
        {m.collection_item_status_preordered()}
      {:else}
        {m.collection_item_status_owned()}
      {/if}
    </Badge>
  </div>

  {#if preorderedInfo}
    <dl class="mt-2 divide-y divide-border text-sm text-foreground">
      {@render row(
        m.collection_item_preorder_expected_date(),
        preorderedInfo.expectedDate
          ? regionalManager.formatDate(preorderedInfo.expectedDate)
          : m.collection_item_not_recorded()
      )}
      {@render row(
        m.collection_item_preorder_total(),
        regionalManager.formatCurrencyWith(
          preorderedInfo.totalPrice.amount,
          preorderedInfo.totalPrice.currency
        )
      )}
      {@render row(
        m.collection_item_preorder_deposit(),
        regionalManager.formatCurrencyWith(
          preorderedInfo.deposit.amount,
          preorderedInfo.deposit.currency
        )
      )}
      {#if preorderRemainingBalance !== null && preorderRemainingBalance > 0}
        {@render row(
          m.collection_item_preorder_remaining_balance(),
          regionalManager.formatCurrencyWith(
            preorderRemainingBalance,
            preorderedInfo.totalPrice.currency
          ),
          true
        )}
      {/if}
    </dl>
    <div class="mt-2 mb-3 space-y-2">
      <Button class="w-full" onclick={handleReceivePreorder} disabled={isReceiving}>
        {m.collection_item_receive_action()}
      </Button>
      <Button variant="outline" class="w-full" onclick={() => (showPreorderDialog = true)}>
        {m.collection_item_preorder_edit()}
      </Button>
    </div>
  {:else}
    <div class="mt-3 grid grid-cols-[minmax(0,2fr)_minmax(0,3fr)] gap-4 pb-3">
      <div class="min-w-0">
        <span class="text-xs text-muted-foreground">{m.collection_item_price()}</span>
        {#if isPriceEditing && !isSold}
          <div
            class="space-y-1"
            onfocusout={(event) => {
              const next = event.relatedTarget;
              // Moving between the amount and its currency is still the same change
              if (!(next instanceof Node && event.currentTarget.contains(next))) void savePrice();
            }}
          >
            <CurrencyInput
              bind:value={priceDraftCents}
              symbol={regionalManager.getCurrencySymbol(priceCurrencyDraft)}
              disabled={isSavingPrice}
              onkeydown={handlePriceKeydown}
              class="w-full"
              inputClass="border-primary ring-primary/30"
              label={m.collection_item_price()}
              autofocus
            />
            <!-- Some browsers do not focus a list that is clicked, which would look like leaving -->
            <select
              aria-label={m.currency_label()}
              value={priceCurrencyDraft}
              onchange={(event) => (priceCurrencyDraft = event.currentTarget.value as Currency)}
              disabled={isSavingPrice}
              onpointerdown={(event) => event.currentTarget.focus()}
              onkeydown={handlePriceKeydown}
              class="h-8 w-full rounded-sm border border-border bg-background px-2 text-xs text-foreground focus:border-primary focus:outline-none"
            >
              {#each currencyOptions() as option (option.value)}
                <option value={option.value}>{option.label}</option>
              {/each}
            </select>
            {#if priceError}
              <p class="mt-1 text-xs text-destructive" role="alert">{priceError}</p>
            {/if}
          </div>
        {:else if isSold}
          <div class="-mx-1 flex min-h-8 items-center rounded px-1">
            {#if acquisitionPrice}
              <span class="text-base font-semibold text-foreground">
                {regionalManager.formatCurrencyWith(
                  acquisitionPrice.amount,
                  acquisitionPrice.currency
                )}
              </span>
            {:else}
              <span class="text-xs text-muted-foreground italic">—</span>
            {/if}
          </div>
        {:else}
          <button
            type="button"
            class="-mx-1 flex min-h-8 w-full cursor-pointer items-center rounded px-1 text-left transition-colors duration-150 hover:border hover:border-dashed hover:border-primary/40 hover:bg-primary/15"
            onclick={startEditingPrice}
          >
            {#if acquisitionPrice}
              <span class="text-base font-semibold text-foreground">
                {regionalManager.formatCurrencyWith(
                  acquisitionPrice.amount,
                  acquisitionPrice.currency
                )}
              </span>
            {:else}
              <span class="text-xs text-muted-foreground italic">—</span>
            {/if}
          </button>
        {/if}
      </div>
      <div class="min-w-0">
        <span class="text-xs text-muted-foreground">{m.collection_item_purchase_date()}</span>
        {#if isSold && !isSoldBeforePurchase}
          <p class="flex min-h-8 items-center text-sm text-foreground">
            {acquisitionDate ? regionalManager.formatDate(acquisitionDate) : '—'}
          </p>
        {:else}
          {#key dateAttempt}
            <DatePickerInput
              value={acquisitionDate}
              maxValue={today(getLocalTimeZone())}
              onSelect={(iso: string | null) => void savePurchaseDate(iso)}
              placeholder="—"
              class="h-8 w-full min-w-0 [&>span]:text-xs"
            />
          {/key}
          {#if soldInfo && isSoldBeforePurchase}
            <p class="mt-1 text-xs text-destructive">
              {m.collection_item_purchase_after_sale({
                date: regionalManager.formatDate(soldInfo.saleDate)
              })}
            </p>
          {/if}
          {#if dateError}
            <p class="mt-1 text-xs text-destructive" role="alert">{dateError}</p>
          {/if}
        {/if}
      </div>
    </div>
    {#if item.conversion && acquisitionPrice}
      {const { value, rate, rateDate } = $derived(item.conversion)}
      <p class="pb-3 text-xs text-muted-foreground">
        <span class="font-semibold text-foreground">
          {m.collection_item_conversion({
            value: regionalManager.formatCurrencyWith(value.amount, value.currency)
          })}
        </span>
        {m.collection_item_conversion_rate({
          from: acquisitionPrice.currency,
          rate,
          to: value.currency,
          date: regionalManager.formatDate(rateDate)
        })}
      </p>
    {/if}
    {#if isLeftOut}
      <p class="pb-3 text-xs text-muted-foreground">
        {m.collection_item_not_converted({ currency: preferredCurrency() })}
      </p>
    {/if}
  {/if}

  {#if isSold}
    {const saleDate = $derived(soldInfo?.saleDate ?? item.removedDate)}
    <dl class="divide-y divide-border border-t border-border text-sm text-foreground">
      {@render row(
        m.collection_item_sale_date(),
        saleDate ? regionalManager.formatDate(saleDate) : '—'
      )}
      {@render row(
        m.collection_item_sale_price(),
        soldInfo?.salePrice
          ? regionalManager.formatCurrencyWith(
              soldInfo.salePrice.amount,
              soldInfo.salePrice.currency
            )
          : '—'
      )}
      {#if buyerName}
        {@render row(m.collection_item_sale_buyer_id(), buyerName)}
      {/if}
      {#if soldInfo?.salePrice && purchaseValue?.currency === soldInfo.salePrice.currency}
        {const profitLoss = $derived(
          Number(soldInfo.salePrice.amount) - Number(purchaseValue.amount)
        )}
        {@render row(
          m.collection_item_profit_loss_title(),
          `${profitLoss > 0 ? '+' : ''}${regionalManager.formatCurrencyWith(profitLoss, soldInfo.salePrice.currency)}`,
          true
        )}
      {/if}
    </dl>
    {#if soldInfo}
      <div class="space-y-1 pb-3">
        <Button variant="outline" class="w-full" onclick={() => (showSellDialog = true)}>
          {m.collection_item_sale_edit()}
        </Button>
        <UndoSaleButton itemId={item.id} onUndone={onItemUpdated} />
      </div>
    {/if}
  {/if}

  <dl class="border-t border-border text-sm">
    <div class="flex items-center justify-between gap-4 py-1.5">
      <dt class="text-muted-foreground">{m.collection_item_seller()}</dt>
      <dd class="text-right">
        <InPlaceSelectEdit
          value={seller?.id ?? ''}
          ariaLabel={m.collection_item_seller()}
          displayLabel={seller?.name ?? m.collection_item_not_recorded()}
          options={sellerChoices}
          isSearchable
          onCreate={createSeller}
          placeholder={m.collection_item_not_recorded()}
          onSave={(id) => saveOrThrow({ kind: 'seller', data: { seller_id: id || null } })}
        />
      </dd>
    </div>
  </dl>
  {#if sellerChoice.hasFailed}
    <div class="flex items-center justify-between gap-4 pb-2 text-xs" role="alert">
      <p class="text-destructive">{m.wishlist_price_error_load_sellers()}</p>
      <Button variant="outline" size="sm" onclick={() => void sellerChoice.load()}>
        {m.maintenance_error_retry()}
      </Button>
    </div>
  {/if}

  {#if item.addedDate}
    <dl class="border-t border-border text-sm text-foreground">
      {@render row(m.collection_item_added_date(), regionalManager.formatDate(item.addedDate))}
    </dl>
  {/if}

  {#if !isSold && !isPreordered}
    <div class="border-t border-border py-3">
      <Button variant="outline" class="w-full" onclick={() => (showSellDialog = true)}>
        {m.collection_item_sell_action()}
      </Button>
    </div>
  {/if}

  <div class="border-t border-border pt-3">
    <h3 class="pb-1 font-sans text-sm font-semibold tracking-normal text-foreground normal-case">
      {m.collection_item_section_condition()}
    </h3>
    <CollectionItemConditions {item} {onItemUpdated} />
  </div>

  <div class="border-t border-border py-2">
    <span class="text-sm text-muted-foreground">{m.collection_item_notes()}</span>
    <InPlaceEdit
      value={item.notes ?? ''}
      placeholder={m.collection_item_not_recorded()}
      multiline={true}
      onSave={saveNotes}
    />
  </div>
</section>

{#if showPreorderDialog && preorderedInfo}
  <EditPreorderDialog
    itemId={item.id}
    preorder={preorderedInfo}
    onClose={() => (showPreorderDialog = false)}
    onSaved={onItemUpdated}
  />
{/if}

<SellCollectionItemDialog
  open={showSellDialog}
  itemId={item.id}
  vehicleIds={item.rollingStocks.map(({ id }) => id)}
  defaultCurrency={preferredCurrency()}
  purchaseDate={acquisitionDate}
  sale={soldInfo}
  buyers={sellerChoice.sellers}
  onClose={() => (showSellDialog = false)}
  onSold={onItemUpdated}
/>
