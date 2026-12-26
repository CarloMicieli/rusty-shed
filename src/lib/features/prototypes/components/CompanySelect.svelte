<script lang="ts">
  import { onMount } from 'svelte';
  import { FormSelect } from '#lib/components/drawer/index.ts';
  import * as m from '#lib/paraglide/messages.js';
  import { CompanyOptions } from './CompanyOptions.svelte';
  import { getFlag } from '#lib/utils/flags.ts';

  interface Props {
    id: string;
    value: string;
    error?: string;
    disabled?: boolean;
  }

  let { id, value = $bindable(), error, disabled = false }: Props = $props();

  const choice = new CompanyOptions();

  onMount(() => void choice.load());
</script>

<FormSelect
  {id}
  label={m.prototypes_company()}
  options={choice.companies.map(({ id: companyId, name, countryCode }) => ({
    value: companyId,
    label: name,
    countryCode
  }))}
  bind:value
  placeholder={m.rolling_stock_select_company()}
  {error}
  {disabled}
  isSearchable
  required
>
  {#snippet item(option)}
    <span aria-hidden="true">{getFlag(option.countryCode)}</span>
    {option.label}
  {/snippet}
</FormSelect>
