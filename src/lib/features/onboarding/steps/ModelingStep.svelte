<script lang="ts">
  import type { MeasureUnit, PowerMethod } from '#lib/bindings.ts';
  import * as m from '#lib/paraglide/messages.js';
  import { currencyOptions, scaleOptions } from '#lib/utils/enum-options.ts';
  import ChoiceGroup from '#lib/components/ChoiceGroup.svelte';
  import type { OnboardingConfig } from '../types';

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
  <ChoiceGroup
    label={m.currency_label()}
    name="onboarding-currency"
    value={config.currency}
    options={currencyOptions()}
    onSelect={(currency) => (config.currency = currency)}
    {disabled}
    class="grid-cols-2 sm:grid-cols-3"
  />
  <p class="text-xs text-muted-foreground">{m.onboarding_currency_hint()}</p>
</div>
