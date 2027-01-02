<script lang="ts">
  /** The terms of a model that has not arrived yet */
  import type { Snippet } from 'svelte';
  import type { Currency } from '#lib/bindings.ts';
  import DatePickerInput from '#lib/components/DatePickerInput.svelte';
  import { FormPrice } from '#lib/components/drawer/index.ts';
  import { regionalManager } from '#lib/state/regional.svelte.ts';
  import { exceedsTotal } from '#lib/utils/preorder.ts';
  import * as m from '#lib/paraglide/messages.js';

  interface Props {
    /** Starts the ids of the fields, where there are several models */
    id?: string;
    deposit: number | null;
    /** The price once it arrives; null or zero when it is not known */
    total: number | null;
    currency: Currency;
    expectedDate: string | null;
    disabled?: boolean;
    /** The field of the total, unless it is elsewhere in the form */
    totalField?: Snippet;
  }

  let {
    id = '',
    deposit = $bindable(),
    total,
    currency,
    expectedDate = $bindable(),
    disabled = false,
    totalField
  }: Props = $props();

  const idOf = (field: string) => (id ? `${id}-${field}` : field);
  const remaining = $derived((total || 0) - (deposit || 0));
  const isTooHigh = $derived(exceedsTotal(deposit, total));
</script>

{#snippet expected()}
  <div>
    <label
      for={idOf('expected-date')}
      class="text-[10px] font-bold text-muted-foreground uppercase"
    >
      {m.add_model_expected_date()}
      {m.add_model_optional()}
    </label>
    <DatePickerInput id={idOf('expected-date')} bind:value={expectedDate} {disabled} />
  </div>
{/snippet}

<div class="grid grid-cols-1 gap-4 sm:grid-cols-2">
  <FormPrice
    id={idOf('deposit-amount')}
    label={m.add_model_deposit_amount()}
    bind:value={deposit}
    symbol={regionalManager.getCurrencySymbol(currency)}
    placeholder={m.placeholder_amount()}
    error={isTooHigh ? m.add_model_deposit_above_total() : undefined}
    isLive
    {disabled}
  />
  {#if totalField}
    {@render totalField()}
  {:else}
    {@render expected()}
  {/if}
</div>
{#if (total ?? 0) > 0 || (deposit ?? 0) > 0}
  <p class="text-xs text-muted-foreground">
    {m.add_model_remaining_balance()}:
    <span class={remaining < 0 ? 'text-destructive' : 'text-foreground'}>
      {regionalManager.formatCurrencyWith(remaining, currency)}
    </span>
  </p>
{/if}
{#if totalField}
  {@render expected()}
{/if}
