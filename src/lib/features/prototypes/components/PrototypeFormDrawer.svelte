<script lang="ts">
  import { Portal } from 'bits-ui';
  import { untrack } from 'svelte';
  import TrainFront from '@lucide/svelte/icons/train-front';
  import type { PrototypeView, RollingStockCategory, ServiceLevel } from '#lib/bindings.ts';
  import { Button, Checkbox } from '#lib/components/index.ts';
  import {
    DrawerFooter,
    DrawerHeader,
    DrawerShell,
    FormInput,
    FormSelect
  } from '#lib/components/drawer/index.ts';
  import { createDrawerForm } from '#lib/components/drawer/createDrawerForm.svelte.ts';
  import {
    getCategoryOptions,
    getServiceLevelOptions,
    getSubcategoryOptions
  } from '#lib/utils/vehicle-options.ts';
  import * as m from '#lib/paraglide/messages.js';
  import { getErrorMessage } from '#lib/shared/domain/index.ts';
  import { getPrototypeLibrary } from '../PrototypeLibrary.svelte';
  import { localizedText } from '#lib/utils/localized-text.ts';
  import { familiesOf, filterLiveries, hasServiceLevel } from '#lib/utils/prototypes.ts';
  import CompanySelect from './CompanySelect.svelte';
  import LocalizedFields from '#lib/components/LocalizedFields.svelte';

  const prototypeLibrary = getPrototypeLibrary();

  interface Props {
    /** The prototype to edit; a new one is added when missing */
    prototype?: PrototypeView | null;
    /** The class that a new prototype starts with, such as what the user searched for */
    seriesCode?: string;
    onSaved: (prototype: PrototypeView) => void;
    onClose: () => void;
  }

  const { prototype = null, seriesCode = '', onSaved, onClose }: Props = $props();

  const fieldId = $props.id();

  let isSaving = $state(false);
  let saveError = $state<string | null>(null);

  const form = createDrawerForm({
    initial: () =>
      untrack(() => ({
        companyId: prototype?.railwayCompanyId ?? '',
        category: (prototype?.category ?? '') as RollingStockCategory | '',
        seriesCode: prototype?.seriesCode ?? seriesCode,
        variantCode: prototype?.variantCode ?? '',
        familyCode: prototype?.familyCode ?? '',
        type: (prototype?.rollingStockType ?? '') as string,
        serviceLevel: (prototype?.serviceLevel ?? '') as ServiceLevel | '',
        elementsCount: (prototype?.elementsCount ?? '') as number | string | null,
        isPermanentlyCoupled: prototype?.isPermanentlyCoupled ?? null,
        /** Null until the user chooses, as it follows the category */
        isMotorized: prototype?.isMotorized ?? null,
        defaultIsDummy: prototype?.defaultIsDummy ?? false,
        seriesLabel: localizedText(prototype?.texts.seriesLabel),
        friendlyName: localizedText(prototype?.texts.friendlyName),
        notes: localizedText(prototype?.texts.notes)
      })),
    validate: (values) => {
      const elements = Number(values.elementsCount || 1);
      return {
        companyId: values.companyId ? undefined : m.formations_validation_company(),
        category: values.category ? undefined : m.add_model_validation_rs_category(),
        seriesCode: values.seriesCode.trim() ? undefined : m.prototypes_validation_class(),
        type:
          values.category === 'LOCOMOTIVE' && !values.type
            ? m.add_model_validation_rs_locomotive_type()
            : undefined,
        elementsCount:
          Number.isInteger(elements) && elements >= 1
            ? undefined
            : m.prototypes_validation_elements()
      };
    }
  });

  const values = $derived(form.values);
  const category = $derived(values.category || null);
  const isInUse = $derived((prototype?.usageCount ?? 0) > 0);
  const isMultipleUnit = $derived(category === 'RAILCAR' || category === 'ELECTRIC_MULTIPLE_UNIT');
  const isMotorized = $derived(
    values.isMotorized ??
      (category !== null && category !== 'PASSENGER_CAR' && category !== 'FREIGHT_CAR')
  );
  const typeOptions = $derived(
    getSubcategoryOptions(category).map(({ id, label }) => ({ value: id, label }))
  );

  /** The families that the vehicle may belong to, to choose one instead of typing it */
  const families = $derived(
    familiesOf(prototypeLibrary.prototypes ?? [], values.companyId, category).filter(
      (family) => family !== values.familyCode
    )
  );

  const symbolVehicle = $derived({
    // Its own drawing is wrong once it becomes another kind of vehicle
    id:
      prototype?.railwayCompanyId === values.companyId &&
      prototype.category === category &&
      (prototype.rollingStockType ?? '') === values.type
        ? prototype.id
        : undefined,
    railwayCompanyId: values.companyId,
    familyCode: values.familyCode.trim(),
    category: category ?? undefined,
    rollingStockType: (values.type || null) as PrototypeView['rollingStockType']
  });

  function changeCategory(value: string | null) {
    values.category = (value ?? '') as RollingStockCategory | '';
    // The types and the service levels depend on the category
    values.type = '';
    if (!hasServiceLevel(category)) values.serviceLevel = '';
  }

  async function handleSubmit(event?: SubmitEvent) {
    event?.preventDefault();
    // It may be opened from another form
    event?.stopPropagation();
    if (isSaving) return;
    form.touch();
    if (!form.isValid || !category) return;
    isSaving = true;
    saveError = null;
    const result = await prototypeLibrary.savePrototype(prototype?.id ?? null, {
      railwayCompanyId: values.companyId,
      category,
      seriesCode: values.seriesCode.trim(),
      variantCode: values.variantCode.trim() || null,
      familyCode: values.familyCode.trim() || null,
      rollingStockType: values.type || null,
      serviceLevel: values.serviceLevel || null,
      elementsCount: values.elementsCount ? Number(values.elementsCount) : null,
      isPermanentlyCoupled: values.isPermanentlyCoupled,
      isMotorized,
      defaultIsDummy: values.defaultIsDummy,
      texts: {
        seriesLabel: $state.snapshot(values.seriesLabel),
        friendlyName: $state.snapshot(values.friendlyName),
        notes: $state.snapshot(values.notes)
      }
    });
    isSaving = false;
    if (result.ok) {
      onSaved(result.data);
      return;
    }
    saveError =
      result.error.kind === 'conflict'
        ? m.prototypes_error_duplicate()
        : `${m.prototypes_error_save()}: ${getErrorMessage(result.error)}`;
  }
