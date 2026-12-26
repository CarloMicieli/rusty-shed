<script lang="ts">
  import type { Currency } from '#lib/bindings.ts';
  import { settingsState } from '#lib/features/settings/SettingsState.svelte.ts';
  import * as m from '#lib/paraglide/messages.js';
  import { currencyOptions } from '#lib/utils/enum-options.ts';
  import FormSelect from './FormSelect.svelte';

  interface Props {
    /** What the price is paid in */
    value: Currency;
    id?: string;
    disabled?: boolean;
    /** The rate is that of the day the pre-order is received, rather than of the purchase */
    isPreorder?: boolean;
    contentClass?: string;
  }

  let {
    value = $bindable(),
    id,
    disabled = false,
    isPreorder = false,
    contentClass
  }: Props = $props();

  const preferred = $derived(settingsState.settings.currency);
</script>

<div class="min-w-0">
  <FormSelect
    {id}
    label={m.currency_label()}
    options={currencyOptions()}
    bind:value={() => value, (currency) => (value = (currency ?? preferred) as Currency)}
    {disabled}
    {contentClass}
  />
  {#if value !== preferred}
    <p class="mt-1 text-xs text-muted-foreground">
      {isPreorder
        ? m.purchase_currency_hint_preorder({ currency: preferred })
        : m.purchase_currency_hint({ currency: preferred })}
    </p>
  {/if}
</div>
