<script lang="ts">
  import { onMount } from 'svelte';
  import { FormSelect } from '#lib/components/drawer/index.ts';
  import * as m from '#lib/paraglide/messages.js';
  import { CompanyOptions } from './CompanyOptions.svelte';
  import SelectOptionLabel from '#lib/components/SelectOptionLabel.svelte';
  import { railwayCompanyOptions } from '#lib/utils/favourite-options.ts';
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
  options={railwayCompanyOptions(choice.companies)}
  bind:value
  placeholder={m.rolling_stock_select_company()}
  {error}
  {disabled}
  isSearchable
  required
>
  {#snippet item(option)}
    <span class="flex min-w-0 items-center gap-1.5">
      <span aria-hidden="true">{getFlag(option.countryCode)}</span>
      <SelectOptionLabel {option} />
    </span>
  {/snippet}
</FormSelect>
