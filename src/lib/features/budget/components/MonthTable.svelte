<script lang="ts">
  import { regionalManager } from '$lib/features/settings/RegionalManager.svelte';
  import * as m from '$lib/paraglide/messages.js';
  import {
    monthNames,
    overBudgetText,
    share,
    type BudgetMonth,
    type BudgetYear
  } from '../utils/budget-year';
  import SpendingSources from './SpendingSources.svelte';

  interface Props {
    budgetYear: BudgetYear;
    /** The month we are in, or null when the year is over */
    currentMonth: number | null;
  }

  const { budgetYear, currentMonth }: Props = $props();

  const names = $derived(monthNames(regionalManager.locale));
  const hasBudget = $derived(budgetYear.config !== null);
  const highest = $derived(Math.max(...budgetYear.months.map(({ spent }) => spent)));

  const format = (amount: number) =>
    regionalManager.formatCurrencyWith(amount, budgetYear.currency);

  /** With a budget the bars show how much of it is gone, without one they compare the months */
  const barWidth = ({ spent, budget }: BudgetMonth) => share(spent, budget?.available ?? highest);

  /** What the month has on top of the regular budget */
  function additions({ budget }: BudgetMonth): string {
    if (!budget) return '';
    return [
      budget.extra > 0 && m.budget_month_extra({ amount: format(budget.extra) }),
      budget.carriedOver > 0 && m.budget_month_carried({ amount: format(budget.carriedOver) })
    ]
      .filter(Boolean)
      .join(' · ');
  }

  const headClass = 'border-b border-border px-3 py-2 text-xs font-medium text-muted-foreground';
  const cellClass = 'border-b border-border px-3 py-3 align-middle';
</script>

{#snippet bar(month: BudgetMonth)}
  <div class="h-2 overflow-hidden rounded-full bg-muted" aria-hidden="true">
    <div
      class={[
        'h-full rounded-full',
        month.budget && month.budget.remaining < 0 ? 'bg-destructive' : 'bg-primary'
      ]}
      style:width="{barWidth(month)}%"
    ></div>
  </div>
{/snippet}

{#snippet sources({ spent, accessories, decoders, spareParts, publications }: BudgetMonth)}
  <SpendingSources
    {spent}
    {accessories}
    {decoders}
    {spareParts}
    {publications}
    currency={budgetYear.currency}
  />
{/snippet}

<!-- Columns follow the space the table gets, not the window, as the sidebar varies -->
<div class="@container w-full">
  <table class="w-full border-separate border-spacing-0 text-sm">
    <thead>
      <tr>
        <th scope="col" class="{headClass} text-left">{m.budget_table_month_header()}</th>
        <th scope="col" class="{headClass} hidden w-1/4 @2xl:table-cell @4xl:w-1/3">
          <span class="sr-only">{m.budget_table_spent_header()}</span>
        </th>
        <th scope="col" class={[headClass, 'text-right', hasBudget && 'hidden @2xl:table-cell']}>
          {m.budget_table_spent_header()}
        </th>
        {#if hasBudget}
          <th scope="col" class="{headClass} hidden text-right @2xl:table-cell">
            {m.budget_table_available_header()}
          </th>
          <th scope="col" class="{headClass} text-right">{m.budget_table_remaining_header()}</th>
        {/if}
      </tr>
    </thead>
    <tbody>
      {#each budgetYear.months as month (month.month)}
        {@const isCurrent = month.month === currentMonth}
        {@const isFuture = currentMonth !== null && month.month > currentMonth}
        <tr
          class={[isCurrent && 'bg-primary/10', isFuture && 'text-muted-foreground']}
          aria-current={isCurrent ? 'date' : undefined}
        >
          <th scope="row" class="{cellClass} text-left font-normal">
            <span class={['text-base', !isFuture && 'font-medium text-foreground']}>
              {names[month.month - 1]}
            </span>
            <div class="mt-1 space-y-1 @2xl:hidden">
              {@render bar(month)}
              {#if month.budget}
                <p class="text-xs text-muted-foreground tabular-nums">
                  {m.budget_spent_of({
                    spent: format(month.spent),
                    total: format(month.budget.available)
                  })}
                </p>
                {@render sources(month)}
              {/if}
            </div>
          </th>
          <td class="{cellClass} hidden @2xl:table-cell">{@render bar(month)}</td>
          <td class={[cellClass, 'text-right tabular-nums', hasBudget && 'hidden @2xl:table-cell']}>
            <!-- Only the amount stays on one line: the sources wrap, or the table outgrows the page -->
            <span class="whitespace-nowrap">{format(month.spent)}</span>
            {@render sources(month)}
          </td>
          {#if month.budget}
            {@const added = additions(month)}
            <td class="{cellClass} hidden text-right tabular-nums @2xl:table-cell">
              {format(month.budget.available)}
              {#if added}<span class="block text-xs text-muted-foreground">{added}</span>{/if}
            </td>
            <td
              class={[
                cellClass,
                'text-right font-semibold whitespace-nowrap tabular-nums',
                month.budget.remaining < 0 && overBudgetText
              ]}
            >
              {format(month.budget.remaining)}
            </td>
          {/if}
        </tr>
      {/each}
    </tbody>
  </table>
</div>
