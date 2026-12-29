<script lang="ts">
  import { railwayCompanyOptions } from '#lib/utils/favourite-options.ts';
  import { onMount, untrack } from 'svelte';
  import type { PrototypeView, RailwayCompany } from '#lib/bindings.ts';
  import { Button, Checkbox } from '#lib/components/index.ts';
  import { FormInput, FormSelect } from '#lib/components/drawer/index.ts';
  import { createDrawerForm } from '#lib/components/drawer/createDrawerForm.svelte.ts';
  import * as m from '#lib/paraglide/messages.js';
  import { getLocale } from '#lib/paraglide/runtime.js';
  import { getErrorMessage } from '#lib/shared/domain/index.ts';
  import type { TrainFormationState } from '../TrainFormationState.svelte';
  import { kindLabel, VEHICLE_KINDS, type VehicleKind } from '../utils/formation-vehicles';

  interface Props {
    formations: TrainFormationState;
    /** What the user was looking for, to start from */
    seriesCode: string;
    kind: VehicleKind | null;
    onDirtyChange: (dirty: boolean) => void;
    onCreated: (prototype: PrototypeView) => Promise<void>;
    onCancel: () => void;
  }

  const { formations, seriesCode, kind, onDirtyChange, onCreated, onCancel }: Props = $props();

  const MAX_SERIES_LENGTH = 50;

  /** Cars are hauled; everything else has a motor, unless the user says otherwise */
  const isUsuallyMotorized = (value: string) =>
    value !== 'PASSENGER_CAR' && value !== 'FREIGHT_CAR';

  let companies = $state.raw<RailwayCompany[]>([]);
  let isSubmitting = $state(false);
  let error = $state<string | null>(null);
  let motorizedChoice = $state<boolean | null>(null);

  const form = createDrawerForm({
    initial: () =>
      untrack(() => ({
        companyId: '',
        seriesCode,
        friendlyName: '',
        kind: (kind ?? 'PASSENGER_CAR') as VehicleKind
      })),
    validate: (values) => {
      const length = values.seriesCode.trim().length;
      return {
        companyId: values.companyId ? undefined : m.formations_validation_company(),
        seriesCode:
          length === 0 || length > MAX_SERIES_LENGTH
            ? m.formations_validation_series({ max: MAX_SERIES_LENGTH })
            : undefined
      };
    }
  });

  const isMotorized = $derived(motorizedChoice ?? isUsuallyMotorized(form.values.kind));

  $effect(() => {
    onDirtyChange(form.isDirty);
  });

  onMount(async () => {
    const result = await formations.loadCompanies();
    if (result.ok) companies = result.data;
    else error = getErrorMessage(result.error);
  });

  async function handleSubmit() {
    if (isSubmitting) return;
    form.touch();
    if (!form.isValid) return;
    isSubmitting = true;
    error = null;
    const result = await formations.createPrototype({
      railwayCompanyId: form.values.companyId,
      category: form.values.kind,
      seriesCode: form.values.seriesCode.trim(),
      isMotorized,
      defaultIsDummy: false,
      texts: { friendlyName: { [getLocale()]: form.values.friendlyName.trim() || null } }
    });
    if (result.ok) await onCreated(result.data);
    else error = getErrorMessage(result.error);
    isSubmitting = false;
  }
</script>

<form
  class="space-y-6"
  novalidate
  onsubmit={(event) => {
    event.preventDefault();
    void handleSubmit();
  }}
>
  <FormSelect
    id="prototype-company"
    label={m.form_new_model_railway_company()}
    required
    isSearchable
    placeholder={m.form_new_model_select_placeholder()}
    options={railwayCompanyOptions(companies)}
    bind:value={form.values.companyId}
    error={form.errors.companyId}
  />
  <FormInput
    id="prototype-series"
    label={m.formations_prototype_series_code()}
    placeholder="E.444"
    required
    bind:value={form.values.seriesCode}
    error={form.errors.seriesCode}
  />
  <FormInput
    id="prototype-friendly-name"
    label={m.form_new_model_friendly_name()}
    bind:value={form.values.friendlyName}
  />
  <FormSelect
    id="prototype-kind"
    label={m.formations_kind()}
    options={VEHICLE_KINDS.map((value) => ({ value, label: kindLabel(value) }))}
    bind:value={form.values.kind}
  />
  <label class="flex min-h-11 cursor-pointer items-center gap-3 text-sm">
    <Checkbox
      checked={isMotorized}
      onchange={(event) => (motorizedChoice = event.currentTarget.checked)}
    />
    {m.formations_motorized()}
  </label>
  {#if error}<p role="alert" class="text-sm text-destructive">{error}</p>{/if}
  <div class="flex justify-end gap-3">
    <Button type="button" variant="ghost" class="h-11 md:h-9" onclick={onCancel}>
      {m.common_cancel()}
    </Button>
    <Button type="submit" class="h-11 md:h-9" disabled={isSubmitting}>
      {m.formations_create_and_add()}
    </Button>
  </div>
</form>
