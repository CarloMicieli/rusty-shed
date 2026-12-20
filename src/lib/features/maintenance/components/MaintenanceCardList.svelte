<script lang="ts">
  import * as m from '$lib/paraglide/messages.js';
  import type { MaintenanceEntry, MaintenanceGroups } from '../utils/maintenance-entries';
  import MaintenanceCardItem from './MaintenanceCardItem.svelte';

  interface Props {
    groups: MaintenanceGroups;
    /** Receives the id of the owned vehicle to service */
    onLogService: (ownedRollingStockId: string) => void;
  }

  const { groups, onLogService }: Props = $props();
</script>

{#snippet Section(id: string, title: string, entries: MaintenanceEntry[], empty?: string)}
  {#if entries.length > 0 || empty}
    <section aria-labelledby={id}>
      <h2 {id} class="mb-2 text-xl font-semibold">
        {title}
        {#if entries.length > 0}
          <span class="text-base font-normal text-muted-foreground tabular-nums">
            {entries.length}
          </span>
        {/if}
      </h2>
      {#if entries.length > 0}
        <ul class="divide-y divide-border border-y border-border">
          {#each entries as entry (entry.card.id)}
            <MaintenanceCardItem {entry} {onLogService} />
          {/each}
        </ul>
      {:else}
        <p class="text-muted-foreground">{empty}</p>
      {/if}
    </section>
  {/if}
{/snippet}

<div class="space-y-10">
  {@render Section(
    'maintenance-due',
    m.maintenance_group_due(),
    groups.due,
    m.maintenance_group_due_empty()
  )}
  {@render Section('maintenance-upcoming', m.maintenance_group_upcoming(), groups.upcoming)}
  {@render Section('maintenance-unscheduled', m.home_service_unscheduled(), groups.unscheduled)}
</div>
