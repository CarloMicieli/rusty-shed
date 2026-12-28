<script lang="ts">
  import Plus from '@lucide/svelte/icons/plus';
  import {
    DrawerFooter,
    DrawerHeader,
    DrawerShell,
    FormInput,
    FormPrice,
    FormSelect
  } from '#lib/components/drawer/index.ts';
  import { createDrawerForm } from '#lib/components/drawer/createDrawerForm.svelte.ts';
  import { regionalManager } from '#lib/state/regional.svelte.ts';
  import * as m from '#lib/paraglide/messages.js';
  import { getErrorMessage, type SafeResult } from '#lib/shared/domain/index.ts';
  import { toaster } from '#lib/toaster.ts';
  import { focusFirstError } from '#lib/utils/first-error.ts';
  import { monthNames } from '../utils/budget-year';

  interface Props {
    year: number;
    initialMonth: number;
    currency: string;
    /** The drawer stays open and shows the failure when it was not saved */
    onSave: (extra: {
      month: number;
      amount: number;
      reason: string | null;
    }) => Promise<SafeResult<unknown>>;
    onClose: () => void;
  }

  const { year, initialMonth, currency, onSave, onClose }: Props = $props();

  // The limit of the backend
  const MAX_REASON_LENGTH = 500;

  let isSubmitting = $state(false);
  let error = $state<string | null>(null);
  let formElement = $state<HTMLFormElement>();

  const form = createDrawerForm<
    { month: string; amount: number | null; reason: string },
    { amount: string | undefined; reason: string | undefined }
  >({
    initial: () => ({ month: String(initialMonth), amount: null, reason: '' }),
    validate: ({ amount, reason }) => ({
      amount: amount !== null && amount > 0 ? undefined : m.budget_validation_amount(),
      reason:
        reason.trim().length > MAX_REASON_LENGTH
          ? m.budget_validation_reason({ max: MAX_REASON_LENGTH })
          : undefined
    })
  });

  const monthOptions = $derived(
    monthNames(regionalManager.locale).map((label, index) => ({
      value: String(index + 1),
      label
    }))
  );

  async function handleSubmit() {
    if (isSubmitting) return;
    form.touch();
    const { month, amount, reason } = form.values;
    if (!form.isValid || amount === null) {
      void focusFirstError(formElement);
      return;
    }
    isSubmitting = true;
    error = null;
    const result = await onSave({
      month: Number(month),
      amount,
      reason: reason.trim() || null
    });
    isSubmitting = false;
    if (!result.ok) {
      error = getErrorMessage(result.error);
      return;
    }
    toaster.success({ title: m.budget_extra_saved_toast() });
    onClose();
  }
</script>

<DrawerShell
  open
  {onClose}
  {error}
  size="md"
  hasChanges={form.isDirty}
  labelledby="extra-drawer-title"
>
  {#snippet header({ requestClose })}
    <DrawerHeader
      id="extra-drawer-title"
      title={m.budget_extra_modal_title()}
      subtitle={String(year)}
      icon={Plus}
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

    <FormPrice
      id="extra-amount"
      label={m.budget_extra_amount_label()}
      symbol={regionalManager.getCurrencySymbol(currency)}
      required
      bind:value={form.values.amount}
      error={form.errors.amount}
    />
    <FormSelect
      id="extra-month"
      label={m.budget_table_month_header()}
      options={monthOptions}
      bind:value={form.values.month}
    />
    <FormInput
      id="extra-reason"
      label={m.budget_extra_reason_label()}
      placeholder={m.budget_extra_reason_placeholder()}
      bind:value={form.values.reason}
      error={form.errors.reason}
    />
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
