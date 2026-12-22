<script lang="ts">
  import type { PrototypeView, ServiceLevel } from '$lib/bindings';
  import DisclosureSection from '$lib/components/DisclosureSection.svelte';
  import { FormInput, FormSelect } from '$lib/components/drawer';
  import {
    getServiceLevelOptions,
    getSubcategoryOptions,
    type LabelledOption
  } from '$lib/components/model-details/components/constants';
  import * as m from '$lib/paraglide/messages.js';
  import { hasServiceLevel } from '../utils/prototypes';

  interface Props {
    id: string;
    prototype: PrototypeView;
    // Empty when they are as in the prototype
    type: string;
    serviceLevel: ServiceLevel | '';
    friendlyName: string;
    disabled?: boolean;
  }

  let {
    id,
    prototype,
    type = $bindable(),
    serviceLevel = $bindable(),
    friendlyName = $bindable(),
    disabled = false
  }: Props = $props();

  const types = $derived(getSubcategoryOptions(prototype.category));
  const serviceLevels = getServiceLevelOptions();
  // The class of the prototype only describes vehicles of its own type
  const inheritedServiceLevel = $derived(type === '' ? prototype.serviceLevel : null);

  function labelOf(options: LabelledOption[], value: string | null | undefined): string | null {
    return value ? (options.find((option) => option.id === value)?.label ?? value) : null;
  }

  function asPrototype(value: string | null): string {
    return value ? m.rolling_stock_as_prototype_value({ value }) : m.rolling_stock_as_prototype();
  }

  function withInherited(options: LabelledOption[], inherited: string) {
    return [
      { value: '', label: inherited },
      ...options
        .filter((option) => option.id !== '')
        .map((option) => ({ value: option.id, label: option.label }))
    ];
  }

  const typePlaceholder = $derived(asPrototype(labelOf(types, prototype.rollingStockType)));
  const servicePlaceholder = $derived(asPrototype(labelOf(serviceLevels, inheritedServiceLevel)));

  const summary = $derived(
    [labelOf(types, type), labelOf(serviceLevels, serviceLevel), friendlyName.trim()]
      .filter(Boolean)
      .join(' · ')
  );
</script>

<DisclosureSection title={m.rolling_stock_differs_title()} {summary}>
  <p class="mb-3 text-xs text-muted-foreground">{m.rolling_stock_differs_hint()}</p>
  <div class="grid gap-3 sm:grid-cols-2">
    <FormSelect
      id="{id}-type"
      label={m.rolling_stock_field_type()}
      options={withInherited(types, typePlaceholder)}
      bind:value={type}
      placeholder={typePlaceholder}
      {disabled}
    />
    {#if hasServiceLevel(prototype.category)}
      <FormSelect
        id="{id}-service-level"
        label={m.rolling_stock_field_service_level()}
        options={withInherited(serviceLevels, servicePlaceholder)}
        bind:value={serviceLevel}
        placeholder={servicePlaceholder}
        {disabled}
      />
    {/if}
    <FormInput
      id="{id}-friendly-name"
      label={m.rolling_stock_own_nickname()}
      bind:value={friendlyName}
      placeholder={prototype.friendlyName ?? m.rolling_stock_placeholder_friendly_name()}
      {disabled}
    />
  </div>
</DisclosureSection>
