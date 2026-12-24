<script lang="ts">
  import { regionalManager } from '$lib/features/settings/RegionalManager.svelte';
  import * as m from '$lib/paraglide/messages.js';
  import { overBudgetText, share, type BudgetTotal } from '../utils/budget-year';
  import SpendingSources from './SpendingSources.svelte';

  interface Props {
    /** What is left, and what it says when nothing is */
    label: string;
    overLabel: string;
    total: BudgetTotal;
    currency: string;
  }

  const { label, overLabel, total, currency }: Props = $props();

  const isOver = $derived(total.remaining < 0);
  const format = (amount: number) => regionalManager.formatCurrencyWith(amount, currency);
</script>

<div class="space-y-3 rounded-lg border border-border bg-card p-4 md:p-6">
  <div>
    <h2 class="text-sm font-medium text-muted-foreground">{isOver ? overLabel : label}</h2>
    <p
      class={[
        'text-3xl font-semibold wrap-anywhere tabular-nums',
        isOver ? overBudgetText : 'text-foreground'
      ]}
    >
      {format(Math.abs(total.remaining))}
    </p>
  </div>
  <div class="h-2 overflow-hidden rounded-full bg-muted" aria-hidden="true">
    <div
      class={['h-full rounded-full', isOver ? 'bg-destructive' : 'bg-primary']}
      style:width="{share(total.spent, total.budget)}%"
    ></div>
  </div>
  <div class="space-y-1">
    <p class="text-sm text-muted-foreground tabular-nums">
      {m.budget_spent_of({ spent: format(total.spent), total: format(total.budget) })}
    </p>
    <SpendingSources
      spent={total.spent}
      accessories={total.accessories}
      decoders={total.decoders}
      spareParts={total.spareParts}
      publications={total.publications}
      {currency}
    />
  </div>
</div>
