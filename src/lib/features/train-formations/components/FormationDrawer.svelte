<script lang="ts">
  import Combine from '@lucide/svelte/icons/combine';
  import type {
    CreateTrainFormationArgs,
    FormationCategoryView,
    TrainFormationDetail
  } from '#lib/bindings.ts';
  import {
    DrawerFooter,
    DrawerHeader,
    DrawerShell,
    EpochPicker,
    FormInput,
    FormSelect
  } from '#lib/components/drawer/index.ts';
  import { createDrawerForm } from '#lib/components/drawer/createDrawerForm.svelte.ts';
  import * as m from '#lib/paraglide/messages.js';
  import { getErrorMessage, type SafeResult } from '#lib/shared/domain/index.ts';
  import { categoryName } from '../utils/category-name';
  import { yearsWarning } from '../utils/formation-period';
  import PeriodWarning from './PeriodWarning.svelte';

  interface Props {
    categories: FormationCategoryView[];
    /** The formation to edit, or null for a new one */
    formation: TrainFormationDetail | null;
    /** The drawer stays open, with the reason, when it wasn't saved */
    onSave: (args: CreateTrainFormationArgs) => Promise<SafeResult<unknown>>;
    onClose: () => void;
  }

  const { categories, formation, onSave, onClose }: Props = $props();

  // The limits of the backend
  const MIN_YEAR = 1900;
  const MAX_YEAR = 2100;
  const MAX_NAME_LENGTH = 100;
  const MAX_STATION_LENGTH = 100;
  const MAX_NUMBER_LENGTH = 50;

  let isSubmitting = $state(false);
  let error = $state<string | null>(null);

  function yearError(year: number | null): string | undefined {
    if (year === null) return undefined;
    return Number.isInteger(year) && year >= MIN_YEAR && year <= MAX_YEAR
      ? undefined
      : m.formations_validation_year({ min: MIN_YEAR, max: MAX_YEAR });
  }

  const form = createDrawerForm({
    initial: () => ({
      name: formation?.name ?? '',
      categoryId: formation?.category?.id ?? '',
      startYear: formation?.start_year ?? null,
      endYear: formation?.end_year ?? null,
      epoch: formation?.epoch ?? null,
      origin: formation?.route.origin ?? '',
      destination: formation?.route.destination ?? '',
      trainNumber: formation?.route.train_number ?? ''
    }),
    validate: ({ name, startYear, endYear }) => {
      const length = name.trim().length;
      return {
        name:
          length === 0 || length > MAX_NAME_LENGTH
            ? m.formations_validation_name({ max: MAX_NAME_LENGTH })
            : undefined,
        startYear: yearError(startYear),
        endYear:
          yearError(endYear) ??
          (startYear !== null && endYear !== null && startYear > endYear
            ? m.formations_validation_year_order()
            : undefined)
      };
    }
  });

  /** It doesn't keep the formation from being saved */
  const warning = $derived(
    form.errors.startYear || form.errors.endYear
      ? null
      : yearsWarning({
          epoch: form.values.epoch,
          start_year: form.values.startYear,
          end_year: form.values.endYear
        })
  );

  const categoryOptions = $derived(
    categories
      .map((category) => ({ value: category.id, label: categoryName(category) }))
      .sort((a, b) => a.label.localeCompare(b.label))
  );

  function readYear(event: Event & { currentTarget: HTMLInputElement }): number | null {
    const year = event.currentTarget.valueAsNumber;
    return Number.isNaN(year) ? null : year;
  }

  async function handleSubmit() {
    if (isSubmitting) return;
    form.touch();
    if (!form.isValid) return;
    const { name, categoryId, startYear, endYear, epoch, origin, destination, trainNumber } =
      form.values;
    isSubmitting = true;
    error = null;
    const result = await onSave({
      name: name.trim(),
      category_id: categoryId || null,
      start_year: startYear,
      end_year: endYear,
      epoch,
      notes: formation?.notes ?? null,
      route: {
        origin: origin.trim() || null,
        destination: destination.trim() || null,
        train_number: trainNumber.trim() || null
      }
    });
    isSubmitting = false;
    if (result.ok) onClose();
    else error = getErrorMessage(result.error);
  }
</script>

<DrawerShell
  open
  {onClose}
  {error}
  size="md"
  hasChanges={form.isDirty}
  labelledby="formation-drawer-title"
>
  {#snippet header({ requestClose })}
    <DrawerHeader
      id="formation-drawer-title"
      title={formation ? m.formations_edit_formation() : m.formations_new_formation()}
      subtitle={formation?.name ?? m.formations_page_title()}
      icon={Combine}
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

    <FormInput
      id="formation-name"
      label={m.formations_form_name_label()}
      placeholder={m.formations_form_name_placeholder()}
      required
      bind:value={form.values.name}
      error={form.errors.name}
    />
    <FormSelect
      id="formation-category"
      label={m.formations_form_category_label()}
      isSearchable
      options={categoryOptions}
      emptyOption={{ value: '', label: '—' }}
      bind:value={form.values.categoryId}
    />
    <div class="grid grid-cols-2 gap-4">
      <FormInput
        id="formation-start-year"
        label={m.formations_form_start_year_label()}
        type="number"
        min={MIN_YEAR}
        max={MAX_YEAR}
        value={form.values.startYear}
        oninput={(event) => (form.values.startYear = readYear(event))}
        error={form.errors.startYear}
      />
      <FormInput
        id="formation-end-year"
        label={m.formations_form_end_year_label()}
        type="number"
        min={MIN_YEAR}
        max={MAX_YEAR}
        value={form.values.endYear}
        oninput={(event) => (form.values.endYear = readYear(event))}
        error={form.errors.endYear}
      />
    </div>
    <EpochPicker label={m.formations_form_epoch_label()} bind:value={form.values.epoch} />
    <div aria-live="polite"><PeriodWarning text={warning} /></div>
    <FormInput
      id="formation-train-number"
      label={m.formations_form_train_number_label()}
      placeholder={m.formations_form_train_number_placeholder()}
      maxLength={MAX_NUMBER_LENGTH}
      bind:value={form.values.trainNumber}
    />
    <div class="grid grid-cols-2 gap-4">
      <FormInput
        id="formation-origin"
        label={m.formations_form_origin_label()}
        maxLength={MAX_STATION_LENGTH}
        bind:value={form.values.origin}
      />
      <FormInput
        id="formation-destination"
        label={m.formations_form_destination_label()}
        maxLength={MAX_STATION_LENGTH}
        bind:value={form.values.destination}
      />
    </div>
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
