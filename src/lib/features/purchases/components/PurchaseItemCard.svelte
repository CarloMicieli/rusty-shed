<script lang="ts">
  import type { CreateManufacturer } from '#lib/utils/favourite-options.ts';
  import type { Currency } from '#lib/bindings.ts';
  import type { ComponentProps } from 'svelte';
  import ChevronDown from '@lucide/svelte/icons/chevron-down';
  import Copy from '@lucide/svelte/icons/copy';
  import Trash2 from '@lucide/svelte/icons/trash-2';
  import { Button } from '#lib/components/index.ts';
  import { FormSelect } from '#lib/components/drawer/index.ts';
  import { regionalManager } from '#lib/state/regional.svelte.ts';
  import * as m from '#lib/paraglide/messages.js';
  import {
    hasQuantity,
    itemAmount,
    needsInventory,
    newPurchaseItem,
    type PurchaseErrors,
    type PurchaseItemForm,
    type PurchaseKind
  } from '#lib/schemas/purchase-form.ts';
  import type { PurchaseState } from '../PurchaseState.svelte';
  import { purchaseKindLabel, purchaseKindOptions } from '../utils/purchase-kinds';
  import PurchaseModelFields from './PurchaseModelFields.svelte';
  import PurchaseProductFields from './PurchaseProductFields.svelte';

  interface Props {
    item: PurchaseItemForm;
    index: number;
    options: PurchaseState;
    /** Publications already in the purchase, which cannot be bought twice */
    takenPublications: string[];
    errors: PurchaseErrors;
    currency: Currency;
    expanded: boolean;
    canRemove: boolean;
    disabled: boolean;
    onToggle: () => void;
    onDuplicate: () => void;
    onRemove: () => void;
    onAddManufacturer: () => void;
    onCreateManufacturer: CreateManufacturer;
    onAddProduct: () => void;
    onAddInventory: () => void;
    /** Fills in a railway model */
    onCatalogueFound: ComponentProps<typeof PurchaseModelFields>['onCatalogueFound'];
    onStoredFound: ComponentProps<typeof PurchaseModelFields>['onStoredFound'];
    onStoredForgotten: () => void;
  }

  let {
    item = $bindable(),
    index,
    options,
    takenPublications,
    errors,
    currency,
    expanded,
    canRemove,
    disabled,
    onToggle,
    onDuplicate,
    onRemove,
    onAddManufacturer,
    onCreateManufacturer,
    onAddProduct,
    onAddInventory,
    onCatalogueFound,
    onStoredFound,
    onStoredForgotten
  }: Props = $props();

  const id = $derived(`purchase-item-${index + 1}`);
  const number = $derived(index + 1);
  const symbol = $derived(regionalManager.getCurrencySymbol(currency));
  const errorFor = (field: keyof PurchaseItemForm) => errors[`items.${index}.${field}`];
  const isWrong = $derived(Object.keys(errors).some((path) => path.startsWith(`items.${index}.`)));

  const products = $derived(
    item.kind === 'RAILWAY_MODEL'
      ? []
      : options
          .products(item.kind)
          .filter(
            ({ value }) =>
              item.kind !== 'PUBLICATION' ||
              value === item.productId ||
              !takenPublications.includes(value)
          )
  );
  const title = $derived(
    item.kind === 'RAILWAY_MODEL'
      ? [
          options.manufacturers.find((other) => other.id === item.manufacturerId)?.name,
          item.productCode,
          item.description
        ]
          .filter(Boolean)
          .join(' ')
      : products.find(({ value }) => value === item.productId)?.label
  );
  const quantity = $derived(hasQuantity(item.kind) ? `${item.quantity ?? 0} × ` : '');

  /** What was chosen belongs to the old kind; how much was paid may still be right */
  function changeKind(kind: PurchaseKind) {
    if (kind === item.kind) return;
    const { uid, price } = item;
    Object.assign(item, newPurchaseItem(kind), {
      uid,
      price,
      inventoryId: options.firstInventory(kind)
    });
  }
</script>

<li class="rounded-xl border border-border bg-card" aria-label={m.purchase_item_title({ number })}>
  <div class="flex items-center gap-1 p-2 pl-4">
    <button
      type="button"
      class="flex min-h-11 min-w-0 flex-1 cursor-pointer items-center gap-3 rounded-sm text-left outline-none focus-visible:ring-2 focus-visible:ring-ring"
      aria-expanded={expanded}
      aria-controls={`${id}-fields`}
      onclick={onToggle}
    >
      <ChevronDown
        size={16}
        aria-hidden="true"
        class={['shrink-0 text-muted-foreground transition-transform', !expanded && '-rotate-90']}
      />
      <span class="min-w-0 flex-1">
        <span class="block text-xs text-muted-foreground">
          {number}. {purchaseKindLabel(item.kind)}
        </span>
        {#if !expanded}
          <span class="block truncate text-sm font-medium">
            {title ? `${quantity}${title}` : m.purchase_item_no_product()}
          </span>
          {#if isWrong}
            <span class="block text-xs text-destructive">{m.purchase_item_incomplete()}</span>
          {/if}
        {/if}
      </span>
      {#if !expanded}
        <span class="shrink-0 text-sm tabular-nums">
          {item.price === null
            ? '—'
            : regionalManager.formatCurrencyWith(itemAmount(item), currency)}
        </span>
      {/if}
    </button>
    <Button
      type="button"
      variant="ghost"
      size="icon"
      class="size-11 md:size-9"
      aria-label={m.action_duplicate_item()}
      {disabled}
      onclick={onDuplicate}
    >
      <Copy size={16} aria-hidden="true" />
    </Button>
    {#if canRemove}
      <Button
        type="button"
        variant="ghost"
        size="icon"
        class="size-11 hover:text-destructive md:size-9"
        aria-label={m.action_remove_item()}
        {disabled}
        onclick={onRemove}
      >
        <Trash2 size={16} aria-hidden="true" />
      </Button>
    {/if}
  </div>

  <div id={`${id}-fields`} hidden={!expanded}>
    {#if expanded}
      <div class="space-y-3 p-4 pt-1">
        <FormSelect
          id={`${id}-kind`}
          label={m.purchase_kind_label()}
          options={purchaseKindOptions()}
          bind:value={() => item.kind, (kind) => changeKind(kind as PurchaseKind)}
          {disabled}
          required
        />
        {#if item.kind === 'RAILWAY_MODEL'}
          <PurchaseModelFields
            bind:item
            {id}
            {symbol}
            {currency}
            {errorFor}
            manufacturers={options.manufacturers}
            {disabled}
            {onAddManufacturer}
            {onCreateManufacturer}
            {onCatalogueFound}
            {onStoredFound}
            {onStoredForgotten}
          />
        {:else}
          <!-- Another kind gets fields of its own, rather than the text typed for the old one -->
          {#key item.kind}
            <PurchaseProductFields
              bind:item
              {id}
              {symbol}
              {errorFor}
              {products}
              inventories={needsInventory(item.kind) ? options.inventories(item.kind) : []}
              {disabled}
              {onAddProduct}
              {onAddInventory}
            />
          {/key}
        {/if}
      </div>
    {/if}
  </div>
</li>
