<script lang="ts">
  import type { CollectionItemView } from '#lib/bindings.ts';
  import FormationLinks from '#lib/components/FormationLinks.svelte';
  import * as m from '#lib/paraglide/messages.js';
  import type { FormationUsageState } from '#lib/state/formation-usage.svelte.ts';
  import { isSoldItem } from '#lib/utils/collection-item.ts';
  import { vehicleName } from '#lib/utils/vehicle-name.ts';

  interface Props {
    /** A model with several vehicles in the box */
    item: CollectionItemView;
    usage: FormationUsageState;
  }

  const { item, usage }: Props = $props();

  const total = $derived(item.rollingStocks.length);
  // A vehicle in several formations counts once
  const used = $derived(
    item.rollingStocks.filter(({ id }) => usage.formationsOf(id).length > 0).length
  );
</script>

<section
  aria-labelledby="set-vehicles"
  class="space-y-2 rounded-lg border border-border bg-card p-4 text-sm"
>
  <div class="flex flex-wrap items-baseline justify-between gap-x-4">
    <h2 id="set-vehicles" class="text-base font-semibold text-foreground">
      {m.formations_vehicles()}
    </h2>
    {#if usage.hasLoaded}
      <p class="text-muted-foreground">
        {used === total ? m.formations_set_all_used() : m.formations_set_used({ used, total })}
      </p>
    {/if}
  </div>
  {#if usage.error}
    <p class="text-muted-foreground">{m.formations_usage_error()}</p>
  {:else if used > 0 && isSoldItem(item.purchaseInfo)}
    <p class="text-muted-foreground">{m.formations_set_sold()}</p>
  {/if}
  <ul class="divide-y divide-border">
    {#each item.rollingStocks as vehicle (vehicle.id)}
      {const formations = $derived(usage.formationsOf(vehicle.id))}
      <li data-testid="set-vehicle" class="py-2 wrap-anywhere">
        <p class="text-foreground">
          {[vehicle.railwayCompanyName, vehicleName(vehicle.series, vehicle.roadNumber)]
            .filter(Boolean)
            .join(' ') || item.railwayModel.description}
        </p>
        {#if formations.length > 0}
          <FormationLinks {formations} />
        {:else if usage.hasLoaded}
          <p class="text-muted-foreground">{m.formations_in_none()}</p>
        {/if}
      </li>
    {/each}
  </ul>
</section>
