<script lang="ts">
  import { onMount } from 'svelte';
  import type { OwnedRollingStockView } from '#lib/bindings.ts';
  import * as m from '#lib/paraglide/messages.js';
  import { ServiceableVehicles } from './MaintenanceFormStates.svelte';

  type Props = {
    selectedId: string | null;
    /** Whether the vehicles are loaded and there are none to choose from */
    isEmpty?: boolean;
    onSelect?: (id: string | null) => void;
  };
  let { selectedId = $bindable(), isEmpty = $bindable(false), onSelect }: Props = $props();

  const choice = new ServiceableVehicles();

  onMount(async () => {
    await choice.load();
    isEmpty = !choice.error && choice.vehicles.length === 0;
  });

  function handleChange(event: Event) {
    const target = event.target as HTMLSelectElement;
    const value = target.value || null;
    selectedId = value;
    onSelect?.(value);
  }

  // Format display text for rolling stock
  function formatRollingStock(rs: OwnedRollingStockView): string {
    const parts = [rs.railwayCompanyName, rs.series, rs.roadNumber].filter(Boolean);
    return parts.join(' - ') || rs.id;
  }
</script>

{#if isEmpty}
  <div class="space-y-1 text-sm">
    <p class="font-medium text-foreground">{m.maintenance_create_card_no_vehicles()}</p>
    <p class="text-muted-foreground">{m.maintenance_create_card_no_vehicles_hint()}</p>
  </div>
{:else}
  <div class="space-y-2">
    <label
      for="rolling-stock-select"
      class="text-[10px] font-bold tracking-[0.2em] text-muted-foreground uppercase"
    >
      {m.maintenance_create_card_select_rolling_stock()}
    </label>
    {#if choice.isLoading}
      <div class="flex h-10 items-center px-3 text-sm text-muted-foreground">
        <span class="mr-2 h-4 w-4 animate-spin rounded-full border-2 border-border border-t-primary"
        ></span>
        {m.app_loading()}
      </div>
    {:else if choice.error}
      <p class="text-xs font-medium text-destructive">{choice.error}</p>
    {:else}
      <select
        id="rolling-stock-select"
        class="flex h-10 w-full rounded-md border border-border bg-card px-3 py-2 text-sm text-foreground ring-offset-background transition-all focus:border-primary/50 focus:ring-2 focus:ring-ring focus:outline-none disabled:cursor-not-allowed disabled:opacity-50"
        value={selectedId ?? ''}
        onchange={handleChange}
      >
        <option value="" disabled>{m.maintenance_create_card_placeholder()}</option>
        {#each choice.vehicles as rs (rs.id)}
          <option value={rs.id} class="bg-card text-foreground">
            {formatRollingStock(rs)}
          </option>
        {/each}
      </select>
    {/if}
  </div>
{/if}
