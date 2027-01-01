<script lang="ts">
  import { resolve } from '$app/paths';
  import Cpu from '@lucide/svelte/icons/cpu';
  import Pencil from '@lucide/svelte/icons/pencil';
  import Eraser from '@lucide/svelte/icons/eraser';
  import Trash2 from '@lucide/svelte/icons/trash-2';
  import { Button } from '#lib/components/index.ts';
  import ActionMenu from '#lib/components/ActionMenu.svelte';
  import ModelThumbnail from '#lib/components/ModelThumbnail.svelte';
  import SortHeader from '#lib/components/SortHeader.svelte';
  import * as m from '#lib/paraglide/messages.js';
  import { groupTitle } from '../utils/digital-vehicles';
  import type {
    DigitalGroup,
    DigitalSort,
    DigitalSortKey,
    DigitalVehicle
  } from '../utils/digital-vehicles';

  interface Props {
    groups: DigitalGroup[];
    sort: DigitalSort;
    onSort: (key: DigitalSortKey) => void;
    /** Vehicles whose address is also used by another one */
    duplicates: ReadonlySet<string>;
    onSetUp: (vehicle: DigitalVehicle) => void;
    onRemove: (vehicle: DigitalVehicle, what: 'address' | 'decoder') => void;
  }

  const { groups, sort, onSort, duplicates, onSetUp, onRemove }: Props = $props();

  const headClass =
    'border-b border-border px-3 py-2 text-left text-xs font-medium text-muted-foreground';
  const cellClass = 'border-b border-border px-3 py-2 align-middle';
  const vehicleHref = (vehicle: DigitalVehicle) =>
    resolve(`collection/${vehicle.collectionItemId.split(':').pop() ?? ''}`);

  function actionsOf(vehicle: DigitalVehicle) {
    const hasAddress = vehicle.address !== null;
    return [
      hasAddress && {
        label: m.dcc_management_edit(),
        icon: Pencil,
        onSelect: () => onSetUp(vehicle)
      },
      hasAddress && {
        label: m.dcc_management_remove_address(),
        icon: Eraser,
        onSelect: () => onRemove(vehicle, 'address')
      },
      vehicle.decoderId !== null && {
        label: m.dcc_management_remove_decoder(),
        icon: Trash2,
        destructive: true,
        onSelect: () => onRemove(vehicle, 'decoder')
      }
    ].filter((action) => action !== false);
  }
</script>

{#snippet header(key: DigitalSortKey, label: string, className = '')}
  <SortHeader {key} {label} {sort} {onSort} class={className} />
{/snippet}

<!-- Columns follow the space the table gets, not the window, as the sidebar varies -->
<div class="@container w-full">
  <table class="w-full border-separate border-spacing-0 text-sm">
    <thead>
      <tr>
        {@render header('address', m.depot_dcc_address(), 'w-20')}
        <th scope="col" class="{headClass} hidden w-22 @lg:table-cell">
          {m.collection_table_photo()}
        </th>
        {@render header('title', m.depot_vehicle())}
        {@render header('company', m.depot_company(), 'hidden @3xl:table-cell')}
        {@render header('equipment', m.dcc_management_decoder_label(), 'hidden @2xl:table-cell')}
        <th scope="col" class="{headClass} w-16">
          <span class="sr-only">{m.maintenance_more_actions()}</span>
        </th>
      </tr>
    </thead>
    {#each groups as group (group.id)}
      <tbody>
        <tr>
          <th
            scope="rowgroup"
            colspan="6"
            class="border-b border-border px-3 pt-6 pb-2 text-left text-xl font-semibold"
          >
            {groupTitle(group.id)}
            <span class="text-base font-normal text-muted-foreground tabular-nums">
              {group.vehicles.length}
            </span>
          </th>
        </tr>
        {#each group.vehicles as vehicle (vehicle.id)}
          <tr class="hover:bg-muted/50">
            <td class={cellClass}>
              {#if vehicle.address !== null}
                <button
                  type="button"
                  class="min-h-11 cursor-pointer rounded-sm font-mono text-lg font-semibold text-foreground tabular-nums underline decoration-border underline-offset-4 outline-none hover:decoration-current focus-visible:ring-2 focus-visible:ring-ring md:min-h-9"
                  aria-label={`${m.dcc_management_edit()}: ${vehicle.address}, ${vehicle.title}`}
                  onclick={() => onSetUp(vehicle)}
                >
                  {vehicle.address}
                </button>
              {:else}
                <span class="text-muted-foreground" aria-hidden="true">—</span>
              {/if}
            </td>
            <td class="{cellClass} hidden @lg:table-cell">
              <ModelThumbnail modelId={vehicle.railwayModelId} />
            </td>
            <!-- Long words may break, or they would push the table past a phone screen -->
            <th scope="row" class="{cellClass} text-left font-normal wrap-anywhere">
              <a
                href={vehicleHref(vehicle)}
                class="line-clamp-2 rounded-sm text-base font-medium text-foreground outline-none hover:underline focus-visible:ring-2 focus-visible:ring-ring"
              >
                {vehicle.title}
              </a>
              {#if vehicle.description}
                <span class="line-clamp-1 text-muted-foreground">{vehicle.description}</span>
              {/if}
              {#if vehicle.company}
                <span class="line-clamp-1 text-muted-foreground @3xl:hidden">
                  {vehicle.company}
                </span>
              {/if}
              {#if vehicle.equipment}
                <span class="line-clamp-1 text-muted-foreground @2xl:hidden">
                  {vehicle.equipment}
                </span>
              {/if}
              {#if duplicates.has(vehicle.id)}
                <span
                  class="block text-xs font-medium text-[color:var(--primary-text,var(--primary))]"
                >
                  {m.dcc_management_duplicate_address()}
                </span>
              {/if}
            </th>
            <td class="{cellClass} hidden @3xl:table-cell">{vehicle.company ?? '—'}</td>
            <td class="{cellClass} hidden @2xl:table-cell">{vehicle.equipment ?? '—'}</td>
            <td class="{cellClass} text-right">
              <div class="flex items-center justify-end gap-1">
                {#if vehicle.address === null}
                  {const label = $derived(
                    group.id === 'ready'
                      ? m.dcc_management_install_decoder()
                      : m.dcc_management_set_address()
                  )}
                  <Button
                    variant="outline"
                    class="h-11 md:h-9"
                    aria-label={`${label}: ${vehicle.title}`}
                    onclick={() => onSetUp(vehicle)}
                  >
                    <Cpu size={18} aria-hidden="true" />
                    <span class="hidden @xl:inline">{label}</span>
                  </Button>
                {/if}
                {#if vehicle.address !== null || vehicle.decoderId !== null}
                  <ActionMenu
                    label={`${m.maintenance_more_actions()}: ${vehicle.title}`}
                    actions={actionsOf(vehicle)}
                  />
                {/if}
              </div>
            </td>
          </tr>
        {/each}
      </tbody>
    {/each}
  </table>
</div>
