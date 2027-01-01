<script lang="ts">
  /** What is not needed to save a model, closed until somebody wants to tell it */
  import { untrack } from 'svelte';
  import ChevronDown from '@lucide/svelte/icons/chevron-down';
  import type { Currency } from '#lib/bindings.ts';
  import {
    ConditionFields,
    PreorderFields,
    PurchaseTypeToggle
  } from '#lib/features/collecting/index.ts';
  import * as m from '#lib/paraglide/messages.js';
  import type { PurchaseItemForm } from '#lib/schemas/purchase-form.ts';
  import {
    boxConditionOptions,
    modelConditionOptions,
    purchaseConditionOptions
  } from '#lib/utils/enum-options.ts';

  interface Props {
    item: PurchaseItemForm;
    /** Starts the ids of the fields */
    id: string;
    currency: Currency;
    /** Opens the section, as the message is inside of it */
    depositError?: string;
    disabled: boolean;
  }

  let { item = $bindable(), id, currency, depositError, disabled }: Props = $props();

  // A preorder has amounts to look at again
  let isOpen = $state(untrack(() => item.isPreorder));
  const isShown = $derived(isOpen || !!depositError);

  // It doesn't close again while the amount is being corrected
  $effect(() => {
    if (depositError) isOpen = true;
  });

  /** What was told, for when the section is closed */
  const summary = $derived.by(() => {
    const labelOf = (options: { value: string; label: string }[], value: string | null) =>
      options.find((option) => option.value === value)?.label;
    const told = [
      item.isPreorder && m.add_model_purchase_type_preorder(),
      labelOf(purchaseConditionOptions(), item.purchaseCondition),
      labelOf(modelConditionOptions(), item.modelCondition),
      labelOf(boxConditionOptions(), item.boxCondition),
      item.notes.trim()
    ].filter(Boolean);
    return told.length > 0 ? told.join(' · ') : m.purchase_item_more_details_hint();
  });
</script>

<section class="rounded-lg border border-border">
  <button
    type="button"
    class="flex min-h-11 w-full cursor-pointer items-center gap-2 rounded-lg px-3 py-2 text-left text-sm outline-none hover:bg-muted focus-visible:ring-2 focus-visible:ring-ring"
    aria-expanded={isShown}
    aria-controls="{id}-details"
    onclick={() => (isOpen = !isOpen || !!depositError)}
  >
    <ChevronDown
      size={16}
      aria-hidden="true"
      class={['shrink-0 text-muted-foreground transition-transform', !isShown && '-rotate-90']}
    />
    <span class="shrink-0 font-medium">{m.purchase_item_more_details()}</span>
    {#if !isShown}
      <span class="min-w-0 truncate text-xs text-muted-foreground">{summary}</span>
    {/if}
  </button>
  <div id="{id}-details" hidden={!isShown}>
    {#if isShown}
      <div class="space-y-4 border-t border-border p-3">
        <PurchaseTypeToggle
          isPreorder={item.isPreorder}
          {disabled}
          onChange={(isPreorder) => (item.isPreorder = isPreorder)}
        />
        {#if item.isPreorder}
          <PreorderFields
            {id}
            bind:deposit={item.deposit}
            total={item.price}
            {currency}
            bind:expectedDate={item.expectedDate}
            {disabled}
          />
        {/if}
        <ConditionFields
          {id}
          bind:purchaseCondition={item.purchaseCondition}
          bind:modelCondition={item.modelCondition}
          bind:boxCondition={item.boxCondition}
          bind:notes={item.notes}
          {disabled}
        />
      </div>
    {/if}
  </div>
</section>
