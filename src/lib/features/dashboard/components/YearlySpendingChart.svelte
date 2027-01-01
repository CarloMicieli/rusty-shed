<script lang="ts">
  import type { BudgetDashboardSummary } from '#lib/bindings.ts';
  import ChartGrid from '#lib/components/charts/ChartGrid.svelte';
  import { chartScale } from '#lib/components/charts/chart-scale.ts';
  import { share } from '#lib/features/budget/index.ts';
  import { regionalManager } from '#lib/state/regional.svelte.ts';
  import * as m from '#lib/paraglide/messages.js';

  interface Props {
    /** The spending of each of the previous years, newest first */
    spending: BudgetDashboardSummary['yearlySpending'];
    currency: string;
  }

  const { spending, currency }: Props = $props();

  /** From the bottom of the bar to the top */
  const categories = [
    { key: 'models', label: m.home_models, color: 'bg-chart-1' },
    { key: 'accessories', label: m.category_value_accessories, color: 'bg-chart-2' },
    { key: 'decoders', label: m.category_value_decoders, color: 'bg-chart-3' },
    { key: 'spareParts', label: m.app_spare_parts, color: 'bg-chart-4' },
    { key: 'publications', label: m.app_publications, color: 'bg-chart-5' }
  ] as const;

  const years = $derived(
    spending.map((point) => ({
      year: point.year,
      total: point.amount,
      models:
        point.amount -
        point.accessoriesAmount -
        point.decodersAmount -
        point.sparePartsAmount -
        point.publicationsAmount,
      accessories: point.accessoriesAmount,
      decoders: point.decodersAmount,
      spareParts: point.sparePartsAmount,
      publications: point.publicationsAmount
    }))
  );
  const highest = $derived(Math.max(0, ...years.map(({ total }) => total)));
  const scale = $derived(chartScale(highest, 4));

  const format = (amount: number) => regionalManager.formatCurrencyWith(amount, currency);
  const compact = $derived(
    new Intl.NumberFormat(regionalManager.locale, {
      style: 'currency',
      currency,
      notation: 'compact',
      minimumFractionDigits: 0,
      maximumFractionDigits: 1
    })
  );
</script>

<section
  aria-labelledby="yearly-spending"
  class="relative flex min-w-0 flex-col rounded-lg border border-border bg-card p-4"
>
  <h3 id="yearly-spending" class="text-sm font-medium text-muted-foreground">
    {m.home_yearly_spending()}
  </h3>

  <!-- The table below has the same amounts -->
  <div class="mt-4 flex flex-1 flex-col pl-14 lg:max-xl:pl-12" aria-hidden="true">
    <div class="relative min-h-32 flex-1">
      <ChartGrid {scale} formatLabel={(amount) => compact.format(amount / 100)} />
      <div class="absolute inset-0 flex items-end gap-4 lg:max-xl:gap-1">
        {#each years as year (year.year)}
          <div class="flex h-full min-w-0 flex-1 items-end justify-center">
            <div
              data-year={year.year}
              class="flex w-full max-w-10 flex-col-reverse gap-0.5 overflow-hidden rounded-t-sm"
              style:height="{share(year.total, scale.max)}%"
              style:min-height={year.total > 0 ? '2px' : undefined}
            >
              {#each categories as { key, label, color } (key)}
                {#if year[key] > 0}
                  <div
                    class={['min-h-px basis-0 hover:brightness-110', color]}
                    style:flex-grow={year[key]}
                    title={`${year.year}, ${label()}: ${format(year[key])}`}
                  ></div>
                {/if}
              {/each}
            </div>
          </div>
        {/each}
      </div>
    </div>
    <div class="mt-1 flex gap-4 lg:max-xl:gap-1">
      {#each years as { year } (year)}
        <span
          class="min-w-0 flex-1 text-center text-xs text-muted-foreground lg:max-xl:tracking-tighter"
        >
          {year}
        </span>
      {/each}
    </div>
  </div>

  <ul class="mt-3 flex flex-wrap gap-x-4 gap-y-1 text-xs text-muted-foreground">
    {#each categories as { key, label, color } (key)}
      <li class="flex items-center gap-1.5">
        <span class={['size-2.5 rounded-xs', color]} aria-hidden="true"></span>
        {label()}
      </li>
    {/each}
  </ul>

  <div class="sr-only">
    <table aria-labelledby="yearly-spending">
      <thead>
        <tr>
          <th scope="col">{m.budget_history_year_label()}</th>
          {#each categories as { key, label } (key)}
            <th scope="col">{label()}</th>
          {/each}
          <th scope="col">{m.budget_table_spent_header()}</th>
        </tr>
      </thead>
      <tbody>
        {#each years as year (year.year)}
          <tr>
            <th scope="row">{year.year}</th>
            {#each categories as { key } (key)}
              <td>{format(year[key])}</td>
            {/each}
            <td>{format(year.total)}</td>
          </tr>
        {/each}
      </tbody>
    </table>
  </div>
</section>
