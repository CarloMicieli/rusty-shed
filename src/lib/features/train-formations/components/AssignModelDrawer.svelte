<script lang="ts">
  import { onMount } from 'svelte';
  import Link2 from '@lucide/svelte/icons/link-2';
  import type { FormationElementView } from '#lib/bindings.ts';
  import { Button, Input, Skeleton } from '#lib/components/index.ts';
  import { DrawerHeader, DrawerShell } from '#lib/components/drawer/index.ts';
  import FilterChip from '#lib/components/FilterChip.svelte';
  import ModelThumbnail from '#lib/components/ModelThumbnail.svelte';
  import { createDepotState, matchesQuery, type DepotVehicle } from '#lib/features/depot/index.ts';
  import * as m from '#lib/paraglide/messages.js';
  import { getErrorMessage, type SafeResult } from '#lib/shared/domain/index.ts';
  import { FormationUsageState } from '#lib/state/formation-usage.svelte.ts';
  import { assignableVehicles } from '../utils/formation-vehicles';
  import VehicleInUseDialog from './VehicleInUseDialog.svelte';

  interface Props {
    /** The place in the train to fill */
    element: FormationElementView;
    elements: FormationElementView[];
    /** The drawer stays open, with the reason, when the model wasn't assigned */
    onAssign: (vehicleId: string) => Promise<SafeResult<unknown>>;
    /** Like `onAssign`, and frees the places that the model has in the other formations */
    onMove: (vehicleId: string) => Promise<SafeResult<unknown>>;
    onClose: () => void;
  }

  const { element, elements, onAssign, onMove, onClose }: Props = $props();

  // Its own, so that the search of the depot page stays as it is
  const depot = createDepotState();
  const usage = new FormationUsageState();

  let query = $state('');
  let onlyFree = $state(false);
  /** The model in use elsewhere that was chosen, until the user says what to do */
  let inUse = $state.raw<DepotVehicle | null>(null);
  let isSaving = $state(false);
  let error = $state<string | null>(null);

  const isFree = (vehicle: DepotVehicle) => usage.formationsOf(vehicle.id).length === 0;
  const isListed = (vehicle: DepotVehicle) =>
    matchesQuery(vehicle, query) && (!onlyFree || isFree(vehicle));

  const loadError = $derived(depot.error ?? usage.error);
  const candidates = $derived(assignableVehicles(element.prototype, depot.vehicles, elements));
  const hasCandidates = $derived(candidates.sameSeries.length + candidates.others.length > 0);
  const sections = $derived(
    [
      {
        id: 'same-series',
        title: m.formations_same_series({ series: element.prototype.seriesCode }),
        vehicles: candidates.sameSeries.filter(isListed)
      },
      {
        id: 'others',
        title: m.formations_other_vehicles(),
        vehicles: candidates.others.filter(isListed)
      }
    ].filter((section) => section.vehicles.length > 0)
  );

  onMount(load);

  function load() {
    void depot.load();
    void usage.load();
  }

  // The train itself is not among them: its models are not listed
  const formationNames = (vehicle: DepotVehicle) =>
    usage.formationsOf(vehicle.id).map(({ formation_name }) => formation_name);

  function choose(vehicle: DepotVehicle) {
    if (isSaving) return;
    if (isFree(vehicle)) void save(vehicle, onAssign);
    else inUse = vehicle;
  }

  async function save(vehicle: DepotVehicle, assign: typeof onAssign) {
    inUse = null;
    isSaving = true;
    error = null;
    const result = await assign(vehicle.id);
    isSaving = false;
    if (result.ok) onClose();
    else error = getErrorMessage(result.error);
  }
</script>

<DrawerShell open {onClose} {error} size="md" labelledby="assign-model-title">
  {#snippet header({ requestClose })}
    <DrawerHeader
      id="assign-model-title"
      title={m.formations_assign_model()}
      subtitle={`${element.prototype.seriesCode} · ${element.prototype.railwayCompanyName}`}
      icon={Link2}
      onClose={requestClose}
    />
  {/snippet}

  {#if loadError}
    <div class="space-y-4 p-4 text-center" role="alert">
      <p class="text-destructive">{getErrorMessage(loadError)}</p>
      <Button variant="outline" disabled={depot.isLoading || usage.isLoading} onclick={load}>
        {m.maintenance_error_retry()}
      </Button>
    </div>
  {:else if !depot.hasLoaded || !usage.hasLoaded}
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
      <FilterChip
        size="touch"
        option={{
          label: m.formations_only_free(),
          selected: onlyFree,
          onSelect: () => (onlyFree = !onlyFree)
        }}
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
                  onclick={() => choose(vehicle)}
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
                    {#if !isFree(vehicle)}
                      <span class="line-clamp-2 font-medium text-foreground">
                        {m.formations_used_in({ names: formationNames(vehicle).join(', ') })}
                      </span>
                    {/if}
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

{#if inUse}
  {const vehicle = $derived(inUse)}
  <VehicleInUseDialog
    model={vehicle.title}
    formationNames={formationNames(vehicle)}
    onMove={() => void save(vehicle, onMove)}
    onKeepBoth={() => void save(vehicle, onAssign)}
    onClose={() => (inUse = null)}
  />
{/if}
