<script lang="ts">
  import { onMount } from 'svelte';
  import Pencil from '@lucide/svelte/icons/pencil';
  import Wallet from '@lucide/svelte/icons/wallet';
  import type { ExtraBudgetDto } from '#lib/bindings.ts';
  import { Button, EmptyState, HeaderAction, PageHeader, Skeleton } from '#lib/components/index.ts';
  import * as AlertDialog from '#lib/components/ui/alert-dialog/index.ts';
  import * as Select from '#lib/components/ui/select/index.ts';
  import { BudgetYearState } from '#lib/features/budget/BudgetYearState.svelte.ts';
  import BudgetDrawer from '#lib/features/budget/components/BudgetDrawer.svelte';
  import BudgetTotalCard from '#lib/features/budget/components/BudgetTotalCard.svelte';
  import ExtraBudgetDrawer from '#lib/features/budget/components/ExtraBudgetDrawer.svelte';
  import ExtraBudgetList from '#lib/features/budget/components/ExtraBudgetList.svelte';
  import MonthTable from '#lib/features/budget/components/MonthTable.svelte';
  import SpendingSources from '#lib/features/budget/components/SpendingSources.svelte';
  import {
    accessoriesInYear,
    decodersInYear,
    publicationsInYear,
    sparePartsInYear,
    monthTotal,
    spentInYear,
    yearChoices,
    yearTotal
  } from '#lib/features/budget/utils/budget-year.ts';
  import { getGlobalDrawers } from '#lib/state/global-drawers.svelte.ts';
  import { regionalManager } from '#lib/state/regional.svelte.ts';
  import * as m from '#lib/paraglide/messages.js';
  import { getErrorMessage } from '#lib/shared/domain/index.ts';
  import { toaster } from '#lib/toaster.ts';

  const drawers = getGlobalDrawers();

  const now = new Date();
  const currentYear = now.getFullYear();
  const budget = new BudgetYearState(currentYear);
  const years = $derived(yearChoices(currentYear, budget.spendingYears));
  /** The open year when it is one of the older ones, which have no button */
  const olderYear = $derived(
    budget.year < years.recent[years.recent.length - 1] ? budget.year : null
  );

  const yearClass =
    'h-11 shrink-0 cursor-pointer rounded-md border px-3 text-sm tabular-nums transition-colors outline-none focus-visible:ring-2 focus-visible:ring-ring md:h-9';
  const yearStateClass = (isActive: boolean) =>
    isActive
      ? 'border-primary bg-primary/15 font-medium text-foreground'
      : 'border-border text-muted-foreground hover:text-foreground';

  let budgetDrawerOpen = $state(false);
  let extraDrawerOpen = $state(false);
  let toRemove = $state.raw<ExtraBudgetDto | null>(null);

  const data = $derived(budget.data);
  const hasBudget = $derived(data !== null && data.config !== null);
  const currentMonth = $derived(budget.year === currentYear ? now.getMonth() + 1 : null);
  const thisMonth = $derived.by(() => {
    const month = data?.months.find(({ month }) => month === currentMonth);
    return month ? monthTotal(month) : null;
  });
  const wholeYear = $derived(data && yearTotal(data));
  const spent = $derived(data ? spentInYear(data) : 0);

  onMount(() => {
    void budget.load();
    return drawers.onSaved('purchase', () => void budget.load());
  });

  async function handleRemove() {
    const extra = toRemove;
    toRemove = null;
    if (!extra) return;
    const result = await budget.removeExtra(extra.id);
    if (result.ok) toaster.success({ title: m.budget_extra_removed() });
    else toaster.error({ title: getErrorMessage(result.error) });
  }
</script>

<svelte:head>
  <title>{m.budget_title()}</title>
</svelte:head>

