<script lang="ts">
  import Wallet from '@lucide/svelte/icons/wallet';
  import type { BudgetConfigDto, BudgetMode } from '#lib/bindings.ts';
  import {
    DrawerFooter,
    DrawerHeader,
    DrawerShell,
    FormPrice
  } from '#lib/components/drawer/index.ts';
  import { createDrawerForm } from '#lib/components/drawer/createDrawerForm.svelte.ts';
  import { regionalManager } from '#lib/state/regional.svelte.ts';
  import * as m from '#lib/paraglide/messages.js';
  import { getErrorMessage, type SafeResult } from '#lib/shared/domain/index.ts';
  import { toaster } from '#lib/toaster.ts';
  import { focusFirstError } from '#lib/utils/first-error.ts';

  interface Props {
    /** The budget to edit, or null for the first one */
    config: BudgetConfigDto | null;
    /** The drawer stays open and shows the failure when it was not saved */
    onSave: (budget: { mode: BudgetMode; baseAmount: number }) => Promise<SafeResult<unknown>>;
    onClose: () => void;
  }

  const { config, onSave, onClose }: Props = $props();

  let isSubmitting = $state(false);
  let error = $state<string | null>(null);
  let formElement = $state<HTMLFormElement>();

  const form = createDrawerForm<
    { mode: BudgetMode; amount: number | null },
    { amount: string | undefined }
  >({
    initial: () => ({ mode: config?.mode ?? 'MONTHLY', amount: config?.baseAmount ?? null }),
    validate: ({ amount }) => ({
      amount: amount !== null && amount > 0 ? undefined : m.budget_validation_amount()
    })
  });

  const modes: { value: BudgetMode; label: string }[] = [
    { value: 'MONTHLY', label: m.budget_mode_monthly() },
    { value: 'YEARLY', label: m.budget_mode_yearly() }
  ];

  const currency = $derived(regionalManager.currency);
  const equivalent = $derived.by(() => {
    const { mode, amount } = form.values;
    if (!amount || amount < 0) return null;
    return mode === 'MONTHLY'
      ? m.budget_equals_yearly({ amount: regionalManager.formatCurrency(amount * 12) })
      : m.budget_equals_monthly({
          amount: regionalManager.formatCurrency(Math.floor(amount / 12))
        });
  });

  async function handleSubmit() {
    if (isSubmitting) return;
    form.touch();
    const { mode, amount } = form.values;
    if (!form.isValid || amount === null) {
      void focusFirstError(formElement);
      return;
    }
    isSubmitting = true;
    error = null;
    const result = await onSave({ mode, baseAmount: amount });
    isSubmitting = false;
    if (!result.ok) {
      error = getErrorMessage(result.error);
      return;
    }
    toaster.success({ title: m.budget_config_saved() });
    onClose();
  }
</script>

<DrawerShell
  open
  {onClose}
  {error}
  size="md"
  hasChanges={form.isDirty}
  labelledby="budget-drawer-title"
>
  {#snippet header({ requestClose })}
    <DrawerHeader
      id="budget-drawer-title"
      title={config ? m.budget_edit() : m.dashboard_chart_budget_set_cta()}
      subtitle={m.budget_title()}
      icon={Wallet}
      onClose={requestClose}
    />
  {/snippet}

  <form
    bind:this={formElement}
    class="space-y-6"
    novalidate
    onsubmit={(event) => {
      event.preventDefault();
      void handleSubmit();
    }}
  >
    <!-- Lets Enter submit the form; the visible button is in the footer -->
    <button type="submit" class="hidden" aria-hidden="true" tabindex="-1"></button>

    <fieldset class="space-y-1">
      <legend class="text-[10px] font-bold text-muted-foreground uppercase">
        {m.budget_period()}
      </legend>
      <div class="grid grid-cols-2 gap-2">
        {#each modes as { value, label } (value)}
          <label
            class="flex h-11 cursor-pointer items-center justify-center rounded-md border border-border px-3 text-sm text-muted-foreground transition-colors hover:text-foreground has-checked:border-primary has-checked:bg-primary/15 has-checked:font-medium has-checked:text-foreground has-focus-visible:ring-2 has-focus-visible:ring-ring"
          >
            <input
              type="radio"
              name="budget-mode"
              class="sr-only"
              {value}
              bind:group={form.values.mode}
            />
            {label}
          </label>
        {/each}
      </div>
    </fieldset>

    <div class="space-y-2">
      <FormPrice
        id="budget-amount"
        label={m.budget_extra_amount_label()}
        symbol={regionalManager.getCurrencySymbol(currency)}
        required
        bind:value={form.values.amount}
        error={form.errors.amount}
      />
      {#if equivalent}
        <p class="text-sm text-muted-foreground tabular-nums">{equivalent}</p>
      {/if}
    </div>

    {#if config}
      <p class="text-sm text-muted-foreground">
        {m.budget_from_year({ year: String(new Date().getFullYear()) })}
      </p>
    {/if}

    {#if config && config.currency !== currency}
      <p class="rounded-md border border-border bg-muted/50 p-3 text-sm">
        {m.budget_currency_change({ from: config.currency, to: currency })}
      </p>
    {/if}
  </form>

  {#snippet footer({ requestClose })}
    <DrawerFooter
      cancelLabel={m.common_cancel()}
      submitLabel={m.common_save()}
      onCancel={requestClose}
      onSubmit={() => void handleSubmit()}
      submitting={isSubmitting}
    />
  {/snippet}
</DrawerShell>
