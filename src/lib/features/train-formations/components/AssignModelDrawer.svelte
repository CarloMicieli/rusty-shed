<script lang="ts">
  import { onMount } from 'svelte';
  import ArrowLeftRight from '@lucide/svelte/icons/arrow-left-right';
  import CircleQuestionMark from '@lucide/svelte/icons/circle-question-mark';
  import Link2 from '@lucide/svelte/icons/link-2';
  import type { Closeness, FormationCandidateView, FormationElementView } from '#lib/bindings.ts';
  import { Button, Input, Skeleton } from '#lib/components/index.ts';
  import { DrawerHeader, DrawerShell } from '#lib/components/drawer/index.ts';
  import FilterChip from '#lib/components/FilterChip.svelte';
  import ModelThumbnail from '#lib/components/ModelThumbnail.svelte';
  import { createDepotState, matchesQuery, type DepotVehicle } from '#lib/features/depot/index.ts';
  import * as m from '#lib/paraglide/messages.js';
  import {
    getErrorMessage,
    type NormalizedError,
    type SafeResult
  } from '#lib/shared/domain/index.ts';
  import { FormationUsageState } from '#lib/state/formation-usage.svelte.ts';
  import { prototypeName } from '#lib/utils/prototypes.ts';
  import { candidateGroups } from '../utils/formation-vehicles';
  import { acceptedFamily, matchDetails, typeAndClass } from '../utils/vehicle-match';
  import VehicleInUseDialog from './VehicleInUseDialog.svelte';

  interface Props {
    /** The place in the train to fill */
    element: FormationElementView;
    elements: FormationElementView[];
    /** Compares the models with the place */
    loadCandidates: () => Promise<SafeResult<FormationCandidateView[]>>;
    /** The drawer stays open, with the reason, when the model wasn't assigned */
    onAssign: (vehicleId: string) => Promise<SafeResult<unknown>>;
    /** Like `onAssign`, and frees the places that the model has in the other formations */
    onMove: (vehicleId: string) => Promise<SafeResult<unknown>>;
    onClose: () => void;
  }

  const { element, elements, loadCandidates, onAssign, onMove, onClose }: Props = $props();

  // Its own, so that the search of the depot page stays as it is
  const depot = createDepotState();
  const usage = new FormationUsageState();

  /** Null until they are compared */
  let candidates = $state.raw<FormationCandidateView[] | null>(null);
  let candidatesError = $state.raw<NormalizedError | null>(null);
  let query = $state('');
  let onlyFree = $state(false);
  /** The model in use elsewhere that was chosen, until the user says what to do */
  let inUse = $state.raw<DepotVehicle | null>(null);
  let isSaving = $state(false);
  let error = $state<string | null>(null);

  const isFree = (vehicle: DepotVehicle) => usage.formationsOf(vehicle.id).length === 0;
  const isListed = (vehicle: DepotVehicle) =>
    matchesQuery(vehicle, query) && (!onlyFree || isFree(vehicle));

  const loadError = $derived(depot.error ?? usage.error ?? candidatesError);
  const groups = $derived(candidateGroups(candidates ?? [], depot.vehicles, elements));
  const hasMatch = $derived(
    groups.some(({ items }) =>
      items.some(({ candidate }) => candidate.comparison.outcome !== 'SUBSTITUTE')
    )
  );
  const sections = $derived(
    groups
      .map((group) => ({ ...group, items: group.items.filter(({ vehicle }) => isListed(vehicle)) }))
      .filter((group) => group.items.length > 0)
  );
  const family = $derived(acceptedFamily(element));

  const GROUP_TITLES: Record<Closeness, () => string> = {
    PROTOTYPE: m.formations_group_prototype,
    FAMILY_AND_TYPE: m.formations_group_family_type,
    FAMILY: m.formations_group_family,
    OTHER: m.formations_other_vehicles
  };

  onMount(load);

  function load() {
    void depot.load();
    void usage.load();
    void compare();
  }

  async function compare() {
    const result = await loadCandidates();
    candidatesError = result.ok ? null : result.error;
    if (result.ok) candidates = result.data;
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
      subtitle={[
        family ? m.formations_any_of_family({ family }) : prototypeName(element.prototype),
        element.prototype.railwayCompanyName
      ].join(' · ')}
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
  {:else if !depot.hasLoaded || !usage.hasLoaded || candidates === null}
    <div class="space-y-2" role="status" aria-label={m.app_loading()}>
      {#each { length: 5 }, i (i)}
        <Skeleton class="h-14 w-full" />
      {/each}
    </div>
  {:else if groups.length === 0}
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
      {#if !hasMatch}
        <p class="text-sm text-muted-foreground">{m.formations_no_match()}</p>
      {/if}
      {#each sections as section (section.id)}
        <section aria-labelledby={`assign-${section.id}`}>
          <h3 id={`assign-${section.id}`} class="border-b border-border py-2 text-lg font-semibold">
            {GROUP_TITLES[section.id]()}
          </h3>
          <ul>
            {#each section.items as { vehicle, candidate } (vehicle.id)}
              {const kind = $derived(typeAndClass(candidate.facts))}
              {const isSubstitute = $derived(candidate.comparison.outcome === 'SUBSTITUTE')}
              <!-- The substitutes of the last group are other vehicles, which its title tells -->
              {const differences = $derived(
                matchDetails(
                  element,
                  candidate,
                  section.id === 'OTHER' && isSubstitute ? 'PROTOTYPE' : undefined
                )
              )}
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
                    {#if kind}<span class="line-clamp-1">{kind}</span>{/if}
                    {#if vehicle.description}
                      <span class="line-clamp-2 text-muted-foreground">{vehicle.description}</span>
                    {/if}
                    <span class="line-clamp-1 text-muted-foreground">
                      {[vehicle.company, vehicle.livery, vehicle.epoch].filter(Boolean).join(' · ')}
                    </span>
                    <span class="line-clamp-1 text-muted-foreground">
                      {vehicle.manufacturer}
                      <span class="font-mono">{vehicle.productCode}</span>
                    </span>
                    {#each differences as difference (difference)}
                      <span class="flex items-start gap-1 font-medium text-foreground">
                        {#if isSubstitute}
                          <ArrowLeftRight size={14} class="mt-1 shrink-0" aria-hidden="true" />
                        {:else}
                          <CircleQuestionMark size={14} class="mt-1 shrink-0" aria-hidden="true" />
                        {/if}
                        {difference}
                      </span>
                    {/each}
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
