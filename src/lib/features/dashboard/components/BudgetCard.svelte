<script lang="ts">
  import { resolve } from '$app/paths';
  import ChevronRight from '@lucide/svelte/icons/chevron-right';
  import TriangleAlert from '@lucide/svelte/icons/triangle-alert';
  import Wallet from '@lucide/svelte/icons/wallet';
  import type { BudgetDashboardSummary } from '#lib/bindings.ts';
  import { Button } from '#lib/components/ui/button/index.ts';
  import { share } from '#lib/features/budget/index.ts';
  import { regionalManager } from '#lib/state/regional.svelte.ts';
  import * as m from '#lib/paraglide/messages.js';

  interface Props {
    /** The budget of the current month. Its amounts are null when there is none. */
    budget: Pick<BudgetDashboardSummary, 'remainingAmount' | 'totalAvailable' | 'currency'>;
  }

  const { budget }: Props = $props();

  const now = new Date();

  const thisMonth = $derived.by(() => {
    const { remainingAmount: remaining, totalAvailable: total } = budget;
    if (remaining == null || total == null) return null;
    return { remaining, total, spent: total - remaining };
  });
  const isOver = $derived(thisMonth !== null && thisMonth.remaining < 0);
  // As it is written inside a sentence: many languages have no capital
  const month = $derived(
    new Intl.DateTimeFormat(regionalManager.locale, { month: 'long' }).format(now)
  );
  const format = (amount: number) => regionalManager.formatCurrencyWith(amount, budget.currency);
</script>

{#if thisMonth}
  <section
    aria-labelledby="home-budget"
    class={[
      'relative flex min-w-0 flex-col rounded-lg border bg-card p-4 transition-colors focus-within:ring-2 focus-within:ring-ring',
      isOver ? 'border-destructive' : 'border-border hover:border-primary'
    ]}
  >
    <div
      class={[
        'flex items-center gap-2 text-sm font-medium',
        isOver ? 'text-destructive' : 'text-muted-foreground'
      ]}
    >
      {#if isOver}
        <TriangleAlert class="size-5 shrink-0" aria-hidden="true" />
      {:else}
        <Wallet class="size-5 shrink-0" aria-hidden="true" />
      {/if}
      <h3 id="home-budget" class="min-w-0 flex-1">
        {isOver ? m.home_budget_over_in({ month }) : m.home_budget_left_in({ month })}
      </h3>
      <ChevronRight class="size-4 shrink-0" aria-hidden="true" />
    </div>
    <p
      class={[
        'mt-1 text-3xl font-semibold wrap-anywhere tabular-nums',
        isOver ? 'text-destructive' : 'text-foreground'
      ]}
    >
      {format(Math.abs(thisMonth.remaining))}
    </p>
    <!-- The amounts below say the same -->
    <div class="my-3 h-2 overflow-hidden rounded-full bg-muted" aria-hidden="true">
      <div
        data-budget-bar
        class={['h-full rounded-full', isOver ? 'bg-destructive' : 'bg-primary']}
        style:width="{share(thisMonth.spent, thisMonth.total)}%"
      ></div>
    </div>
    <dl class="space-y-1 text-sm">
      {@render amount(m.home_budget_spent(), thisMonth.spent)}
      {@render amount(m.home_budget_for({ month }), thisMonth.total)}
    </dl>
    <!-- The link covers the whole card -->
    <a
      href={resolve('finance')}
      class="mt-auto pt-3 text-sm font-medium text-[color:var(--primary-text,var(--primary))] outline-none after:absolute after:inset-0"
    >
      {m.home_budget_open()}
    </a>
  </section>
{:else}
  <section
    aria-labelledby="home-budget"
    class="flex min-w-0 flex-col items-start rounded-lg border border-border bg-card p-4"
  >
    <div class="flex items-center gap-2 text-sm font-medium text-muted-foreground">
      <Wallet class="size-5 shrink-0" aria-hidden="true" />
      <h3 id="home-budget">{m.home_budget_monthly()}</h3>
    </div>
    <p class="mt-2 mb-4 text-sm text-muted-foreground">{m.home_budget_none()}</p>
    <Button variant="outline" href={resolve('finance')}>{m.home_budget_set()}</Button>
  </section>
{/if}

{#snippet amount(label: string, value: number)}
  <div class="flex flex-wrap justify-between gap-x-3">
    <dt class="text-muted-foreground">{label}</dt>
    <dd class="text-foreground tabular-nums">{format(value)}</dd>
  </div>
{/snippet}
