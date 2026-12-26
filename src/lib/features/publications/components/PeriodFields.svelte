<script lang="ts">
  import { FormInput, FormSelect } from '#lib/components/drawer/index.ts';
  import { regionalManager } from '#lib/features/settings/RegionalManager.svelte.ts';
  import * as m from '#lib/paraglide/messages.js';
  import type { PublicationForm } from '#lib/schemas/publication-forms.ts';
  import { monthOptions } from '../utils/publications';

  interface Props {
    kind: PublicationForm['periodKind'];
    year: number | null;
    month: string;
    endMonth: string;
    quarter: string;
    errors: Partial<Record<'year' | 'month' | 'endMonth' | 'quarter', string[]>>;
    disabled?: boolean;
  }

  let {
    kind = $bindable(),
    year = $bindable(),
    month = $bindable(),
    endMonth = $bindable(),
    quarter = $bindable(),
    errors,
    disabled = false
  }: Props = $props();

  const kinds = [
    { value: 'month', label: m.publications_period_month() },
    { value: 'monthRange', label: m.publications_period_month_range() },
    { value: 'quarter', label: m.publications_period_quarter() },
    { value: 'year', label: m.publications_period_year() }
  ];
  const quarters = ['1', '2', '3', '4'].map((value) => ({ value, label: value }));
  const months = $derived(monthOptions(regionalManager.locale));
</script>

<div class="grid gap-4 sm:grid-cols-2">
  <FormSelect
    id="publication-period"
    label={m.publications_period()}
    options={kinds}
    bind:value={() => kind, (value) => (kind = value as PublicationForm['periodKind'])}
    {disabled}
    required
  />
  <FormInput
    id="publication-year"
    type="number"
    min="1800"
    max="9999"
    label={m.publications_year()}
    bind:value={year}
    error={errors.year?.[0]}
    {disabled}
    required
  />
  {#if kind === 'month' || kind === 'monthRange'}
    <FormSelect
      id="publication-month"
      label={kind === 'month' ? m.publications_period_month() : m.publications_first_month()}
      options={months}
      bind:value={month}
      error={errors.month?.[0]}
      {disabled}
      required
    />
  {/if}
  {#if kind === 'monthRange'}
    <FormSelect
      id="publication-end-month"
      label={m.publications_last_month()}
      options={months}
      bind:value={endMonth}
      error={errors.endMonth?.[0]}
      {disabled}
      required
    />
  {/if}
  {#if kind === 'quarter'}
    <FormSelect
      id="publication-quarter"
      label={m.publications_period_quarter()}
      options={quarters}
      bind:value={quarter}
      error={errors.quarter?.[0]}
      {disabled}
      required
    />
  {/if}
</div>
