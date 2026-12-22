<script lang="ts">
  import type { RollingStock } from '$lib/types/railway-model';
  import InPlaceEdit from '$lib/components/InPlaceEdit.svelte';
  import { getFlag } from '$lib/utils/flags';
  import * as m from '$lib/paraglide/messages';
  import { seriesLabel } from './rolling-stock-summary';

  interface Props {
    unit: RollingStock;
    editable: boolean;
    onSaveRoadNumber: (value: string) => Promise<void>;
  }

  const { unit, editable, onSaveRoadNumber }: Props = $props();

  const series = $derived(seriesLabel(unit));
</script>

<div class="flex min-w-0 flex-wrap items-center gap-x-2 gap-y-1">
  <span class="text-lg leading-none" title={unit.country_code ?? ''}>
    {getFlag(unit.country_code)}
  </span>
  {#if unit.railway_company}
    <span class="text-sm text-muted-foreground">
      {unit.railway_company}
    </span>
  {/if}
  {#if editable}
    <div class="min-w-0 font-mono text-sm font-bold whitespace-nowrap text-foreground">
      <InPlaceEdit
        value={unit.road_number ?? ''}
        placeholder={m.road_number()}
        onSave={onSaveRoadNumber}
      />
    </div>
  {:else}
    <span class="font-mono text-sm font-bold whitespace-nowrap text-foreground normal-case">
      {unit.road_number ?? '—'}
    </span>
  {/if}
  {#if series}
    <span
      class="rounded-full border border-primary/40 bg-primary/10 px-2 py-0.5 text-xs font-medium text-[color:var(--primary-text,var(--primary))]"
    >
      {series}
    </span>
  {/if}
</div>
