<script lang="ts">
  import { goto } from '$app/navigation';
  import { resolve } from '$app/paths';
  import ArrowDown from '@lucide/svelte/icons/arrow-down';
  import ArrowUp from '@lucide/svelte/icons/arrow-up';
  import type { FormationUsageView } from '#lib/bindings.ts';
  import FormationLinks from '#lib/components/FormationLinks.svelte';
  import ModelThumbnail from '#lib/components/ModelThumbnail.svelte';
  import * as m from '#lib/paraglide/messages.js';
  import type { DepotGroup, DepotSort, DepotSortKey, DepotVehicle } from '../utils/depot-vehicles';
  import { groupTitle } from '../utils/group-title';

  interface Props {
    groups: DepotGroup[];
    sort: DepotSort;
    onSort: (key: DepotSortKey) => void;
    /** The train formations that a vehicle is in */
    formationsOf: (vehicleId: string) => FormationUsageView[];
  }

  const { groups, sort, onSort, formationsOf }: Props = $props();

  const headClass = 'border-b border-border px-3 text-left text-xs font-medium';
  const cellClass = 'border-b border-border px-3 py-2 align-middle';
  const vehicleHref = (vehicle: DepotVehicle) =>
    resolve(`collection/${vehicle.collectionItemId.split(':').pop() ?? ''}`);

  /** The whole row opens the vehicle; its links already open something by themselves */
  function openRow(event: MouseEvent, vehicle: DepotVehicle) {
    if (event.target instanceof Element && event.target.closest('a')) return;
    void goto(vehicleHref(vehicle));
  }
</script>

{#snippet SortHeader(key: DepotSortKey, label: string, className = '')}
  {const active = $derived(sort.key === key)}
  <th
    scope="col"
    class="{headClass} {className}"
    aria-sort={active ? (sort.descending ? 'descending' : 'ascending') : undefined}
  >
    <button
      type="button"
      class={[
        'flex min-h-11 cursor-pointer items-center gap-1 rounded-sm text-left md:min-h-9',
        active ? 'text-foreground' : 'text-muted-foreground hover:text-foreground'
      ]}
      onclick={() => onSort(key)}
    >
      {label}
      {#if active}
        {const Arrow = $derived(sort.descending ? ArrowDown : ArrowUp)}
        <Arrow size={14} aria-hidden="true" />
      {/if}
    </button>
  </th>
{/snippet}

<!-- Columns follow the space the table gets, not the window, as the sidebar varies -->
<div class="@container w-full">
  <table class="w-full border-separate border-spacing-0 text-sm">
    <thead>
      <tr>
        <th scope="col" class="{headClass} w-22 text-muted-foreground">
          {m.collection_table_photo()}
        </th>
        {@render SortHeader('title', m.depot_vehicle())}
        {@render SortHeader('company', m.depot_company(), 'hidden @2xl:table-cell')}
        {@render SortHeader('livery', m.depot_livery(), 'hidden @2xl:table-cell')}
        {@render SortHeader('epoch', m.depot_era(), 'hidden @3xl:table-cell')}
        {@render SortHeader('productCode', m.depot_model(), 'hidden @4xl:table-cell')}
        {@render SortHeader('dccAddress', m.depot_dcc_address(), 'w-24')}
      </tr>
    </thead>
    {#each groups as group (group.id)}
      <tbody>
        <tr>
          <th
            scope="rowgroup"
            colspan="7"
            class="border-b border-border px-3 pt-6 pb-2 text-left text-xl font-semibold"
          >
            {groupTitle(group.id)}
            <span class="text-base font-normal text-muted-foreground tabular-nums">
              {group.vehicles.length}
            </span>
          </th>
        </tr>
        {#each group.vehicles as vehicle (vehicle.id)}
          {const formations = $derived(formationsOf(vehicle.id))}
          <tr class="cursor-pointer hover:bg-muted/50" onclick={(event) => openRow(event, vehicle)}>
            <td class={cellClass}><ModelThumbnail modelId={vehicle.railwayModelId} /></td>
            <!-- Long words may break, or they would push the table past a phone screen -->
            <th scope="row" class="{cellClass} text-left font-normal wrap-anywhere">
              <a
                href={vehicleHref(vehicle)}
                class="line-clamp-2 rounded-sm text-base font-medium text-foreground outline-none focus-visible:ring-2 focus-visible:ring-ring"
              >
                {vehicle.title}
              </a>
              {#if vehicle.description}
                <span class="line-clamp-1 text-muted-foreground">{vehicle.description}</span>
              {/if}
              {#if vehicle.company || vehicle.livery}
                <span class="line-clamp-1 text-muted-foreground @2xl:hidden">
                  {[vehicle.company, vehicle.livery].filter(Boolean).join(' · ')}
                </span>
              {/if}
              {#if formations.length > 0}
                <div class="flex flex-wrap gap-x-2 text-muted-foreground">
                  <span>{m.formations_page_title()}:</span>
                  <FormationLinks {formations} />
                </div>
              {/if}
            </th>
            <td class="{cellClass} hidden @2xl:table-cell">{vehicle.company ?? '—'}</td>
            <td class="{cellClass} hidden @2xl:table-cell">{vehicle.livery ?? '—'}</td>
            <td class="{cellClass} hidden @3xl:table-cell">{vehicle.epoch ?? '—'}</td>
            <td class="{cellClass} hidden @4xl:table-cell">
              {vehicle.manufacturer}
              <span class="font-mono">{vehicle.productCode}</span>
            </td>
            <td class={cellClass}>
              {#if vehicle.dccAddress !== null}
                <span class="font-mono text-base font-medium text-foreground">
                  {vehicle.dccAddress}
                </span>
              {:else}
                <span class="text-xs text-muted-foreground">{vehicle.control ?? '—'}</span>
              {/if}
            </td>
          </tr>
        {/each}
      </tbody>
    {/each}
  </table>
</div>
