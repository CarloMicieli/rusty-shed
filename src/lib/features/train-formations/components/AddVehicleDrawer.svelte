<script lang="ts">
  import { onMount } from 'svelte';
  import Plus from '@lucide/svelte/icons/plus';
  import type { FormationElementView, PrototypeView } from '#lib/bindings.ts';
  import { Button, Input, Skeleton } from '#lib/components/index.ts';
  import { DrawerHeader, DrawerShell } from '#lib/components/drawer/index.ts';
  import * as m from '#lib/paraglide/messages.js';
  import {
    kindLabel,
    prototypeDetails,
    VEHICLE_KINDS,
    type VehicleKind
  } from '../utils/formation-vehicles';
  import { filterPrototypes, groupByCompany } from '#lib/features/prototypes/utils/prototypes.ts';
  import type { TrainFormationState } from '../TrainFormationState.svelte';
  import PrototypeForm from './PrototypeForm.svelte';
  import VehicleShape from './VehicleShape.svelte';

  interface Props {
    formations: TrainFormationState;
    /** The vehicles in the train so far */
    elements: FormationElementView[];
    onAdd: (prototype: PrototypeView) => Promise<void>;
    onClose: () => void;
  }

  const { formations, elements, onAdd, onClose }: Props = $props();

  let query = $state('');
  let kind = $state<VehicleKind | null>(null);
  let isCreating = $state(false);
  let isFormDirty = $state(false);
  let isAdding = $state(false);

  const groups = $derived(
    groupByCompany(filterPrototypes(formations.prototypes, { query, category: kind }))
  );
  const isLoading = $derived(formations.isPrototypesLoading && formations.prototypes.length === 0);

  onMount(() => {
    void formations.loadPrototypes();
  });

  const countInTrain = (prototype: PrototypeView) =>
    elements.filter((element) => element.prototype.id === prototype.id).length;

  async function add(prototype: PrototypeView) {
    if (isAdding) return;
    isAdding = true;
    try {
      await onAdd(prototype);
    } finally {
      isAdding = false;
    }
  }

  function closeForm() {
    isCreating = false;
    isFormDirty = false;
  }
</script>

<DrawerShell open {onClose} size="md" hasChanges={isFormDirty} labelledby="add-vehicle-title">
  {#snippet header({ requestClose })}
    <DrawerHeader
      id="add-vehicle-title"
      title={isCreating ? m.formations_new_prototype() : m.formations_add_vehicle()}
      subtitle={m.formations_vehicles_in_train({ count: elements.length })}
      icon={Plus}
      onClose={requestClose}
    />
  {/snippet}

  {#if isCreating}
    <PrototypeForm
      {formations}
      seriesCode={query.trim()}
      {kind}
      onDirtyChange={(dirty) => (isFormDirty = dirty)}
      onCreated={async (prototype) => {
        closeForm();
        await add(prototype);
        void formations.loadPrototypes();
      }}
      onCancel={closeForm}
    />
  {:else}
    <div class="space-y-4">
      <Input
        type="search"
        class="h-11 w-full"
        aria-label={m.formations_search_prototypes()}
        placeholder={m.formations_search_prototypes()}
        bind:value={query}
      />
      <div class="flex flex-wrap gap-2" role="group" aria-label={m.formations_kind()}>
        {#each VEHICLE_KINDS as option (option)}
          <button
            type="button"
            aria-pressed={kind === option}
            onclick={() => (kind = kind === option ? null : option)}
            class={[
              'h-11 cursor-pointer rounded-md border px-3 text-sm transition-colors outline-none focus-visible:ring-2 focus-visible:ring-ring md:h-9',
              kind === option
                ? 'border-primary bg-primary/15 font-medium text-foreground'
                : 'border-border text-muted-foreground hover:text-foreground'
            ]}
          >
            {kindLabel(option)}
          </button>
        {/each}
      </div>

      {#if isLoading}
        <div class="space-y-2" role="status" aria-label={m.app_loading()}>
          {#each { length: 5 }, i (i)}
            <Skeleton class="h-14 w-full" />
          {/each}
        </div>
      {:else}
        {#each groups as group (group.companyId)}
          <section aria-labelledby={`company-${group.companyId}`}>
            <h3
              id={`company-${group.companyId}`}
              class="border-b border-border py-2 text-lg font-semibold"
            >
              {group.companyName}
            </h3>
            <ul>
              {#each group.items as prototype (prototype.id)}
                {const count = $derived(countInTrain(prototype))}
                <li class="border-b border-border">
                  <button
                    type="button"
                    class="flex min-h-14 w-full cursor-pointer items-center gap-3 rounded-sm px-1 py-2 text-left text-sm outline-none hover:bg-muted/50 focus-visible:ring-2 focus-visible:ring-ring"
                    onclick={() => void add(prototype)}
                  >
                    <VehicleShape {prototype} class="text-muted-foreground" />
                    <span class="min-w-0 flex-1 wrap-anywhere">
                      <span class="block text-base font-medium text-foreground">
                        {prototype.seriesCode}
                      </span>
                      <span class="line-clamp-1 text-muted-foreground">
                        {prototypeDetails(prototype)}
                      </span>
                    </span>
                    {#if count > 0}
                      <span
                        class="shrink-0 text-xs font-medium text-[color:var(--primary-text,var(--primary))] tabular-nums"
                      >
                        {m.formations_times_in_train({ count })}
                      </span>
                    {/if}
                    <Plus size={18} class="shrink-0 text-muted-foreground" aria-hidden="true" />
                  </button>
                </li>
              {/each}
            </ul>
          </section>
        {:else}
          <p class="py-6 text-center text-muted-foreground">{m.depot_no_results()}</p>
        {/each}
      {/if}
    </div>
  {/if}

  {#snippet footer({ requestClose })}
    {#if !isCreating}
      <div class="flex items-center justify-between gap-3 px-4 py-3">
        <Button variant="outline" class="h-11 md:h-9" onclick={() => (isCreating = true)}>
          {m.formations_not_listed()}
        </Button>
        <Button class="h-11 md:h-9" onclick={requestClose}>{m.formations_done()}</Button>
      </div>
    {/if}
  {/snippet}
</DrawerShell>
