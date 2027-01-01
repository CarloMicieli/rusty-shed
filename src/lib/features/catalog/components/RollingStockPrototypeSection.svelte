<script lang="ts">
  import { untrack } from 'svelte';
  import { isCarCategory } from '#lib/utils/rolling-stock-summary.ts';
  import * as m from '#lib/paraglide/messages.js';
  import type { PrototypeView, ServiceLevel } from '#lib/bindings.ts';
  import { DrawerSectionCard, FormInput } from '#lib/components/drawer/index.ts';
  import {
    LiveryPicker,
    getPrototypeLibrary,
    PrototypeOverrides,
    PrototypePicker
  } from '#lib/features/prototypes/index.ts';

  const prototypeLibrary = getPrototypeLibrary();

  interface Props {
    prototypeId: string;
    prototypeError?: string;
    liveryId: string | null;
    roadNumber: string;
    depot: string;
    // What differs from the prototype; empty when it is the same
    type: string;
    serviceLevel: ServiceLevel | '';
    friendlyName: string;
    onPrototypeSelect?: (prototype: PrototypeView) => void;
    disabled?: boolean;
  }

  let {
    prototypeId = $bindable(),
    prototypeError,
    liveryId = $bindable(),
    roadNumber = $bindable(),
    depot = $bindable(),
    type = $bindable(),
    serviceLevel = $bindable(),
    friendlyName = $bindable(),
    onPrototypeSelect,
    disabled = false
  }: Props = $props();

  const prototype = $derived(prototypeLibrary.findPrototype(prototypeId));

  // Cars have no depot; one recorded for a car anyway can still be corrected
  const hadDepot = untrack(() => !!depot);
  const showDepot = $derived(hadDepot || !isCarCategory(prototype?.category ?? null));

  function selectPrototype(selected: PrototypeView) {
    if (selected.id === prototypeId) return;
    // Liveries belong to a company, and the rest was different from the previous prototype
    if (selected.railwayCompanyId !== prototype?.railwayCompanyId) liveryId = null;
    type = '';
    serviceLevel = '';
    friendlyName = '';
    prototypeId = selected.id;
    onPrototypeSelect?.(selected);
  }
</script>

<DrawerSectionCard label={m.rolling_stock_create_section_prototype()}>
  <div class="space-y-4">
    <PrototypePicker
      id="proto-prototype"
      selectedId={prototypeId}
      onSelect={selectPrototype}
      error={prototypeError}
      {disabled}
    />
    <LiveryPicker
      id="proto-livery"
      companyId={prototype?.railwayCompanyId ?? null}
      selectedId={liveryId}
      onSelect={(livery) => (liveryId = livery?.id ?? null)}
      {disabled}
    />
    <div class="grid grid-cols-2 gap-3">
      <FormInput
        id="proto-road-number"
        label={m.rolling_stock_field_road_number()}
        bind:value={roadNumber}
        placeholder={m.rolling_stock_placeholder_road_number()}
        class="font-mono"
        {disabled}
      />
      {#if showDepot}
        <FormInput
          id="proto-depot"
          label={m.rolling_stock_field_depot()}
          bind:value={depot}
          placeholder={m.rolling_stock_placeholder_depot()}
          {disabled}
        />
      {/if}
    </div>
    {#if prototype}
      <PrototypeOverrides
        id="proto"
        {prototype}
        bind:type
        bind:serviceLevel
        bind:friendlyName
        {disabled}
      />
    {/if}
  </div>
</DrawerSectionCard>
