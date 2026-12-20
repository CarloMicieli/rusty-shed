<script lang="ts">
  import { resolve } from '$app/paths';
  import type { BudgetDashboardSummary } from '$lib/bindings';
  import { monthNames, share } from '$lib/features/budget/utils/budget-year';
  import { regionalManager } from '$lib/features/settings/RegionalManager.svelte';
  import * as m from '$lib/paraglide/messages.js';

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
  const names = $derived(monthNames(regionalManager.locale));
  const initials = $derived(new Intl.DateTimeFormat(regionalManager.locale, { month: 'narrow' }));
  const format = (amount: number) => regionalManager.formatCurrencyWith(amount, currency);
</script>

{#if total > 0}
  <a
    href={resolve('/finance')}
    class="block w-full max-w-md rounded-lg border border-border bg-card p-4 transition-colors outline-none hover:border-primary focus-visible:ring-2 focus-visible:ring-ring"
  >
    <span class="block text-sm text-muted-foreground">
      {m.budget_spent_year({ year: String(year) })}
    </span>
    <span class="block text-xl font-semibold text-foreground tabular-nums">{format(total)}</span>
    <!-- The Finance page has the same amounts in a table -->
    <div class="mt-3 flex gap-1.5" aria-hidden="true">
      {#each spending as { month, amount } (month)}
        {@const isCurrent = month === currentMonth}
        <div class="min-w-0 flex-1" title={`${names[month - 1]}: ${format(amount)}`}>
          <div class="flex h-16 items-end border-b border-border">
            <div
              class={['w-full rounded-t-sm', isCurrent ? 'bg-primary' : 'bg-primary/45']}
              style:height="{share(amount, highest)}%"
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
