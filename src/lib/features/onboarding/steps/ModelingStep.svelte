<script lang="ts">
  import type { MeasureUnit, PowerMethod } from '#lib/bindings.ts';
  import * as m from '#lib/paraglide/messages.js';
  import { scaleOptions } from '#lib/utils/enum-options.ts';
  import ChoiceGroup from '../components/ChoiceGroup.svelte';
  import type { OnboardingConfig } from '../onboarding-state.svelte';

  interface Props {
    config: OnboardingConfig;
    disabled?: boolean;
  }

  const { config, disabled = false }: Props = $props();

  const unitOptions: { value: MeasureUnit; label: string }[] = [
    { value: 'Metric', label: m.settings_unit_metric() },
    { value: 'Imperial', label: m.settings_unit_imperial() }
  ];

  const powerOptions: { value: PowerMethod; label: string; helper: string }[] = [
    { value: 'AC', label: m.settings_power_ac(), helper: m.settings_power_ac_helper() },
    { value: 'DC', label: m.settings_power_dc(), helper: m.settings_power_dc_helper() },
    {
      value: 'TRIX_EXPRESS',
      label: m.settings_power_trix(),
      helper: m.settings_power_trix_helper()
    }
  ];
</script>

<div class="space-y-6">
  <ChoiceGroup
    label={m.settings_scale_label()}
    name="onboarding-scale"
    value={config.favouriteScale}
    options={scaleOptions()}
    onSelect={(scale) => (config.favouriteScale = scale)}
    {disabled}
    class="grid-cols-2 sm:grid-cols-4"
  />
  <ChoiceGroup
    label={m.settings_power_label()}
    name="onboarding-power"
    value={config.powerMethod}
    options={powerOptions}
    onSelect={(method) => (config.powerMethod = method)}
    {disabled}
    class="sm:grid-cols-3"
  />
  <ChoiceGroup
    label={m.settings_unit_label()}
    name="onboarding-unit"
    value={config.measureUnit}
    options={unitOptions}
    onSelect={(unit) => (config.measureUnit = unit)}
    {disabled}
    class="grid-cols-2"
  />
</div>