</script>

<!-- Outside of the form it may be opened from, as forms can't be nested -->
<Portal>
  <DrawerShell
    open
    onClose={() => !isSaving && onClose()}
    hasChanges={form.isDirty}
    labelledby="{fieldId}-title"
    error={saveError}
  >
    {#snippet header({ requestClose })}
      <DrawerHeader
        id="{fieldId}-title"
        title={prototype ? m.prototypes_edit() : m.prototypes_add()}
        subtitle={m.prototypes_form_hint()}
        icon={TrainFront}
        onClose={requestClose}
        disabled={isSaving}
      />
    {/snippet}

    <form class="space-y-6" novalidate onsubmit={handleSubmit}>
      <!-- Lets Enter submit the form, as the footer is outside of it -->
      <button type="submit" class="hidden" aria-hidden="true" tabindex="-1"></button>

      {#if category}
        <!-- Loaded when needed: the drawings are large, and the pickers bring this drawer everywhere -->
        {#await import('./PrototypePreview.svelte') then { default: PrototypePreview }}
          <PrototypePreview
            id="{fieldId}-preview"
            vehicle={symbolVehicle}
            liveries={values.companyId
              ? filterLiveries(prototypeLibrary.liveries ?? [], { companyId: values.companyId })
              : []}
          />
        {/await}
      {/if}

      <div class="grid gap-4 sm:grid-cols-2">
        <CompanySelect
          id="{fieldId}-company"
          bind:value={form.values.companyId}
          error={form.errors.companyId}
          disabled={isSaving || isInUse}
        />
        <FormSelect
          id="{fieldId}-category"
          label={m.rolling_stock_field_category()}
          options={getCategoryOptions().map(({ id, label }) => ({ value: id, label }))}
          bind:value={() => values.category, changeCategory}
          placeholder={m.rolling_stock_select_category()}
          error={form.errors.category}
          disabled={isSaving || isInUse}
          required
        />
        {#if isInUse}
          <p class="text-xs text-muted-foreground sm:col-span-2">{m.prototypes_in_use_hint()}</p>
        {/if}
        <FormInput
          id="{fieldId}-class"
          label={m.prototypes_class()}
          placeholder="E.646"
          bind:value={form.values.seriesCode}
          error={form.errors.seriesCode}
          disabled={isSaving}
          required
        />
        <div>
          <FormInput
            id="{fieldId}-variant"
            label={m.prototypes_variant_code()}
            bind:value={form.values.variantCode}
            aria-describedby="{fieldId}-variant-hint"
            disabled={isSaving}
          />
          <p id="{fieldId}-variant-hint" class="mt-1 text-xs text-muted-foreground">
            {m.prototypes_variant_hint()}
          </p>
        </div>
        <div class="sm:col-span-2">
          <FormInput
            id="{fieldId}-family"
            label={m.prototypes_family()}
            bind:value={form.values.familyCode}
            aria-describedby="{fieldId}-family-hint"
            disabled={isSaving}
          />
          <p id="{fieldId}-family-hint" class="mt-1 text-xs text-muted-foreground">
            {m.prototypes_family_hint()}
          </p>
          {#if families.length > 0}
            <div
              class="mt-2 flex max-h-28 flex-wrap gap-2 overflow-y-auto p-0.5"
              role="group"
              aria-label={m.prototypes_family_known()}
            >
              {#each families as family (family)}
                <Button
                  variant="outline"
                  size="sm"
                  class="h-11 md:h-8"
                  disabled={isSaving}
                  onclick={() => (values.familyCode = family)}
                >
                  {family}
                </Button>
              {/each}
            </div>
          {/if}
        </div>
        {#if category}
          <FormSelect
            id="{fieldId}-type"
            label={m.rolling_stock_field_type()}
            options={typeOptions}
            bind:value={form.values.type}
            placeholder={m.rolling_stock_select_sub_type()}
            error={form.errors.type}
            required={category === 'LOCOMOTIVE'}
            disabled={isSaving}
          />
        {/if}
        {#if hasServiceLevel(category)}
          <FormSelect
            id="{fieldId}-service-level"
            label={m.rolling_stock_field_service_level()}
            options={getServiceLevelOptions().map(({ id, label }) => ({ value: id, label }))}
            bind:value={form.values.serviceLevel}
            disabled={isSaving}
          />
        {/if}
        {#if isMultipleUnit}
          <FormInput
            id="{fieldId}-elements"
            type="number"
            min="1"
            label={m.prototypes_elements_count()}
            bind:value={form.values.elementsCount}
            error={form.errors.elementsCount}
            disabled={isSaving}
          />
        {/if}
      </div>

      <div class="flex flex-wrap gap-x-6 gap-y-2 text-sm">
        <label class="flex min-h-11 cursor-pointer items-center gap-3 md:min-h-9">
          <Checkbox
            checked={isMotorized}
            onchange={(event) => (values.isMotorized = event.currentTarget.checked)}
            disabled={isSaving}
          />
          {m.prototypes_motorized()}
        </label>
        <label class="flex min-h-11 cursor-pointer items-center gap-3 md:min-h-9">
          <Checkbox bind:checked={form.values.defaultIsDummy} disabled={isSaving} />
          {m.prototypes_dummy()}
        </label>
        {#if isMultipleUnit}
          <label class="flex min-h-11 cursor-pointer items-center gap-3 md:min-h-9">
            <Checkbox
              checked={values.isPermanentlyCoupled ?? false}
              onchange={(event) => (values.isPermanentlyCoupled = event.currentTarget.checked)}
              disabled={isSaving}
            />
            {m.prototypes_coupled()}
          </label>
        {/if}
      </div>

      <section class="space-y-4 border-t border-border pt-6" aria-labelledby="{fieldId}-texts">
        <div>
          <h3 id="{fieldId}-texts" class="text-base font-semibold">
            {m.prototypes_section_texts()}
          </h3>
          <p class="text-xs text-muted-foreground">{m.prototypes_texts_hint()}</p>
        </div>
        <LocalizedFields
          id="{fieldId}-series"
          label={m.prototypes_series()}
          bind:value={form.values.seriesLabel}
          disabled={isSaving}
        />
        <LocalizedFields
          id="{fieldId}-nickname"
          label={m.prototypes_nickname()}
          bind:value={form.values.friendlyName}
          disabled={isSaving}
        />
        <LocalizedFields
          id="{fieldId}-notes"
          label={m.prototypes_notes()}
          bind:value={form.values.notes}
          multiline
          disabled={isSaving}
        />
      </section>
    </form>

    {#snippet footer({ requestClose })}
      <DrawerFooter
        cancelLabel={m.common_cancel()}
        submitLabel={m.common_save()}
        onCancel={requestClose}
        onSubmit={() => void handleSubmit()}
        submitting={isSaving}
      />
    {/snippet}
  </DrawerShell>
</Portal>