<div class="mb-10 flex flex-col">
  <div class="-mx-8 -mt-8 border-b border-border bg-card/50 px-6 py-4 max-lg:hidden">
    <PageHeader
      title={m.budget_title()}
      subtitle={m.app_nav_group_money()}
      description={m.budget_subtitle()}
    >
      {#snippet actions()}
        {#if hasBudget}
          <HeaderAction
            label={m.budget_edit()}
            icon={Pencil}
            onclick={() => (budgetDrawerOpen = true)}
          />
        {/if}
      {/snippet}
    </PageHeader>
  </div>

  <div class="space-y-4 lg:pt-6">
    {#if hasBudget || budget.year !== currentYear || budget.spendingYears.some((year) => year !== currentYear)}
      <div role="group" aria-label={m.budget_history_year_label()} class="flex items-center gap-2">
        <!-- Only the buttons scroll on a narrow screen: the older years stay in sight -->
        <div class="flex min-w-0 gap-2 overflow-x-auto p-0.5">
          {#each years.recent as year (year)}
            {const active = $derived(year === budget.year)}
            <button
              type="button"
              aria-pressed={active}
              onclick={() => void budget.load(year)}
              class={['flex items-center', yearClass, yearStateClass(active)]}
            >
              {year}
            </button>
          {/each}
        </div>
        {#if years.older.length > 0}
          <Select.Root
            type="single"
            bind:value={
              () => olderYear?.toString() ?? '', (year) => year && void budget.load(Number(year))
            }
          >
            <Select.Trigger
              aria-label={m.budget_older_years()}
              class={[
                yearClass,
                'data-[size=default]:h-11 md:data-[size=default]:h-9',
                yearStateClass(olderYear !== null),
                // The select has a background of its own in the dark theme
                olderYear === null
                  ? 'dark:bg-transparent dark:hover:bg-transparent'
                  : 'dark:bg-primary/15 dark:hover:bg-primary/15'
              ]}
            >
              {olderYear ?? m.budget_older_years()}
            </Select.Trigger>
            <Select.Content class="max-h-72">
              {#each years.older as year (year)}
                <Select.Item value={String(year)} label={String(year)} class="tabular-nums" />
              {/each}
            </Select.Content>
          </Select.Root>
        {/if}
      </div>
    {/if}

    {#if budget.error}
      <div
        class="space-y-4 rounded-lg border border-destructive/30 bg-destructive/10 p-8 text-center"
        role="alert"
      >
        <p class="font-semibold text-destructive">{m.budget_error_load()}</p>
        <p class="text-sm text-muted-foreground">{getErrorMessage(budget.error)}</p>
        <Button variant="outline" disabled={budget.isLoading} onclick={() => void budget.load()}>
          {m.budget_error_retry()}
        </Button>
      </div>
    {:else if !data}
      <div class="space-y-3" role="status" aria-label={m.budget_loading()}>
        <Skeleton class="h-36 w-full" />
        {#each { length: 6 }, i (i)}
          <Skeleton class="h-14 w-full" />
        {/each}
      </div>
    {:else if !data.config && spent === 0}
      <EmptyState
        icon={Wallet}
        title={m.budget_empty_state_title()}
        description={m.budget_empty_state_message()}
        ctaLabel={m.dashboard_chart_budget_set_cta()}
        onCta={() => (budgetDrawerOpen = true)}
      />
    {:else}
      {#if wholeYear}
        <div class="grid gap-4 md:grid-cols-2">
          {#if thisMonth}
            <BudgetTotalCard
              label={m.budget_left_month()}
              overLabel={m.budget_over_month()}
              total={thisMonth}
              currency={data.currency}
            />
          {/if}
          <BudgetTotalCard
            label={m.budget_left_year({ year: String(data.year) })}
            overLabel={m.budget_over_year({ year: String(data.year) })}
            total={wholeYear}
            currency={data.currency}
          />
        </div>
      {:else}
        <div
          class="flex flex-wrap items-center justify-between gap-4 rounded-lg border border-border bg-card p-4 md:p-6"
        >
          <div>
            <h2 class="text-sm font-medium text-muted-foreground">
              {m.budget_spent_year({ year: String(data.year) })}
            </h2>
            <p class="text-3xl font-semibold text-foreground tabular-nums">
              {regionalManager.formatCurrencyWith(spent, data.currency)}
            </p>
            <SpendingSources
              {spent}
              accessories={accessoriesInYear(data)}
              decoders={decodersInYear(data)}
              spareParts={sparePartsInYear(data)}
              publications={publicationsInYear(data)}
              currency={data.currency}
            />
          </div>
          {#if data.config}
            <p class="text-sm text-muted-foreground">
              {m.budget_none_in_year({ year: String(data.year) })}
            </p>
          {:else}
            <Button variant="rusty" class="h-11 md:h-9" onclick={() => (budgetDrawerOpen = true)}>
              <Wallet size={18} aria-hidden="true" />
              {m.dashboard_chart_budget_set_cta()}
            </Button>
          {/if}
        </div>
      {/if}

      <section aria-labelledby="budget-months" class="pt-4">
        <h2 id="budget-months" class="text-xl font-semibold">{m.budget_months_title()}</h2>
        <p class="mb-2 max-w-prose text-sm text-muted-foreground">
          {m.budget_note_currency({ currency: data.currency })}
          {#if wholeYear}{m.budget_note_rollover()}{/if}
        </p>
        <MonthTable budgetYear={data} {currentMonth} />
      </section>

      {#if wholeYear}
        <div class="pt-4">
          <ExtraBudgetList
            extras={data.extras}
            onAdd={() => (extraDrawerOpen = true)}
            onRemove={(extra) => (toRemove = extra)}
          />
        </div>
      {/if}
    {/if}
  </div>
</div>

{#if budgetDrawerOpen}
  <BudgetDrawer
    config={data?.config ?? null}
    onSave={(args) => budget.saveBudget(args)}
    onClose={() => (budgetDrawerOpen = false)}
  />
{/if}

{#if extraDrawerOpen && data}
  <ExtraBudgetDrawer
    year={data.year}
    initialMonth={currentMonth ?? 12}
    currency={data.currency}
    onSave={(extra) => budget.addExtra(extra)}
    onClose={() => (extraDrawerOpen = false)}
  />
{/if}

{#if toRemove}
  <AlertDialog.Root open onOpenChange={(open) => !open && (toRemove = null)}>
    <AlertDialog.Content>
      <AlertDialog.Header>
        <AlertDialog.Title>{m.budget_extra_remove()}</AlertDialog.Title>
        <AlertDialog.Description>
          {m.budget_extra_remove_description({
            amount: regionalManager.formatCurrencyWith(toRemove.amount, toRemove.currency)
          })}
        </AlertDialog.Description>
      </AlertDialog.Header>
      <AlertDialog.Footer>
        <AlertDialog.Cancel>{m.common_cancel()}</AlertDialog.Cancel>
        <AlertDialog.Action onclick={() => void handleRemove()}>
          {m.common_delete()}
        </AlertDialog.Action>
      </AlertDialog.Footer>
    </AlertDialog.Content>
  </AlertDialog.Root>
{/if}
