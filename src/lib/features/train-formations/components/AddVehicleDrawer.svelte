<script lang="ts">
  import { onMount, untrack } from 'svelte';
  import Plus from '@lucide/svelte/icons/plus';
  import type {
    AddFormationElementArgs,
    FormationElementView,
    PrototypeView
  } from '#lib/bindings.ts';
  import { Button, Checkbox, Input, Skeleton } from '#lib/components/index.ts';
  import {
    DrawerHeader,
    DrawerShell,
    FormInput,
    FormSelect
  } from '#lib/components/drawer/index.ts';
  import * as m from '#lib/paraglide/messages.js';
  import { getErrorMessage, type SafeResult } from '#lib/shared/domain/index.ts';
  import {
    kindLabel,
    prototypeDetails,
    VEHICLE_KINDS,
    type VehicleKind
  } from '../utils/formation-vehicles';
  import { filterPrototypes, groupByCompany } from '#lib/utils/prototypes.ts';
  import type { TrainFormationState } from '../TrainFormationState.svelte';
  import PrototypeForm from './PrototypeForm.svelte';
  import SymbolImage from '#lib/components/rolling-stock-symbol/SymbolImage.svelte';

  interface Props {
    formations: TrainFormationState;
    /** The vehicles in the train so far */
    elements: FormationElementView[];
    /** The vehicle to add the new ones after; at the end of the train without one */
    after?: FormationElementView | null;
    /** Returns the places that were added */
    onAdd: (args: AddFormationElementArgs) => Promise<SafeResult<FormationElementView[]>>;
    onClose: () => void;
  }

  const { formations, elements, after = null, onAdd, onClose }: Props = $props();

  // The limit of the backend
  const MAX_VEHICLES = 50;
  /** The places that are not after a certain vehicle, whose value is its id */
  const FRONT = 'front';
  const END = 'end';

  let query = $state('');
  let kind = $state<VehicleKind | null>(null);
  /** Whether the places added from now on accept the family of their prototype */
  let acceptsFamilies = $state(false);
  let count = $state<string | number | null>('1');
  let place = $state(untrack(() => after?.id ?? END));
  let isCreating = $state(false);
  let isFormDirty = $state(false);
  let isAdding = $state(false);
  let error = $state<string | null>(null);

  const groups = $derived(
    groupByCompany(filterPrototypes(formations.prototypes ?? [], { query, category: kind }))
  );

  const isCountValid = $derived(
    Number.isInteger(Number(count)) && Number(count) >= 1 && Number(count) <= MAX_VEHICLES
  );
  const placeOptions = $derived([
    { value: END, label: m.formations_place_end() },
    { value: FRONT, label: m.formations_place_front() },
    ...elements.map(({ id, prototype }, index) => ({
      value: id,
      label: m.formations_place_after({ vehicle: `${index + 1} · ${prototype.seriesCode}` })
    }))
  ]);
  /** How many vehicles stay in front of the new ones; null at the end of the train */
  const position = $derived.by(() => {
    if (place === FRONT) return 0;
    const index = elements.findIndex(({ id }) => id === place);
    return index === -1 ? null : index + 1;
  });

  onMount(() => {
    void formations.loadPrototypes();
  });

  const countInTrain = (prototype: PrototypeView) =>
    elements.filter((element) => element.prototype.id === prototype.id).length;

  async function add(prototype: PrototypeView) {
    // The field tells why
    if (isAdding || !isCountValid) return;
    isAdding = true;
    error = null;
    const result = await onAdd({
      prototype_id: prototype.id,
      owned_rolling_stock_id: null,
      match_rule: acceptsFamilies && prototype.familyCode ? 'FAMILY' : 'PROTOTYPE',
      count: Number(count),
      position
    });
    isAdding = false;
    if (!result.ok) {
      error = getErrorMessage(result.error);
      return;
    }
    // The next vehicle is probably another one
    count = '1';
    // It follows the ones just added
    const last = result.data.at(-1);
    if (place !== END && last) place = last.id;
  }

  function closeForm() {
    isCreating = false;
    isFormDirty = false;
  }
</script>

<DrawerShell
  open
  {onClose}
  {error}
  size="md"
  hasChanges={isFormDirty}
  labelledby="add-vehicle-title"
>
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

      <div class="grid grid-cols-[6rem_1fr] gap-4">
        <FormInput
          label={m.track_purchase_field_quantity()}
          type="number"
          min={1}
          max={MAX_VEHICLES}
          error={isCountValid ? undefined : m.formations_validation_count({ max: MAX_VEHICLES })}
          bind:value={count}
        />
        <FormSelect label={m.formations_place()} options={placeOptions} bind:value={place} />
      </div>

      <label class="flex min-h-11 cursor-pointer items-center gap-3 text-sm md:min-h-9">
        <Checkbox bind:checked={acceptsFamilies} />
        {m.formations_accept_families()}
      </label>

      {#if formations.prototypes === null && formations.prototypesError}
        <div class="space-y-4 p-4 text-center" role="alert">
          <p class="text-destructive">{getErrorMessage(formations.prototypesError)}</p>
          <Button variant="outline" onclick={() => void formations.loadPrototypes()}>
            {m.maintenance_error_retry()}
          </Button>
        </div>
      {:else if formations.prototypes === null}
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
                    <SymbolImage vehicle={prototype} class="w-24" />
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
