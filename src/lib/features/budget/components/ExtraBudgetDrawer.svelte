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
  import { regionalManager } from '#lib/features/settings/RegionalManager.svelte.ts';
  import * as m from '#lib/paraglide/messages.js';
  import { monthNames } from '../utils/budget-year';

  interface Props {
    year: number;
    initialMonth: number;
    currency: string;
    /** Resolves to whether it was saved; the drawer stays open when it wasn't */
    onSave: (extra: { month: number; amount: number; reason: string | null }) => Promise<boolean>;
    onClose: () => void;
  }

  const { year, initialMonth, currency, onSave, onClose }: Props = $props();

  // The limit of the backend
  const MAX_REASON_LENGTH = 500;

  let isSubmitting = $state(false);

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
    if (!form.isValid || amount === null) return;
    isSubmitting = true;
    try {
      const saved = await onSave({ month: Number(month), amount, reason: reason.trim() || null });
      if (saved) onClose();
    } finally {
      isSubmitting = false;
    }
  }
</script>

<DrawerShell open {onClose} size="md" hasChanges={form.isDirty} labelledby="extra-drawer-title">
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
