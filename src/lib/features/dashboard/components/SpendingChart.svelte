<script lang="ts">
  import { resolve } from '$app/paths';
  import type { BudgetDashboardSummary } from '#lib/bindings.ts';
  import ChartGrid from '#lib/components/charts/ChartGrid.svelte';
  import { chartScale } from '#lib/components/charts/chart-scale.ts';
  import { monthNames, share } from '#lib/features/budget/utils/budget-year.ts';
  import { regionalManager } from '#lib/features/settings/RegionalManager.svelte.ts';
  import * as m from '#lib/paraglide/messages.js';

  interface Props {
    /** The spending of each month of the current year */
    spending: BudgetDashboardSummary['monthlySpending'];
    currency: string;
  }

  const { spending, currency }: Props = $props();

  const now = new Date();
  const year = now.getFullYear();
  const currentMonth = now.getMonth() + 1;

  const total = $derived(spending.reduce((sum, { amount }) => sum + amount, 0));
  const highest = $derived(Math.max(...spending.map(({ amount }) => amount)));
  const scale = $derived(chartScale(highest, 2));
  const names = $derived(monthNames(regionalManager.locale));
  const initials = $derived(new Intl.DateTimeFormat(regionalManager.locale, { month: 'narrow' }));
  const format = (amount: number) => regionalManager.formatCurrencyWith(amount, currency);
</script>

{#if total > 0}
  <a
    href={resolve('finance')}
    class="block max-w-md flex-1 basis-72 rounded-lg border border-border bg-card p-4 transition-colors outline-none hover:border-primary focus-visible:ring-2 focus-visible:ring-ring"
  >
    <span class="block text-sm text-muted-foreground">
      {m.budget_spent_year({ year: String(year) })}
    </span>
    <span class="block text-xl font-semibold text-foreground tabular-nums">{format(total)}</span>
    <!-- The Finance page has the same amounts in a table -->

    <div class="relative mt-3 flex gap-1.5" aria-hidden="true">
      <div class="absolute inset-x-0 top-0 h-16"><ChartGrid {scale} /></div>

      {#each spending as { month, amount } (month)}
        {const isCurrent = $derived(month === currentMonth)}
        <div class="relative min-w-0 flex-1" title={`${names[month - 1]}: ${format(amount)}`}>
          <div class="flex h-16 items-end">
            <div
              class={[
                'w-full rounded-t-sm',
                isCurrent ? 'bg-primary' : 'bg-[color-mix(in_srgb,var(--primary)_45%,var(--card))]'
              ]}
              style:height="{share(amount, scale.max)}%"
              style:min-height={amount > 0 ? '2px' : undefined}
            ></div>
          </div>
          <span
            class={[
              'mt-1 block text-center text-xs',
              isCurrent ? 'font-semibold text-foreground' : 'text-muted-foreground'
            ]}
          >
            {initials.format(new Date(year, month - 1, 1))}
          </span>
        </div>
      {/each}
    </div>
  </a>
{/if}
