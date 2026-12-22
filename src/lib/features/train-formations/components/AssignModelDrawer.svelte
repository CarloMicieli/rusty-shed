<script lang="ts">
  import { onMount } from 'svelte';
  import Link2 from '@lucide/svelte/icons/link-2';
  import type { FormationElementView } from '$lib/bindings';
  import { Button, Input, Skeleton } from '$lib/components';
  import { DrawerHeader, DrawerShell } from '$lib/components/drawer';
  import ModelThumbnail from '$lib/components/ModelThumbnail.svelte';
  import {
    matchesQuery,
    toDepotVehicle,
    type DepotVehicle
  } from '$lib/features/depot/utils/depot-vehicles';
  import * as m from '$lib/paraglide/messages.js';
  import { getErrorMessage } from '$lib/services';
  import { getOwnedVehicles } from '../services/formations.service';
  import { assignableVehicles } from '../utils/formation-vehicles';

  interface Props {
    /** The place in the train to fill */
    element: FormationElementView;
    elements: FormationElementView[];
    /** Resolves to whether the model was assigned; the drawer stays open when it wasn't */
    onAssign: (vehicleId: string) => Promise<boolean>;
    onClose: () => void;
  }

  const { element, elements, onAssign, onClose }: Props = $props();

  let vehicles = $state.raw<DepotVehicle[] | null>(null);
  let error = $state<string | null>(null);
  let query = $state('');
  let isSaving = $state(false);

  const candidates = $derived(assignableVehicles(element.prototype, vehicles ?? [], elements));
  const hasCandidates = $derived(candidates.sameSeries.length + candidates.others.length > 0);
  const sections = $derived(
    [
      {
        id: 'same-series',
        title: m.formations_same_series({ series: element.prototype.seriesCode }),
        vehicles: candidates.sameSeries.filter((vehicle) => matchesQuery(vehicle, query))
      },
      {
        id: 'others',
        title: m.formations_other_vehicles(),
        vehicles: candidates.others.filter((vehicle) => matchesQuery(vehicle, query))
      }
    ].filter((section) => section.vehicles.length > 0)
  );

  async function load() {
    error = null;
    const result = await getOwnedVehicles();
    if (result.ok) vehicles = result.data.rollingStocks.map(toDepotVehicle);
    else error = getErrorMessage(result.error);
  }

  onMount(() => {
    void load();
  });

  async function assign(vehicle: DepotVehicle) {
    if (isSaving) return;
    isSaving = true;
    try {
      if (await onAssign(vehicle.id)) onClose();
    } finally {
      isSaving = false;
    }
  }
</script>

<DrawerShell open {onClose} size="md" labelledby="assign-model-title">
  {#snippet header({ requestClose })}
    <DrawerHeader
      id="assign-model-title"
      title={m.formations_assign_model()}
      subtitle={`${element.prototype.seriesCode} · ${element.prototype.railwayCompanyName}`}
      icon={Link2}
      onClose={requestClose}
    />
  {/snippet}

  {#if error}
    <div class="space-y-4 p-4 text-center" role="alert">
      <p class="text-destructive">{error}</p>
      <Button variant="outline" onclick={() => void load()}>{m.maintenance_error_retry()}</Button>
    </div>
  {:else if vehicles === null}
    <div class="space-y-2" role="status" aria-label={m.app_loading()}>
      {#each { length: 5 }, i (i)}
        <Skeleton class="h-14 w-full" />
      {/each}
    </div>
  {:else if !hasCandidates}
    <p class="py-6 text-center text-muted-foreground">{m.formations_no_models_to_assign()}</p>
  {:else}
    <div class="space-y-4">
      <Input
        type="search"
        class="h-11 w-full"
        aria-label={m.formations_search_models()}
        placeholder={m.formations_search_models()}
        bind:value={query}
      />
      {#each sections as section (section.id)}
        <section aria-labelledby={`assign-${section.id}`}>
          <h3 id={`assign-${section.id}`} class="border-b border-border py-2 text-lg font-semibold">
            {section.title}
          </h3>
          <ul>
            {#each section.vehicles as vehicle (vehicle.id)}
              <li class="border-b border-border">
                <button
                  type="button"
                  class="flex min-h-14 w-full cursor-pointer items-center gap-3 rounded-sm px-1 py-2 text-left text-sm outline-none hover:bg-muted/50 focus-visible:ring-2 focus-visible:ring-ring"
                  onclick={() => void assign(vehicle)}
                >
                  <ModelThumbnail modelId={vehicle.railwayModelId} class="shrink-0" />
                  <span class="min-w-0 flex-1 wrap-anywhere">
                    <span class="line-clamp-1 text-base font-medium text-foreground">
                      {vehicle.title}
                    </span>
                    <span class="line-clamp-1 text-muted-foreground">
                      {[vehicle.company, vehicle.livery, vehicle.epoch].filter(Boolean).join(' · ')}
                    </span>
                    <span class="line-clamp-1 text-muted-foreground">
                      {vehicle.manufacturer}
                      <span class="font-mono">{vehicle.productCode}</span>
                    </span>
                  </span>
                </button>
              </li>
            {/each}
          </ul>
        </section>
      {:else}
        <p class="py-6 text-center text-muted-foreground">{m.depot_no_results()}</p>
      {/each}
    </div>
  {/if}

  {#snippet footer({ requestClose })}
    <div class="flex justify-end px-4 py-3">
      <Button variant="ghost" class="h-11 md:h-9" onclick={requestClose}>
        {m.common_cancel()}
      </Button>
    </div>
  {/snippet}
</DrawerShell>
