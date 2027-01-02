<script lang="ts">
  import Copy from '@lucide/svelte/icons/copy';
  import X from '@lucide/svelte/icons/x';
  import type { PrototypeView, RollingStockCategory } from '#lib/bindings.ts';
  import { Button } from '#lib/components/index.ts';
  import { FormInput, FormSelect } from '#lib/components/drawer/index.ts';
  import {
    getCategoryOptions,
    getServiceLevelOptions,
    getSubcategoryOptions,
    type LabelledOption
  } from '#lib/utils/vehicle-options.ts';
  import type { RollingStockFormEntry } from '#lib/features/collecting/types/AddModelFormTypes.ts';
  import { summarizeDetails } from '#lib/features/collecting/utils/rollingStockDetailsSummary.ts';
  import {
    LiveryPicker,
    getPrototypeLibrary,
    PrototypeOverrides,
    PrototypePicker
  } from '#lib/features/prototypes/index.ts';
  import { hasServiceLevel, prototypeName } from '#lib/utils/prototypes.ts';
  import * as m from '#lib/paraglide/messages.js';

  const prototypeLibrary = getPrototypeLibrary();

  interface Props {
    /** Entry data bound two-way */
    entry: RollingStockFormEntry;
    /** Whether remove button is enabled (disabled if only entry) */
    canRemove: boolean;
    /** Callback to remove this entry */
    onRemove: () => void;
    /** Adds another vehicle that starts from this one */
    onDuplicate?: () => void;
    /** Validation errors for this entry */
    errors?: { prototypeId?: string; category?: string; type?: string };
  }

  let { entry = $bindable(), canRemove, onRemove, onDuplicate, errors }: Props = $props();

  const prototype = $derived(prototypeLibrary.findPrototype(entry.prototypeId));
  const companyId = $derived(
    prototype?.railwayCompanyId ?? entry.newPrototype?.railwayCompanyId ?? null
  );
  const newPrototypeLabel = $derived(
    entry.newPrototype
      ? prototypeName({
          seriesCode: entry.newPrototype.seriesCode,
          seriesLabel: entry.newPrototype.series
        })
      : null
  );
  const detailsSummary = $derived(
    entry.details ? summarizeDetails(entry.details, prototype?.category ?? entry.category) : []
  );

  function toOptions(options: LabelledOption[]) {
    return options.map(({ id, label }) => ({ value: id, label }));
  }

  function selectPrototype(selected: PrototypeView) {
    // Liveries belong to a company, and the rest was different from the previous prototype
    if (selected.railwayCompanyId !== companyId) {
      entry.liveryId = null;
      entry.newLivery = null;
    }
    entry.type = '';
    entry.serviceLevel = '';
    entry.friendlyName = '';
    entry.newPrototype = null;
    entry.category = selected.category;
    entry.prototypeId = selected.id;
  }

  function changeCategory(value: string | null) {
    entry.category = (value || null) as RollingStockCategory | null;
    entry.type = '';
    if (!hasServiceLevel(entry.category)) entry.serviceLevel = '';
  }
</script>

<div class="space-y-4 rounded-lg border border-border bg-card p-4 text-card-foreground">
  <div class="space-y-1">
    <PrototypePicker
      id="prototype-{entry.uid}"
      selectedId={entry.prototypeId}
      pendingLabel={newPrototypeLabel}
      onSelect={selectPrototype}
      error={errors?.prototypeId}
    />
    {#if entry.newPrototype}
      <p class="text-xs text-muted-foreground">{m.rolling_stock_new_on_save()}</p>
    {/if}
  </div>

  {#if entry.newPrototype}
    <div class="grid grid-cols-1 gap-4 md:grid-cols-2">
      <FormSelect
        id="category-{entry.uid}"
        label={m.rolling_stock_field_category()}
        options={toOptions(getCategoryOptions())}
        bind:value={() => entry.category, changeCategory}
        placeholder={m.rolling_stock_select_category()}
        error={errors?.category}
        required
      />
      {#if entry.category}
        <FormSelect
          id="type-{entry.uid}"
          label={m.rolling_stock_field_type()}
          options={toOptions(getSubcategoryOptions(entry.category))}
          bind:value={entry.type}
          placeholder={m.rolling_stock_select_sub_type()}
          error={errors?.type}
          required={entry.category === 'LOCOMOTIVE'}
        />
      {/if}
      {#if hasServiceLevel(entry.category)}
        <FormSelect
          id="service-level-{entry.uid}"
          label={m.rolling_stock_field_service_level()}
          options={toOptions(getServiceLevelOptions())}
          bind:value={entry.serviceLevel}
        />
      {/if}
    </div>
  {/if}

  <div class="grid grid-cols-1 gap-4 md:grid-cols-2">
    <div class="space-y-1">
      <LiveryPicker
        id="livery-{entry.uid}"
        {companyId}
        selectedId={entry.liveryId}
        pendingLabel={entry.newLivery}
        onSelect={(livery) => {
          entry.liveryId = livery?.id ?? null;
          entry.newLivery = null;
        }}
      />
      {#if entry.newLivery}
        <p class="text-xs text-muted-foreground">{m.rolling_stock_new_on_save()}</p>
      {/if}
    </div>
    <FormInput
      id="road-number-{entry.uid}"
      label={m.add_model_road_number()}
      bind:value={entry.roadNumber}
      placeholder={m.rolling_stock_placeholder_road_number()}
      class="font-mono"
    />
  </div>

  {#if prototype}
    <PrototypeOverrides
      id="entry-{entry.uid}"
      {prototype}
      bind:type={entry.type}
      bind:serviceLevel={entry.serviceLevel}
      bind:friendlyName={entry.friendlyName}
    />
  {/if}

  {#if detailsSummary.length > 0}
    <section class="space-y-2 border-t border-border pt-3" aria-labelledby="details-{entry.uid}">
      <h4 id="details-{entry.uid}" class="text-[10px] text-muted-foreground uppercase">
        {m.catalogue_details_title()}
      </h4>
      <dl class="grid grid-cols-1 gap-x-6 gap-y-1 text-xs sm:grid-cols-2">
        {#each detailsSummary as { label, value } (label)}
          <div class="flex justify-between gap-3">
            <dt class="text-muted-foreground">{label}</dt>
            <dd class="text-right text-foreground">{value}</dd>
          </div>
        {/each}
      </dl>
    </section>
  {/if}

  <div class="flex flex-wrap justify-end gap-2">
    {#if onDuplicate}
      <Button
        type="button"
        variant="ghost"
        size="sm"
        class="min-h-11 sm:min-h-8"
        onclick={onDuplicate}
      >
        <Copy size={16} aria-hidden="true" />
        <span>{m.add_model_duplicate_rolling_stock()}</span>
      </Button>
    {/if}
    <Button
      type="button"
      variant="ghost"
      size="sm"
      class="min-h-11 text-destructive hover:bg-destructive/10 sm:min-h-8"
      disabled={!canRemove}
      onclick={onRemove}
    >
      <X size={16} aria-hidden="true" />
      <span>{m.add_model_remove_rolling_stock()}</span>
    </Button>
  </div>
</div>
