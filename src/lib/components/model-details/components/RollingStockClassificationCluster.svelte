<script lang="ts">
  import type { RollingStock } from '$lib/types/railway-model';
  import type { RollingStockCategory } from '$lib/bindings';
  import BadgePicker from '$lib/components/BadgePicker.svelte';
  import * as m from '$lib/paraglide/messages';
  import { getCategoryOptions, getSubcategoryOptions } from './constants';
  import type { RollingStockUnitSpecsFormState } from './rolling-stock-unit-specs-form-state';

  interface Props {
    unit: RollingStock;
    editable: boolean;
    specLoaded: boolean;
    formState: RollingStockUnitSpecsFormState | undefined;
    onSaveType: (type: string) => Promise<void>;
  }

  const { unit, editable, specLoaded, formState, onSaveType }: Props = $props();

  const category = $derived((formState?.category ?? unit.category) as RollingStockCategory | null);
  const categoryLabel = $derived(
    getCategoryOptions().find((option) => option.id === category)?.label ??
      unit.rolling_stock_type ??
      '—'
  );
  const typeOptions = $derived(getSubcategoryOptions(category));
  const typeLabel = $derived(
    typeOptions.find((option) => option.id === unit.subcategory)?.label ?? null
  );
</script>

<!-- The category comes from the prototype, which is chosen in the specifications drawer -->
{#if editable && specLoaded && typeOptions.length > 0}
  <div class="flex items-center gap-1 text-sm text-muted-foreground">
    <span>{categoryLabel}</span>
    <span class="text-muted-foreground/40" aria-hidden="true">•</span>
    <BadgePicker
      value={formState?.subcategory ?? ''}
      options={[
        { id: '', label: m.rolling_stock_as_prototype() },
        ...typeOptions.filter((option) => option.id !== '')
      ]}
      onSelect={onSaveType}
    />
  </div>
{:else}
  <div class="text-sm text-muted-foreground">
    {categoryLabel}{#if typeLabel}
      <span aria-hidden="true" class="text-muted-foreground/40"> • </span>{typeLabel}
    {/if}
  </div>
{/if}
