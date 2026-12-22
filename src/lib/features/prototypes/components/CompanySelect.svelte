<script lang="ts">
  import { onMount } from 'svelte';
  import { commands, type RailwayCompany } from '$lib/bindings';
  import { FormSelect } from '$lib/components/drawer';
  import * as m from '$lib/paraglide/messages.js';
  import { getFlag } from '$lib/utils/flags';

  interface Props {
    id: string;
    value: string;
    error?: string;
    disabled?: boolean;
  }

  let { id, value = $bindable(), error, disabled = false }: Props = $props();

  let companies = $state.raw<RailwayCompany[]>([]);

  onMount(async () => {
    try {
      companies = await commands.getRailwayCompanies();
    } catch (err) {
      console.error('[Prototypes] Failed to load the companies:', err);
    }
  });
</script>

<FormSelect
  {id}
  label={m.prototypes_company()}
  options={companies.map(({ id: companyId, name, countryCode }) => ({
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
