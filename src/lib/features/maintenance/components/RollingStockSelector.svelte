<script lang="ts">
  import { onMount } from 'svelte';
  import SearchableSelect from '#lib/components/SearchableSelect.svelte';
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

  function handleSelect(id: string) {
    selectedId = id;
    onSelect?.(id);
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
      <SearchableSelect
        id="rolling-stock-select"
        options={choice.vehicles}
        value={selectedId ?? ''}
        placeholder={m.maintenance_create_card_placeholder()}
        onSelect={handleSelect}
      />
    {/if}
  </div>
{/if}
